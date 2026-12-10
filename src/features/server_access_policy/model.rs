use postgres_types::{ToSql, FromSql};
use serde::{Serialize, Deserialize};
use serde_json::Value as JsonValue;
use pg_row_derive::RowFrom;


type ChronoUtc = chrono::DateTime<chrono::Utc>;


#[derive(Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
enum AccessPermissionMode {
    Allowed,        // All access is allowed
    Denied,         // All access is denied
    NeedsApproval,  // Access requires admin approval
}


#[derive(Debug, Serialize, Deserialize, ToSql, FromSql)]
#[postgres(name = "command_execution_mode", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CommandExecutionMode {
    AllowAll,
    BlockAll,
    Selective,
}


#[derive(Serialize, Deserialize, RowFrom)]
pub struct SAPcommandAssociation {  // Server Access Policy command association
    pub server_access_policy_id: i64,
    pub command_id: i64,
    pub requires_approval: bool,
}


#[derive(Serialize, RowFrom)]
pub struct MainPolicyInfo {
    pub policy_id: i64,

    pub policy_name: String,
    pub policy_description: String,

    pub command_execution_policy_mode: CommandExecutionMode,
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

    pub created_at: ChronoUtc,
    pub updated_at: ChronoUtc,
}


#[derive(Serialize, Deserialize)]
pub struct InteractiveShellPolicy {
    pub interactive_shell_access: AccessPermissionMode,
}


#[derive(Serialize, Deserialize)]
pub struct ServerMetricsPolicy {
    pub allow_metrics_collection: bool,  // Indicates if server metrics collection is allowed or not
}


#[derive(Serialize, Deserialize)]
pub struct FileSystemAccessPolicy {
    pub browse_folders: AccessPermissionMode,
    pub read_files: AccessPermissionMode,
    pub download_files: AccessPermissionMode,
    pub upload_files: AccessPermissionMode,
    pub create_folders_or_files: AccessPermissionMode,
    pub edit_files: AccessPermissionMode,
    pub move_or_rename_files: AccessPermissionMode,
    pub delete_files: AccessPermissionMode,
    pub copy_to_another_server: AccessPermissionMode,

    pub allowed_folder_paths: Vec<String>,  // List of folder paths that are allowed for access (absolute paths only)
}


#[derive(Serialize, Deserialize)]
pub struct ServerLogsAccessPolicy {
    pub read_logs: AccessPermissionMode,
    pub allowed_folder_paths: Vec<String>,  // List of folder paths that are allowed for access (absolute paths only)
}


#[derive(Serialize, Deserialize)]
pub struct ServerProcessManagementPolicy {
    pub list_processes: AccessPermissionMode,
    pub kill_processes: AccessPermissionMode,
}


#[derive(Serialize, Deserialize)]
pub struct SystemServiceManagementPolicy {
    pub list_services: AccessPermissionMode,
    pub start_services: AccessPermissionMode,
    pub stop_services: AccessPermissionMode,
    pub restart_services: AccessPermissionMode,
    pub enable_or_disable_services: AccessPermissionMode    // Boot-time enable or disable of services
}


#[derive(Serialize, Deserialize)]
pub struct CronJobManagementPolicy {
    pub list_cron_jobs: AccessPermissionMode,
    pub add_cron_jobs: AccessPermissionMode,
    pub edit_cron_jobs: AccessPermissionMode,
    pub delete_cron_jobs: AccessPermissionMode,
}


#[derive(Serialize, Deserialize)]
pub struct FirewallManagementPolicy {
    pub list_firewall_rules: AccessPermissionMode,
    pub add_firewall_rules: AccessPermissionMode,
    pub edit_firewall_rules: AccessPermissionMode,
    pub delete_firewall_rules: AccessPermissionMode,
}


#[derive(Serialize, Deserialize)]
pub struct SSHKeyManagementPolicy {
    pub list_ssh_keys: AccessPermissionMode,
    pub add_ssh_keys: AccessPermissionMode,
    pub delete_ssh_keys: AccessPermissionMode,
}


#[derive(Serialize, Deserialize)]
pub struct ContainerManagementPolicy {
    pub live_resource_metrics: AccessPermissionMode,   // Live stats of CPU, Memory, Network, etc.
    pub container_logs: AccessPermissionMode,   // Access to container logs / Streaming logs from containers

    pub list_resources: AccessPermissionMode,   // List/Read Containers, Images, Networks, etc.
    pub inspect_resources: AccessPermissionMode,   // Inspect details of containers, ports, mounted volumes, environment variables, etc.
    pub start_resources: AccessPermissionMode,   // Start containers, services, or create volumes, etc.
    pub stop_resources: AccessPermissionMode,   // Stop containers, services, etc.
    pub restart_resources: AccessPermissionMode,   // Restart containers, services, etc.
    pub remove_resources: AccessPermissionMode,   // Remove containers, services, volumes, etc.

    pub exec_into_container: AccessPermissionMode,   // Execute commands inside containers
    pub copy_from_container: AccessPermissionMode,   // Copy files from containers
    pub copy_to_container: AccessPermissionMode,   // Copy files to containers
    pub compose_stack_management: AccessPermissionMode,   // Manage Docker Compose up, down, pull, restart
}


// ------- Implementations ------- //



impl MainPolicyInfo {
    pub fn interactive_shell_policy(&self) -> InteractiveShellPolicy {
        serde_json::from_value(self.interactive_shell_policy.clone()).unwrap()
    }

    pub fn server_metrics_policy(&self) -> ServerMetricsPolicy {
        serde_json::from_value(self.server_metrics_policy.clone()).unwrap()
    }

    pub fn file_system_access_policy(&self) -> FileSystemAccessPolicy {
        serde_json::from_value(self.file_system_access_policy.clone()).unwrap()
    }

    pub fn server_logs_access_policy(&self) -> ServerLogsAccessPolicy {
        serde_json::from_value(self.server_logs_access_policy.clone()).unwrap()
    }

    pub fn server_process_management_policy(&self) -> ServerProcessManagementPolicy {
        serde_json::from_value(self.server_process_management_policy.clone()).unwrap()
    }

    pub fn system_service_management_policy(&self) -> SystemServiceManagementPolicy {
        serde_json::from_value(self.system_service_management_policy.clone()).unwrap()
    }

    pub fn cron_job_management_policy(&self) -> CronJobManagementPolicy {
        serde_json::from_value(self.cron_job_management_policy.clone()).unwrap()
    }

    pub fn ssh_key_management_policy(&self) -> SSHKeyManagementPolicy {
        serde_json::from_value(self.ssh_key_management_policy.clone()).unwrap()
    }

    pub fn container_management_policy(&self) -> ContainerManagementPolicy {
        serde_json::from_value(self.container_management_policy.clone()).unwrap()
    }
}
