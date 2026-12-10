use serde::{Serialize, Deserialize};
use pg_row_derive::RowFrom;


type ChronoUtc = chrono::DateTime<chrono::Utc>;



#[derive(Deserialize)]
pub struct ListPolicyDto {
    pub policy_name: Option<String>,    // Filter policies by name (optional)
    pub limit: i64,
    pub offset: i64
}


#[derive(Serialize, RowFrom)]
pub struct PartialPolicyInfo {
    pub policy_id: i64,
    pub policy_name: String,
    pub policy_description: String,
    pub created_at: ChronoUtc,
    pub updated_at: ChronoUtc
}


#[derive(Deserialize)]
pub struct CreatePolicyDto {
    pub policy_name: String,
    pub description: String,

    pub enforce_totp_2fa: bool,
    pub enforce_email_2fa: bool,

    pub allow_device_logins: bool,

    pub set_ip_restriction: bool,
    pub set_geo_restriction: bool,

    pub allowed_ips: Vec<String>,
    pub allowed_geo_locations: Vec<String>
}


#[derive(Deserialize)]
pub struct UpdatePolicyBaseInfoDto {
    pub policy_name: String,
    pub description: String
}


#[derive(Deserialize)]
pub struct UpdatePolicyDto {
    pub enforce_totp_2fa: bool,
    pub enforce_email_2fa: bool,

    pub allow_device_logins: bool,

    pub set_ip_restriction: bool,
    pub set_geo_restriction: bool,

    pub allowed_ips: Vec<String>,
    pub allowed_geo_locations: Vec<String>
}
