use super::dto::{ListPolicyDto, CreatePolicyDto, UpdatePolicyBaseInfoDto, PartialPolicyInfo, UpdatePolicyCADto};
use crate::errors::{PgResult, PgPool, PgError};
use super::model::{
    ServerProcessManagementPolicy,
    SystemServiceManagementPolicy,
    ContainerManagementPolicy,
    FirewallManagementPolicy,
    CronJobManagementPolicy,
    SSHKeyManagementPolicy,
    ServerLogsAccessPolicy,
    InteractiveShellPolicy,
    SAPcommandAssociation,
    FileSystemAccessPolicy,
    CommandExecutionMode,
    ServerMetricsPolicy,
    MainPolicyInfo,
};
use uuid::Uuid;



/// Serializes the given policy information into a JSON value.
/// Returns a `PgError` if serialization fails.
fn serialize_policy_info<T: serde::Serialize>(policy_info: T) -> Result<serde_json::Value, PgError> {
    serde_json::to_value(policy_info).map_err(|e| PgError::Custom(format!("Failed to serialize policy info: {}", e)))
}


pub async fn get_policy(db_pool: &PgPool, organization_id: Uuid, policy_id: i64) -> PgResult<Option<MainPolicyInfo>> {
    let client = db_pool.get().await?;

    let row = client
        .query_opt(
            r#"
            SELECT
                policy_id,
                policy_name,
                policy_description,
                command_execution_policy_mode,
                interactive_shell_policy,
                server_metrics_policy,
                file_system_access_policy,
                server_logs_access_policy,
                server_process_management_policy,
                system_service_management_policy,
                cron_job_management_policy,
                firewall_management_policy,
                ssh_key_management_policy,
                container_management_policy,
                created_at,
                updated_at
            FROM server_access_policy
            WHERE
                organization_id = $1
                AND policy_id = $2
            "#,
            &[&organization_id, &policy_id],
        )
        .await?;

    Ok(row.map(MainPolicyInfo::from))
}


pub async fn list_policy_command_associations(db_pool: &PgPool, organization_id: Uuid, policy_id: i64) -> PgResult<Vec<SAPcommandAssociation>> {
    let client = db_pool.get().await?;

    let rows = client
        .query(
            r#"
            SELECT
                sapc.server_access_policy_id,
                sapc.command_id,
                sapc.requires_approval
            FROM server_access_policy_commands sapc
            INNER JOIN server_access_policy sap
                ON sap.policy_id = sapc.server_access_policy_id
            WHERE
                sap.organization_id = $1
                AND sap.policy_id = $2
            "#,
            &[
                &organization_id,
                &policy_id,
            ],
        )
        .await?;

    Ok(SAPcommandAssociation::from_rows(rows))
}


pub async fn list_policies(db_pool: &PgPool, organization_id: Uuid, list_policy_dto: ListPolicyDto) -> PgResult<Vec<PartialPolicyInfo>> {
    let client = db_pool.get().await?;

    let rows = client
        .query(
            r#"
            SELECT
                policy_id,
                policy_name,
                policy_description,
                created_at,
                updated_at
            FROM server_access_policy
            WHERE
                organization_id = $1
                AND ($2::text IS NULL OR policy_name ILIKE '%' || $2 || '%')
            LIMIT $3
            OFFSET $4
            "#,
            &[
                &organization_id,
                &list_policy_dto.policy_name,
                &list_policy_dto.limit,
                &list_policy_dto.offset,
            ],
        )
        .await?;

    Ok(PartialPolicyInfo::from_rows(rows))
}


pub async fn create_policy(db_pool: &PgPool, organization_id: Uuid, create_policy_dto: CreatePolicyDto) -> PgResult<i64> {
    let mut client = db_pool.get().await?;

    let transaction = client.transaction().await?;

    // First insert the new policy into the database
    let row = transaction
        .query_one(
            r#"
            INSERT INTO server_access_policy (
                organization_id,
                policy_name,
                policy_description,
                command_execution_policy_mode,
                interactive_shell_policy,
                server_metrics_policy,
                file_system_access_policy,
                server_logs_access_policy,
                server_process_management_policy,
                system_service_management_policy,
                cron_job_management_policy,
                firewall_management_policy,
                ssh_key_management_policy,
                container_management_policy
            ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14)
            RETURNING policy_id
            "#,
            &[
                &organization_id,
                &create_policy_dto.policy_name,
                &create_policy_dto.policy_description,
                &create_policy_dto.command_execution_policy_mode,
                &create_policy_dto.interactive_shell_policy,
                &create_policy_dto.server_metrics_policy,
                &create_policy_dto.file_system_access_policy,
                &create_policy_dto.server_logs_access_policy,
                &create_policy_dto.server_process_management_policy,
                &create_policy_dto.system_service_management_policy,
                &create_policy_dto.cron_job_management_policy,
                &create_policy_dto.firewall_management_policy,
                &create_policy_dto.ssh_key_management_policy,
                &create_policy_dto.container_management_policy,
            ],
        )
        .await?;

    // If we reach this point, the policy was successfully inserted into the database
    let policy_id: i64 = row.get("policy_id");

    // So, create the many-to-many associations for server_access_policy_commands

    // Collect the command IDs and requires_approval flags from the DTO
    let command_ids = &create_policy_dto
        .command_template_associations
        .iter()
        .map(|association| association.command_id)
        .collect::<Vec<i64>>();

    // Collect the requires_approval flags from the DTO
    let requires_approval_flags = &create_policy_dto
        .command_template_associations
        .iter()
        .map(|association| association.requires_approval)
        .collect::<Vec<bool>>();

    // Insert the many-to-many associations for server_access_policy_commands
    transaction
        .execute(
            r#"
            INSERT INTO server_access_policy_commands
                (server_access_policy_id, command_id, requires_approval)
            SELECT
                $1,
                command_id,
                requires_approval
            FROM UNNEST($2::BIGINT[], $3::BOOLEAN[])
                AS associations(command_id, requires_approval)
            "#,
            &[&policy_id, &command_ids, &requires_approval_flags],
        )
        .await?;

    transaction.commit().await?;

    Ok(policy_id)
}


pub async fn delete_policy(db_pool: &PgPool, organization_id: uuid::Uuid, policy_id: i64) -> PgResult<u64> {
    let client = db_pool.get().await?;

    let row = client
        .query_one(
            r#"
            SELECT EXISTS (
                SELECT 1
                FROM server
                WHERE organization_id = $1
                    AND server_access_policy_id = $2
            )
            "#,
            &[&organization_id, &policy_id],
        )
        .await?;

    let has_associated_servers: bool = row.get(0);

    // If there are associated servers, the policy cannot be deleted
    if has_associated_servers {
        return Err(PgError::Custom("Policy has some associated servers and cannot be deleted".into()));
    }

    let result = client
        .execute(
            r#"
            DELETE FROM server_access_policy
            WHERE organization_id = $1
                AND server_access_policy_id = $2
            "#,
            &[&organization_id, &policy_id],
        )
        .await?;

    Ok(result)
}


pub async fn update_policy_base_info(db_pool: &PgPool, organization_id: uuid::Uuid, policy_id: i64, name_info: UpdatePolicyBaseInfoDto) -> PgResult<u64> {
    let client = db_pool.get().await?;

    let result = client
        .execute(
            r#"
            UPDATE server_access_policy
            SET policy_name = $1,
                policy_description = $2,
                updated_at = NOW()
            WHERE organization_id = $3
                AND policy_id = $4
            "#,
            &[
                &name_info.policy_name,
                &name_info.description,
                &organization_id,
                &policy_id,
            ],
        )
        .await?;

    Ok(result)
}


pub async fn replace_interactive_shell_policy(db_pool: &PgPool, organization_id: uuid::Uuid, policy_id: i64, policy_info: InteractiveShellPolicy) -> PgResult<u64> {
    let client = db_pool.get().await?;

    let result = client
        .execute(
            r#"
            UPDATE server_access_policy
            SET interactive_shell_policy = $1,
                updated_at = NOW()
            WHERE organization_id = $2
                AND policy_id = $3
            "#,
            &[
                &serialize_policy_info(policy_info)?,
                &organization_id,
                &policy_id,
            ],
        )
        .await?;

    Ok(result)
}


pub async fn replace_server_metrics_policy(db_pool: &PgPool, organization_id: uuid::Uuid, policy_id: i64, policy_info: ServerMetricsPolicy) -> PgResult<u64> {
    let client = db_pool.get().await?;

    let result = client
        .execute(
            r#"
            UPDATE server_access_policy
            SET server_metrics_policy = $1,
                updated_at = NOW()
            WHERE organization_id = $2
                AND policy_id = $3
            "#,
            &[
                &serialize_policy_info(policy_info)?,
                &organization_id,
                &policy_id,
            ],
        )
        .await?;

    Ok(result)
}


pub async fn replace_file_system_access_policy(db_pool: &PgPool, organization_id: uuid::Uuid, policy_id: i64, policy_info: FileSystemAccessPolicy) -> PgResult<u64> {
    let client = db_pool.get().await?;

    let result = client
        .execute(
            r#"
            UPDATE server_access_policy
            SET file_system_access_policy = $1,
                updated_at = NOW()
            WHERE organization_id = $2
                AND policy_id = $3
            "#,
            &[
                &serialize_policy_info(policy_info)?,
                &organization_id,
                &policy_id,
            ],
        )
        .await?;

    Ok(result)
}


pub async fn replace_server_logs_access_policy(db_pool: &PgPool, organization_id: uuid::Uuid, policy_id: i64, policy_info: ServerLogsAccessPolicy) -> PgResult<u64> {
    let client = db_pool.get().await?;

    let result = client
        .execute(
            r#"
            UPDATE server_access_policy
            SET server_logs_access_policy = $1,
                updated_at = NOW()
            WHERE organization_id = $2
                AND policy_id = $3
            "#,
            &[
                &serialize_policy_info(policy_info)?,
                &organization_id,
                &policy_id,
            ],
        )
        .await?;

    Ok(result)
}


pub async fn replace_server_process_management_policy(db_pool: &PgPool, organization_id: uuid::Uuid, policy_id: i64, policy_info: ServerProcessManagementPolicy) -> PgResult<u64> {
    let client = db_pool.get().await?;

    let result = client
        .execute(
            r#"
            UPDATE server_access_policy
            SET server_process_management_policy = $1,
                updated_at = NOW()
            WHERE organization_id = $2
                AND policy_id = $3
            "#,
            &[
                &serialize_policy_info(policy_info)?,
                &organization_id,
                &policy_id,
            ],
        )
        .await?;

    Ok(result)
}


pub async fn replace_system_service_management_policy(db_pool: &PgPool, organization_id: uuid::Uuid, policy_id: i64, policy_info: SystemServiceManagementPolicy) -> PgResult<u64> {
    let client = db_pool.get().await?;

    let result = client
        .execute(
            r#"
            UPDATE server_access_policy
            SET system_service_management_policy = $1,
                updated_at = NOW()
            WHERE organization_id = $2
                AND policy_id = $3
            "#,
            &[
                &serialize_policy_info(policy_info)?,
                &organization_id,
                &policy_id,
            ],
        )
        .await?;

    Ok(result)
}


pub async fn replace_cron_job_management_policy(db_pool: &PgPool, organization_id: uuid::Uuid, policy_id: i64, policy_info: CronJobManagementPolicy) -> PgResult<u64> {
    let client = db_pool.get().await?;

    let result = client
        .execute(
            r#"
            UPDATE server_access_policy
            SET cron_job_management_policy = $1,
                updated_at = NOW()
            WHERE organization_id = $2
                AND policy_id = $3
            "#,
            &[
                &serialize_policy_info(policy_info)?,
                &organization_id,
                &policy_id,
            ],
        )
        .await?;

    Ok(result)
}


pub async fn replace_firewall_management_policy(db_pool: &PgPool, organization_id: uuid::Uuid, policy_id: i64, policy_info: FirewallManagementPolicy) -> PgResult<u64> {
    let client = db_pool.get().await?;

    let result = client
        .execute(
            r#"
            UPDATE server_access_policy
            SET firewall_management_policy = $1,
                updated_at = NOW()
            WHERE organization_id = $2
                AND policy_id = $3
            "#,
            &[
                &serialize_policy_info(policy_info)?,
                &organization_id,
                &policy_id,
            ],
        )
        .await?;

    Ok(result)
}


pub async fn replace_ssh_key_management_policy(db_pool: &PgPool, organization_id: uuid::Uuid, policy_id: i64, policy_info: SSHKeyManagementPolicy) -> PgResult<u64> {
    let client = db_pool.get().await?;

    let result = client
        .execute(
            r#"
            UPDATE server_access_policy
            SET ssh_key_management_policy = $1,
                updated_at = NOW()
            WHERE organization_id = $2
                AND policy_id = $3
            "#,
            &[
                &serialize_policy_info(policy_info)?,
                &organization_id,
                &policy_id,
            ],
        )
        .await?;

    Ok(result)
}


pub async fn replace_container_management_policy(db_pool: &PgPool, organization_id: uuid::Uuid, policy_id: i64, policy_info: ContainerManagementPolicy) -> PgResult<u64> {
    let client = db_pool.get().await?;

    let result = client
        .execute(
            r#"
            UPDATE server_access_policy
            SET container_management_policy = $1,
                updated_at = NOW()
            WHERE organization_id = $2
                AND policy_id = $3
            "#,
            &[
                &serialize_policy_info(policy_info)?,
                &organization_id,
                &policy_id,
            ],
        )
        .await?;

    Ok(result)
}


pub async fn update_policy_command_associations(db_pool: &PgPool, organization_id: uuid::Uuid, policy_id: i64, policy_info: UpdatePolicyCADto) -> PgResult<u64> {
    let mut client = db_pool.get().await?;
    let transaction = client.transaction().await?;

    // 1. Update execution mode
    let result = transaction
        .execute(
            r#"
            UPDATE server_access_policy
            SET command_execution_policy_mode = $1,
                updated_at = NOW()
            WHERE organization_id = $2
                AND policy_id = $3
            "#,
            &[
                &policy_info.command_execution_policy_mode,
                &organization_id,
                &policy_id,
            ],
        )
        .await?;

    if result == 0 {
        transaction.rollback().await?;
        return Err(PgError::Custom("Policy not found".into()));
    }

    // 2. Remove existing command associations
    transaction
        .execute(
            r#"
            DELETE FROM server_access_policy_commands
            WHERE server_access_policy_id = $1
            "#,
            &[&policy_id],
        )
        .await?;

    // 3. Insert associations only when mode is SELECTIVE
    if policy_info.command_execution_policy_mode == CommandExecutionMode::Selective {
        let command_ids: Vec<i64> = policy_info
            .command_template_associations
            .iter()
            .map(|association| association.command_id)
            .collect();
    
        let requires_approval: Vec<bool> = policy_info
            .command_template_associations
            .iter()
            .map(|association| association.requires_approval)
            .collect();
    
        transaction
            .execute(
                r#"
                INSERT INTO server_access_policy_commands
                    (server_access_policy_id, command_id, requires_approval)
                SELECT
                    $1,
                    command_id,
                    requires_approval
                FROM UNNEST($2::BIGINT[], $3::BOOLEAN[])
                    AS associations(command_id, requires_approval)
                "#,
                &[
                    &policy_id,
                    &command_ids,
                    &requires_approval,
                ],
            )
            .await?;
    }

    transaction.commit().await?;

    Ok(result)
}
