/*
 * Copyright (C) 2026 Neko Nik <nikhil@nekonik.com>
 *
 * This program is free software: you can redistribute it and/or modify
 * it under the terms of the GNU General Public License version 3
 * as published by the Free Software Foundation.
 *
 * This program is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * version 3 along with this program. If not, see
 * <https://www.gnu.org/licenses/>.
 */


use base64::{engine::general_purpose::STANDARD, Engine as _};
use crate::errors::{ServiceResult, ServiceError};
use cidr::{Ipv4Cidr, Ipv6Cidr};
use std::net::IpAddr;
use argon2::{
    password_hash::{PasswordHasher, PasswordVerifier, phc::PasswordHash},
    Argon2
};



/// Decodes a base64-encoded password into a Vec<u8>
fn decode_base64_password(base64_password: &str) -> Vec<u8> {
    STANDARD.decode(base64_password).unwrap_or_default()
}


/// Check if a client IP is allowed based on a given IP range (CIDR notation)
/// Returns true if the client IP is within the specified range, false otherwise
fn check_ip_allowed(client_ip: &str, ip_range: &str) -> bool {
    // Parse the client IP address into an Ipv4Addr
    let client_ip: IpAddr = match client_ip.parse() {
        Ok(ip) => ip,
        Err(_) => return false,
    };

    // Parse the IP range into an Ipv4Cidr and check if the client IP is within it
    if let Ok(v4_range) = ip_range.parse::<Ipv4Cidr>() {
        if let IpAddr::V4(v4) = client_ip {
            if v4_range.contains(&v4) {
                return true;
            }
        }
    }

    // Parse the IP range into an Ipv6Cidr and check if the client IP is within it
    if let Ok(v6_range) = ip_range.parse::<Ipv6Cidr>() {
        if let IpAddr::V6(v6) = client_ip {
            if v6_range.contains(&v6) {
                return true;
            }
        }
    }

    false   // Invalid CIDR string
}


/// Generates a password hash from a given password string
pub fn generate_password_hash(base64_password: &str) -> ServiceResult<String> {
    let password = decode_base64_password(base64_password);

    // Argon2 with default params (Argon2id v19), generating a random salt
    let argon2 = Argon2::default();

    // TODO: Use Pepper as an additional secret to enhance password security (Store in ENV)

    // Hash password to PHC string ($argon2id$v=19$...)
    Ok(argon2.hash_password(&password)?.to_string())
}


/// Verifies a base64-encoded password against a given hash
pub fn verify_password_hash(base64_password: &str, hash: &str) -> ServiceResult<bool> {
    let password = decode_base64_password(base64_password);

    let parsed_hash = PasswordHash::new(hash)?;

    Ok(Argon2::default()
        .verify_password(&password, &parsed_hash)
        .is_ok())
}


/// Checks if a client IP is allowed based on a list of allowed IP ranges [IPv4/IPv6] (CIDR notation)
/// Returns true if the client IP is within any of the allowed ranges, false otherwise
pub fn check_ip_range_allowed(client_ip: &str, allowed_ip_ranges: &[String]) -> bool {
    // If there is no allowed IP range specified, allow all IPs
    if allowed_ip_ranges.is_empty() {
        return true;
    }

    // Check if the client IP falls within any of the allowed IP ranges
    for range in allowed_ip_ranges {
        if check_ip_allowed(client_ip, range) {
            return true;
        }
    }

    false
}


/// Validates a base64-encoded password against the defined password policy
pub fn validate_base64_password(base64_password: &str) -> ServiceResult<()> {
    // Decode the base64 password
    let raw_password = match String::from_utf8(decode_base64_password(base64_password)) {
        Ok(s) => s,
        Err(_) => return Err(ServiceError::BadRequest(
            "E201: Invalid base64 password".to_string()
        )),
    };

    // Should be length range 8-64 characters
    if raw_password.len() < 8 || raw_password.len() > 64 {
        return Err(ServiceError::BadRequest(
            "E202: Password must be between 8 and 64 characters".to_string()
        ));
    }

    // At least 1 Uppercase letter
    if raw_password.chars().all(|c| !c.is_uppercase()) {
        return Err(ServiceError::BadRequest(
            "E203: Password must contain at least one uppercase letter".to_string()
        ));
    }

    // At least 1 Lowercase letter
    if raw_password.chars().all(|c| !c.is_lowercase()) {
        return Err(ServiceError::BadRequest(
            "E204: Password must contain at least one lowercase letter".to_string()
        ));
    }

    // At least 1 Digit
    if raw_password.chars().all(|c| !c.is_digit(10)) {
        return Err(ServiceError::BadRequest(
            "E205: Password must contain at least one digit".to_string()
        ));
    }

    // At least 1 Special character
    if raw_password.chars().all(|c| c.is_alphanumeric()) {
        return Err(ServiceError::BadRequest(
            "E206: Password must contain at least one special character".to_string()
        ));
    }

    Ok(())
}


/// Validates a username against the defined username policy
pub fn validate_username(username: &str) -> ServiceResult<()> {
    // Should be length range 3-99 characters
    if username.len() < 3 || username.len() > 100 {
        return Err(ServiceError::BadRequest(
            "E211: Username must be between 3 and 100 characters".to_string()
        ));
    }

    // Should only contain alphanumeric characters and underscores
    if !username.chars().all(|c| c.is_alphanumeric() || c == '_') {
        return Err(ServiceError::BadRequest(
            "E212: Username can only contain alphanumeric characters and underscores".to_string()
        ));
    }

    // Should not start with a digit
    if username.chars().next().map(|c| c.is_digit(10)).unwrap_or(false) {
        return Err(ServiceError::BadRequest(
            "E213: Username cannot start with a digit".to_string()
        ));
    }

    // Should not contain consecutive underscores
    if username.contains("__") {
        return Err(ServiceError::BadRequest(
            "E214: Username cannot contain consecutive underscores".to_string()
        ));
    }

    // Should not start or end with an underscore
    if username.starts_with('_') || username.ends_with('_') {
        return Err(ServiceError::BadRequest(
            "E215: Username cannot start or end with an underscore".to_string()
        ));
    }

    // Should not contain spaces
    if username.contains(' ') {
        return Err(ServiceError::BadRequest(
            "E216: Username cannot contain spaces".to_string()
        ));
    }

    // Should not contain any non-ASCII characters
    if !username.is_ascii() {
        return Err(ServiceError::BadRequest(
            "E217: Username can only contain ASCII characters".to_string()
        ));
    }

    Ok(())
}
