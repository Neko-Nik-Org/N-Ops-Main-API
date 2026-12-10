use super::model::{CommandExecutionMode, SAPcommandAssociation};
use serde::{Serialize, Deserialize};
use serde_json::Value as JsonValue;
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
    pub policy_description: String,

    pub command_execution_policy_mode: CommandExecutionMode,
    pub command_template_associations: Vec<SAPcommandAssociation>,

    pub interactive_shell_policy: JsonValue,
    pub server_metrics_policy: JsonValue,
    pub file_system_access_policy: JsonValue,
    pub server_logs_access_policy: JsonValue,
    pub server_process_management_policy: JsonValue,
    pub system_service_management_policy: JsonValue,
    pub cron_job_management_policy: JsonValue,
    pub firewall_management_policy: JsonValue,
    pub ssh_key_management_policy: JsonValue,
    pub container_management_policy: JsonValue,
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
