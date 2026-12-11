use actix_web::web::scope as actix_scope;
use actix_web::middleware::from_fn;
use actix_web::{App, HttpServer};
use std::env::var as env_var;
use actix_cors::Cors;
use routes::{
    server_access_policy,
    vault_secret_keys,
    command_template,
    vault_project,
    organization,
    user_roles,
    ar_policy,
    invites,
    devices,
    health,
    users,
    auth,
    tags
};


mod middleware;
mod messaging;
mod database;
mod features;
mod security;
mod errors;
mod routes;
mod tasks;
mod cache;
mod state;
mod utils;


#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let _log_guard = utils::logging::init();

    let app_state = state::initialize().await;

    // Start the Actix web server
    HttpServer::new(move || {
        App::new()
            .app_data(app_state.clone())
            .wrap(Cors::default()
                .allowed_origin_fn(state::cors_allowed_origin_fn)
                .allowed_methods(["GET", "POST", "PUT", "PATCH", "DELETE"])
                .supports_credentials()
                .allow_any_header()
                .max_age(420)
            )
            .service(
                actix_scope("/health")
                .service(health::full_health_check)
            )
            .service(
                actix_scope("/super-admin/organization")
                .wrap(from_fn(middleware::key_based::admin_auth_check))
                .service(organization::organization_state_change)
                .service(organization::create_organization)
                .service(organization::delete_organization)
                .service(organization::billing_info_update)
                .service(organization::list_organizations)
                .service(organization::basic_info_update)
                .service(organization::get_organization)
                .service(organization::check_org_name)
                .service(organization::quota_update)
                .service(organization::name_update)
                .service(invites::admin_invite)
            )
            .service(
                actix_scope("/auth")
                .service(auth::forgot_password)
                .service(auth::reset_password)
                .service(auth::device_refresh)
                .service(auth::device_login)
                .service(auth::user_login)
                // .service(mfa::resend_otp)
                // .service(mfa::verify_otp)
                .service(
                    actix_scope("")
                    .wrap(from_fn(middleware::user_session::auth_check))
                    .service(auth::refresh_session)
                    .service(auth::verify_session)
                    .service(auth::device_logout)
                    .service(auth::get_session)
                    .service(auth::user_logout)
                )
            )
            .service(
                actix_scope("/user/self")
                .wrap(from_fn(middleware::user_session::auth_check))
                .service(users::get_profile)
                .service(users::get_ui_info)
                .service(users::set_ui_info)
                .service(users::get_org_info)
                .service(users::verify_email)
                .service(users::self_password)
                .service(users::check_username)
                .service(users::update_profile)
                .service(users::self_deactivate)
                .service(users::get_user_details)
                .service(users::set_user_details)
                .service(users::self_user_name_update)
                .service(users::read_anti_phishing_code)
                .service(users::send_verification_email)
                .service(users::update_anti_phishing_code)
            )
            .service(
                actix_scope("/user/admin")
                .wrap(from_fn(middleware::user_session::auth_check))
                .service(users::set_verify_email)
                .service(users::assign_ar_policy)
                .service(users::deactivate_user)
                .service(users::change_username)
                .service(users::reset_password)
                .service(users::delete_user)
                .service(users::create_user)
                .service(users::assign_role)
                .service(users::update_user)
                .service(users::list_users)
                .service(users::get_user)
            )
            .service(
                actix_scope("/user/devices")
                .wrap(from_fn(middleware::user_session::auth_check))
                .service(devices::generate_device_token)
                .service(devices::delete_device_token)
                .service(devices::revoke_user_device)
                .service(devices::check_device_token)
                .service(devices::list_all_devices)
                .service(devices::get_device)
            )
            // .service(
            //     actix_scope("/mfa")
            //     .wrap(from_fn(middleware::user_session::auth_check))
            //     .service(mfa::set_email_2fa)    // Enable/Disable email-based 2FA (Works only if Email is verified)
            //     .service(mfa::set_totp_2fa)    // Enable/Disable TOTP-based 2FA (Works only if at least one TOTP entry exists)
            //     .service(mfa::check_totp_code)    // Check a TOTP code for validity by entering it (for each entry / new entry)
            //     .service(mfa::create_totp_entry)    // Create TOTP entry
            //     .service(mfa::list_totp_entries)    // List all TOTP entries
            //     .service(mfa::delete_totp_entry)    // Delete a TOTP entry (Can not delete the last remaining entry if TOTP-based 2FA is enabled)
            //     .service(mfa::edit_totp_entry)    // Edit a TOTP entry name only
            //     .service(mfa::generate_new_recovery_codes)    // Generate new recovery codes for 2FA (Show only once)
            //     .service(mfa::count_recovery_codes)    // Count remaining recovery codes for 2FA (Just returns the count)
            // )
            .service(
                actix_scope("/tag")
                .wrap(from_fn(middleware::user_session::auth_check))
                .service(tags::create_tag)
                .service(tags::update_tag)
                .service(tags::delete_tag)
                .service(tags::list_tags)
                .service(tags::get_tag)
            )
            .service(
                actix_scope("/invite")
                .service(invites::join_invite)
                .service(
                    actix_scope("")
                    .wrap(from_fn(middleware::user_session::auth_check))
                    .service(invites::delete_invite)
                    .service(invites::list_invites)
                    .service(invites::new_invite)
                )
            )
            .service(
                actix_scope("/user/roles")
                .wrap(from_fn(middleware::user_session::auth_check))
                .service(user_roles::list_roles)
                .service(user_roles::fetch_role)
                .service(user_roles::create_role)
                .service(user_roles::delete_role)
                .service(user_roles::update_role_info)
                .service(user_roles::update_role_permissions)
            )
            .service(
                actix_scope("/policy/access-restriction")
                .wrap(from_fn(middleware::user_session::auth_check))
                .service(ar_policy::fetch_policy)
                .service(ar_policy::list_policies)
                .service(ar_policy::create_policy)
                .service(ar_policy::delete_policy)
                .service(ar_policy::update_policy_info)
                .service(ar_policy::check_policy_association)
                .service(ar_policy::update_policy_enforcement)
            )
            .service(
                actix_scope("/vault/project")
                .wrap(from_fn(middleware::user_session::auth_check))
                .service(vault_project::create_project)
                .service(vault_project::update_project)
                .service(vault_project::delete_project)
                .service(vault_project::list_projects)
                .service(vault_project::get_project)
            )
            .service(
                actix_scope("/vault/secret/keys")
                .wrap(from_fn(middleware::user_session::auth_check))
                .service(vault_secret_keys::create_secret_key)
                .service(vault_secret_keys::update_secret_key)
                .service(vault_secret_keys::delete_secret_key)
                .service(vault_secret_keys::list_key_versions)
                .service(vault_secret_keys::list_secret_keys)
                .service(vault_secret_keys::read_secret_key)
                .service(vault_secret_keys::rollback_key)
            )
            .service(
                actix_scope("/command-template")
                .wrap(from_fn(middleware::user_session::auth_check))
                .service(command_template::create_command)
                .service(command_template::update_command)
                .service(command_template::delete_command)
                .service(command_template::list_commands)
                .service(command_template::get_command)
            )
            .service(
                actix_scope("/policy/server-access")
                .wrap(from_fn(middleware::user_session::auth_check))
                .service(server_access_policy::update_server_process_management_policy)
                .service(server_access_policy::update_system_service_management_policy)
                .service(server_access_policy::update_container_management_policy)
                .service(server_access_policy::update_policy_command_associations)
                .service(server_access_policy::update_cron_job_management_policy)
                .service(server_access_policy::update_firewall_management_policy)
                .service(server_access_policy::update_file_system_access_policy)
                .service(server_access_policy::update_server_logs_access_policy)
                .service(server_access_policy::update_ssh_key_management_policy)
                .service(server_access_policy::list_policy_command_associations)
                .service(server_access_policy::update_interactive_shell_policy)
                .service(server_access_policy::update_server_metrics_policy)
                .service(server_access_policy::update_policy_info)
                .service(server_access_policy::create_policy)
                .service(server_access_policy::list_policies)
                .service(server_access_policy::delete_policy)
                .service(server_access_policy::fetch_policy)
            )
            // .service(
            //     actix_scope("/server")
            //     .wrap(from_fn(middleware::user_session::auth_check))
            //     .service(server::create_server)
            //     .service(server::update_server)
            //     .service(server::delete_server)
            //     .service(server::list_servers)
            //     .service(server::get_server)
            // )
            // .service(
            //     actix_scope("/meet/room")
            //     .wrap(from_fn(middleware::user_session::auth_check))
            //     .service(meet::create_meet_room)    // Create a new meeting room
            //     .service(meet::join_meet_room_via_invite)    // Join an existing meeting room (Should be invited, direct join)
            //     .service(meet::join_meet_room_via_code)    // Join an existing meeting room (Should have a valid meeting code)
            //     .service(meet::list_private_meet_rooms)    // List all meeting rooms
            //     .service(meet::list_public_meet_rooms)    // List all meeting rooms
            //     .service(meet::get_meet_room)    // Get details of a specific meeting room (Anyone can view)
            //     .service(meet::delete_meet_room)    // Delete a specific meeting room (Should be the one who created it)
            // )
            // .service(
            //     actix_scope("/meet/participant/internal")
            //     .wrap(from_fn(middleware::user_session::auth_check))
            //     .service(meet::invite_internal_participant)     // Invite a user to a meeting room (Only Creator can invite)
            //     .service(meet::accept_external_participant)     // Accept an external participant's request to join a meeting room
            //     .service(meet::remove_internal_participant)     // Remove a user from a meeting room (Only Creator can remove)
            //     .service(meet::remove_external_participant)     // Remove an external participant from a meeting room (Only Creator can remove)
            //     .service(meet::list_internal_participants)     // List all participants in a meeting room (Anyone can view)
            //     .service(meet::list_external_participants)     // List all participants in a meeting room (Anyone can view)
            //     .service(meet::ban_internal_participant)     // Ban a user from a meeting room (Only Creator can ban)
            // )
            // .service(
            //     actix_scope("/meet/participant/external")
            //     .service(meet::external_join_meet_room)    // External participant requests to join a meeting room by meeting_code and optional of participant_token
            //     .service(meet::external_leave_meet_room)    // External participant requests to leave a meeting room by meeting_code
            //     .service(meet::external_list_all_participants)    // External participant requests list of participants in a meeting room by meeting_code
            // )
    })
    .bind(("0.0.0.0", 8686))?
    .workers(env_var("API_WORKERS_COUNT").unwrap_or("4".to_string()).parse().unwrap())
    .run().await
}
