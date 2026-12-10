use super::dto::{ListPolicyDto, CreatePolicyDto, UpdatePolicyBaseInfoDto, UpdatePolicyDto, PartialPolicyInfo};
use super::model::{MainPolicyInfo, SAPcommandAssociation};
use crate::errors::{PgResult, PgPool, PgError};
use uuid::Uuid;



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
                server_access_policy_id,
                command_id,
                requires_approval
            FROM server_access_policy_commands
            WHERE
                organization_id = $1
                AND server_access_policy_id = $2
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
                (policy_id, command_id, requires_approval)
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


// pub async fn count_policy_associations(db_pool: &PgPool, organization_id: uuid::Uuid, policy_id: i64) -> PgResult<i64> {
//     let client = db_pool.get().await?;

//     let row = client
//         .query_one(
//             r#"
//             SELECT COUNT(*) AS association_count
//             FROM app_user au
//             JOIN access_restriction_policy arp
//                 ON arp.policy_id = au.access_restriction_policy_id
//             WHERE arp.organization_id = $1
//               AND arp.policy_id = $2
//             "#,
//             &[&organization_id, &policy_id],
//         )
//         .await?;

//     Ok(row.get("association_count"))
// }


// pub async fn delete_policy(db_pool: &PgPool, organization_id: uuid::Uuid, policy_id: i64) -> PgResult<u64> {
//     let client = db_pool.get().await?;

//     let result = client
//         .execute(
//             r#"
//             DELETE FROM access_restriction_policy
//             WHERE organization_id = $1
//               AND policy_id = $2
//             "#,
//             &[&organization_id, &policy_id],
//         )
//         .await?;

//     Ok(result)
// }


// pub async fn update_policy_base_info(db_pool: &PgPool, organization_id: uuid::Uuid, policy_id: i64, name_info: UpdatePolicyBaseInfoDto) -> PgResult<u64> {
//     let client = db_pool.get().await?;

//     let result = client
//         .execute(
//             r#"
//             UPDATE access_restriction_policy
//             SET policy_name = $1,
//                 policy_description = $2
//             WHERE organization_id = $3
//               AND policy_id = $4
//             "#,
//             &[
//                 &name_info.policy_name,
//                 &name_info.description,
//                 &organization_id,
//                 &policy_id,
//             ],
//         )
//         .await?;

//     Ok(result)
// }


// pub async fn update_full_policy(db_pool: &PgPool, organization_id: uuid::Uuid, policy_id: i64, full_policy_info: UpdatePolicyDto) -> PgResult<u64> {
//     let client = db_pool.get().await?;

//     let result = client
//         .execute(
//             r#"
//             UPDATE access_restriction_policy
//             SET enforce_totp_2fa = $1,
//                 enforce_email_2fa = $2,
//                 has_ip_restriction = $3,
//                 has_geo_restriction = $4,
//                 allow_device_logins = $5,
//                 allowed_ips = $6,
//                 allowed_geo_locations = $7
//             WHERE organization_id = $8
//               AND policy_id = $9
//             "#,
//             &[
//                 &full_policy_info.enforce_totp_2fa,
//                 &full_policy_info.enforce_email_2fa,
//                 &full_policy_info.set_ip_restriction,
//                 &full_policy_info.set_geo_restriction,
//                 &full_policy_info.allow_device_logins,
//                 &full_policy_info.allowed_ips,
//                 &full_policy_info.allowed_geo_locations,
//                 &organization_id,
//                 &policy_id,
//             ],
//         )
//         .await?;

//     Ok(result)
// }
