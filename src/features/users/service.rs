use crate::security::auth_tools::{verify_password_hash, check_ip_range_allowed, validate_base64_password, generate_password_hash, validate_username};
use super::dto::{LoginReqDto, AuthInfoDbDto, UpdateProfileReqDto, CreateUserReqDto, UpdateProfileAdminReqDto, DeviceRefreshReqDto, ResetPasswordDto};
use crate::cache::redis_cache::{set_redis_cache, delete_redis_cache, get_redis_cache};
use crate::features::organization::{decrypt_with_org_key, encrypt_with_org_key};
use crate::features::devices::get_user_name_from_device_session;
use crate::utils::initial::PASSWORD_CHANGE_EMAIL_OTP;
use crate::errors::{ServiceError, ServiceResult};
use crate::state::{AppState, API_SETTINGS};
use rand::{TryRng, rngs::SysRng};
use super::model::SessionUser;
use crate::security::otp;
use super::repository;
use crate::messaging;
use uuid::Uuid;



async fn validate_geo_and_ip_restrictions(state: &AppState, client_ip: &str, user_auth_info: &AuthInfoDbDto) -> ServiceResult<()> {
    // Validate IP address for the client if IP restrictions are enabled for the user
    if user_auth_info.has_ip_restriction {
        // Validate the client's IP address against any allowed IPs for the user
        if !check_ip_range_allowed(&client_ip, &user_auth_info.allowed_ips) {
            return Err(ServiceError::Unauthorized("IP address not allowed".into()));
        }
    }

    // Validate geographical location for the client if geo restrictions are enabled for the user
    if user_auth_info.has_geo_restriction {
        // Fetch the geographical location for the client's IP address
        let (country_iso_code, country_name) = repository::get_ip_location(&state.pg_pool, &client_ip).await?;
    
        // Validate if Geo location is allowed for the user (If any restrictions are set, else allow all)
        if !user_auth_info.allowed_geo_locations.is_empty() && !user_auth_info.allowed_geo_locations.contains(&country_iso_code) {
            return Err(ServiceError::Unauthorized(format!("Geo location {} not allowed", country_name)));
        }
    }

    Ok(())
}


/// Generate a cryptographically secure anti-phishing code
fn generate_anti_phishing_code() -> ServiceResult<String> {
    // Retrieve the list of anti-phishing words from the API settings
    let anti_phishing_words = &API_SETTINGS.anti_phishing_words;
    const WORD_COUNT: usize = 2;    // Number of words to include in the anti-phishing code

    let mut rng = SysRng;
    let words_len: u32 = anti_phishing_words.len() as u32;

    // Rejection sampling avoids modulo bias
    let upper_bound = u32::MAX - (u32::MAX % words_len);

    // Prepare a vector to hold the selected words of the anti-phishing code
    let mut words = Vec::with_capacity(WORD_COUNT);

    // Generate each word of the anti-phishing code using rejection sampling
    for _ in 0..WORD_COUNT {
        // Loop until a valid random index is found
        let index = loop {
            // Requests a random 32-bit number from the system RNG
            let random_number = rng.try_next_u32()?;

            // Check if the random number is within the acceptable range
            // If it is within the acceptable range, it can be used to determine the index
            if random_number < upper_bound {
                break (random_number % words_len) as usize;
            }
        };

        // Append the selected anti-phishing word to the list of words
        words.push(anti_phishing_words[index].clone());
    }

    // Join the selected words with a hyphen to form the anti-phishing code
    Ok(words.join("-"))
}


/// Create a new user session for the given login request and return the session user information
pub async fn create_user_session(state: &AppState, login_request: &LoginReqDto, client_ip: &str) -> ServiceResult<AuthInfoDbDto> {
    // Fetch the authentication information for the given user from the repository
    let user_auth_info = repository::get_user_auth_info(
        &state.pg_pool,
        &login_request.user_name
    ).await?;

    // Check if the authentication information was found
    if user_auth_info.is_none() {
        return Err(ServiceError::Unauthorized("User authentication information not found".into()));
    }
    let user_auth_info = user_auth_info.unwrap();

    // Validate the password provided in the login request against the stored authentication information
    if !verify_password_hash(&login_request.password, &user_auth_info.password_hash)? {
        return Err(ServiceError::Unauthorized("Invalid password".into()));
    }

    // Check IP and Geo restrictions for the client
    validate_geo_and_ip_restrictions(state, client_ip, &user_auth_info).await?;

    Ok(user_auth_info)
}


/// Refresh an existing user session by creating a new session with updated authentication information
pub async fn refresh_user_session(state: &AppState, session_user: &SessionUser) -> ServiceResult<SessionUser> {
    // Check if the session is allowed to be refreshed
    if !session_user.allow_refresh {
        return Err(ServiceError::BadRequest("Session cannot be refreshed".into()));
    }

    // Generate the key for the old session in Redis before refreshing it
    let current_session_key = format!("session:{}", session_user.session_id);

    // Re-Fetch the user authentication info from the database
    let auth_info = repository::get_user_auth_info(
        &state.pg_pool,
        &session_user.user_name
    ).await?;

    // If the authentication info is not found, the session is invalid or the User/Org is deleted or disabled
    if auth_info.is_none() {
        return Err(ServiceError::Unauthorized("Invalid session".into()));
    }

    // Create a new session user with the refreshed authentication information
    let session_user = SessionUser::new(auth_info.unwrap(), true, None);

    let new_session_key = format!("session:{}", session_user.session_id);

    // Store the refreshed session in Redis with a 3-hour TTL
    set_redis_cache(&state.redis_cache, &new_session_key, &session_user, 3 * 60 * 60).await?;

    // Delete the old session from Redis
    delete_redis_cache(&state.redis_cache, &current_session_key).await?;

    Ok(session_user)
}


/// Update the password for the given user
pub async fn update_user_password(state: &AppState, organization_id: Uuid, user_id: i64, new_password_base64: &str) -> ServiceResult<()> {
    // Validate the new password against the defined password policy
    validate_base64_password(&new_password_base64)?;

    // Generate the password hash from the new password
    let new_password_hash = generate_password_hash(&new_password_base64)?;

    // Update the password in the repository
    let result = repository::update_user_password(&state.pg_pool, organization_id, user_id, &new_password_hash).await?;
    if result == 0 {
        return Err(ServiceError::BadRequest("Failed to update user password in the database".into()));
    }

    Ok(())
}


/// Update the username for the given user
pub async fn update_user_username(state: &AppState, organization_id: Uuid, user_id: i64, new_username: &str) -> ServiceResult<()> {
    // Validate the new username against the defined username policy
    validate_username(&new_username)?;

    // Check if the new username is available
    let exists = repository::check_username_exists(&state.pg_pool, &new_username).await?;
    if exists {
        return Err(ServiceError::BadRequest("Username is already taken".into()));
    }

    // Update the username in the repository
    let result = repository::update_user_username(&state.pg_pool, organization_id, user_id, &new_username).await?;
    if result == 0 {
        return Err(ServiceError::BadRequest("Failed to update username in the database".into()));
    }

    Ok(())
}


/// Update the profile for the given user
pub async fn update_user_profile(state: &AppState, organization_id: Uuid, user_id: i64, update_request: &UpdateProfileReqDto) -> ServiceResult<()> {
    // Update user display name
    let result = repository::update_user_display_name(&state.pg_pool, organization_id, user_id, &update_request.display_name).await?;
    if result == 0 {
        return Err(ServiceError::BadRequest("Failed to update user display name in the database".into()));
    }

    // Update user primary email if provided
    if let Some(primary_email) = &update_request.primary_email {
        let result = repository::update_user_primary_email(&state.pg_pool, organization_id, user_id, primary_email).await?;
        if result == 0 {
            return Err(ServiceError::BadRequest("Failed to update user primary email in the database".into()));
        }
    }

    Ok(())
}


/// Create a new user in the system (Returns anti-phishing secret)
pub async fn create_user(state: &AppState, organization_id: Uuid, organization_name: &str, create_request: &CreateUserReqDto) -> ServiceResult<()> {
    // Validate the username against the defined username policy
    validate_username(&create_request.user_name)?;

    // Validate the password against the defined password policy
    validate_base64_password(&create_request.password)?;

    // Generate the password hash from the provided password
    let password_hash = generate_password_hash(&create_request.password)?;

    // Generate anti-phishing secret for the user (Encrypted)
    let anti_phishing_secret = generate_anti_phishing_code()?;
    let encrypted_anti_phishing_secret = encrypt_with_org_key(
        &state,
        &organization_id,
        &anti_phishing_secret
    ).await?;

    // Create the user in the repository
    let result = repository::create_user(
        &state.pg_pool,
        organization_id,
        &password_hash,
        &encrypted_anti_phishing_secret,
        &create_request,
    ).await?;
    if result == 0 {
        return Err(ServiceError::BadRequest("Failed to create user in the database".into()));
    }

    // Once all are successfully done, send welcome email to the newly created user
    messaging::email::send_welcome_email(
        &organization_name,
        &create_request.display_name,
        &create_request.primary_email,
        &anti_phishing_secret
    ).await?;

    Ok(())
}


/// Update the profile for the given user as an admin
pub async fn update_user_profile_admin(state: &AppState, organization_id: Uuid, user_id: i64, update_request: &UpdateProfileAdminReqDto) -> ServiceResult<()> {
    // Update user display name
    let result = repository::update_user_display_name(&state.pg_pool, organization_id, user_id, &update_request.display_name).await?;
    if result == 0 {
        return Err(ServiceError::BadRequest("Failed to update user display name in the database".into()));
    }

    // Update user primary email if provided
    if let Some(primary_email) = &update_request.primary_email {
        let result = repository::update_user_primary_email(&state.pg_pool, organization_id, user_id, primary_email).await?;
        if result == 0 {
            return Err(ServiceError::BadRequest("Failed to update user primary email in the database".into()));
        }
    }

    // Update user details
    let result = repository::reset_user_details(&state.pg_pool, organization_id, user_id, &update_request.user_details).await?;
    if result == 0 {
        return Err(ServiceError::BadRequest("Failed to update user details in the database".into()));
    }

    Ok(())
}


/// Fetch the anti-phishing code for the given user
pub async fn fetch_anti_phishing_code(state: &AppState, organization_id: Uuid, user_id: i64) -> ServiceResult<String> {
    // Fetch the encrypted anti-phishing code from the repository
    let encrypted_anti_phishing_code = repository::fetch_anti_phishing_code(&state.pg_pool, organization_id, user_id).await?;

    // Decrypt the anti-phishing code using the organization's encryption key
    let anti_phishing_secret = decrypt_with_org_key(&state, &organization_id, &encrypted_anti_phishing_code).await?;

    Ok(anti_phishing_secret)
}


/// Update the anti-phishing code for the given user
pub async fn update_anti_phishing_code(state: &AppState, organization_id: Uuid, user_id: i64, new_secret: &str) -> ServiceResult<()> {
    // Encrypt the new anti-phishing secret using the organization's encryption key
    let encrypted_anti_phishing_secret = encrypt_with_org_key(&state, &organization_id, new_secret).await?;

    // Update the encrypted anti-phishing secret in the repository
    let result = repository::update_anti_phishing_code(&state.pg_pool, organization_id, user_id, &encrypted_anti_phishing_secret).await?;
    if result == 0 {
        return Err(ServiceError::BadRequest("Failed to update anti-phishing secret in the database".into()));
    }

    Ok(())
}


/// Create a new device session for the given user
pub async fn create_device_session(state: &AppState, device_refresh_request: &DeviceRefreshReqDto) -> ServiceResult<SessionUser> {
    // Fetch the username associated with the provided refresh token
    let (user_name, device_session_id) = get_user_name_from_device_session(
        &state,
        device_refresh_request.user_id,
        &device_refresh_request.device_identifier,
        &device_refresh_request.refresh_token
    ).await?;

    // Re-Fetch the user authentication info from the database
    let auth_info = repository::get_user_auth_info(
        &state.pg_pool,
        &user_name
    ).await?;

    // If the authentication info is not found, the session is invalid or the User/Org is deleted or disabled
    if auth_info.is_none() {
        return Err(ServiceError::Unauthorized("Invalid session".into()));
    }

    // Create a new session user with the refreshed authentication information
    let session_user = SessionUser::new(auth_info.unwrap(), false, Some(device_session_id));

    let new_session_key = format!("session:{}", session_user.session_id);
    let current_session_cache_key = format!("session:{}", device_refresh_request.current_session_key);

    // Store the refreshed session in Redis with a 3-hour TTL
    set_redis_cache(&state.redis_cache, &new_session_key, &session_user, 3 * 60 * 60).await?;

    // Delete the old session from Redis
    delete_redis_cache(&state.redis_cache, &current_session_cache_key).await?;

    Ok(session_user)
}


/// Send an OTP to the user's email for password reset
pub async fn send_password_reset_otp(state: &AppState, user_email: &str) -> ServiceResult<()> {
    // Check the email is verified and the user exists and the associated organization is active
    let password_reset_user = repository::get_password_reset_user(&state.pg_pool, user_email).await?;
    if password_reset_user.is_none() {
        return Err(ServiceError::BadRequest("Email not verified or user/organization does not exist or is not active".into()));
    }
    let password_reset_user = password_reset_user.unwrap();

    // Check if there is any ongoing password reset request for this user
    // If there is an ongoing password reset request, return an error to prevent spamming
    let password_reset_cache_key = format!("password_reset:{}", user_email);
    let password_reset_otp_hash: Option<String> = get_redis_cache(&state.redis_cache, &password_reset_cache_key).await?;

    if password_reset_otp_hash.is_some() {
        return Err(ServiceError::BadRequest("A password reset request is already in progress".into()));
    }

    // Generate a random OTP
    let otp_code = otp::generate_otp(7)?;
    let otp_hash = otp::hash_otp(&otp_code);

    // Get the anti-phishing secret for the user
    let anti_phishing_secret = fetch_anti_phishing_code(&state, password_reset_user.organization_id, password_reset_user.user_id).await?;

    // Save the OTP in Redis with an expiration time of 5 minutes (Hash only)
    set_redis_cache(&state.redis_cache, &password_reset_cache_key, &otp_hash, 5 * 60).await?;

    // Once all are successfully done, send the password reset email to the user with the OTP
    messaging::email::send_forgot_password_email(
        &password_reset_user.organization_name,
        &password_reset_user.display_name,
        &user_email,
        &anti_phishing_secret,
        &otp_code
    ).await?;

    Ok(())
}


/// Reset the user's password using the OTP sent to their email
pub async fn forgot_password_reset(state: &AppState, reset_password_dto: &ResetPasswordDto) -> ServiceResult<()> {
    // Fetch the OTP hash from the Redis cache for the given user email
    let password_reset_cache_key = format!("password_reset:{}", reset_password_dto.user_email);
    let password_reset_otp_hash: Option<String> = get_redis_cache(&state.redis_cache, &password_reset_cache_key).await?;
    if password_reset_otp_hash.is_none() {
        return Err(ServiceError::BadRequest("No ongoing password reset request found, or it has expired".into()));
    }
    let password_reset_otp_hash = password_reset_otp_hash.unwrap();

    // Generate a random OTP
    let otp_hash = otp::hash_otp(&reset_password_dto.otp);

    // Compare the OTP hash from the Redis cache with the hash of the provided OTP
    if otp_hash != password_reset_otp_hash {
        // Delete the OTP from Redis to prevent further attempts
        delete_redis_cache(&state.redis_cache, &password_reset_cache_key).await?;

        return Err(ServiceError::BadRequest("Invalid OTP, re-initiate the password reset process".into()));
    }

    // At this point, the OTP has been successfully validated, and the user can proceed to reset their password

    // Fetch the user details for the password reset process (This should not fail if the OTP is valid)
    let password_reset_user = repository::get_password_reset_user(&state.pg_pool, &reset_password_dto.user_email).await?;
    if password_reset_user.is_none() {
        return Err(ServiceError::BadRequest("Email not verified or user/organization does not exist or is not active!".into()));
    }
    let password_reset_user = password_reset_user.unwrap();

    // Update the user's password in the database
    update_user_password(
        &state,
        password_reset_user.organization_id,
        password_reset_user.user_id,
        &reset_password_dto.new_password
    ).await?;

    // Delete the OTP from Redis as it has been successfully validated and updated
    delete_redis_cache(&state.redis_cache, &password_reset_cache_key).await?;
    
    // Get the anti-phishing secret for the user
    let anti_phishing_secret = fetch_anti_phishing_code(&state, password_reset_user.organization_id, password_reset_user.user_id).await?;

    // Send the password reset confirmation email to the user with the anti-phishing secret
    messaging::email::send_password_change_notification(
        &password_reset_user.organization_name,
        &password_reset_user.display_name,
        &reset_password_dto.user_email,
        PASSWORD_CHANGE_EMAIL_OTP,
        &anti_phishing_secret
    ).await?;

    Ok(())
}
