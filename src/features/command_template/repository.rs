use super::dto::{CmdTemplateDto, ListTemplatesQuery};
use deadpool_postgres::Pool as PgPool;
use super::model::CommandTemplate;
use crate::errors::PgResult;



pub async fn create_new_cmd_template(db_pool: &PgPool, organization_id: uuid::Uuid, cmd_template_data: &CmdTemplateDto) -> PgResult<u64> {
    let client = db_pool.get().await?;

    let result = client
        .execute(
            r#"
            INSERT INTO command_template (organization_id, template, description, is_streaming)
            VALUES ($1, $2, $3, $4)
            "#,
            &[
                &organization_id,
                &cmd_template_data.template,
                &cmd_template_data.description,
                &cmd_template_data.is_streaming
            ],
        )
        .await?;

    Ok(result)
}


pub async fn update_cmd_template(db_pool: &PgPool, organization_id: uuid::Uuid, command_id: i64, cmd_template_data: &CmdTemplateDto) -> PgResult<u64> {
    let client = db_pool.get().await?;

    let result = client
        .execute(
            r#"
            UPDATE command_template
            SET template = $1, description = $2, is_streaming = $3
            WHERE organization_id = $4 AND command_id = $5
            "#,
            &[
                &cmd_template_data.template,
                &cmd_template_data.description,
                &cmd_template_data.is_streaming,
                &organization_id,
                &command_id
            ],
        )
        .await?;

    Ok(result)
}


pub async fn list_cmd_templates(db_pool: &PgPool, organization_id: uuid::Uuid, query: &ListTemplatesQuery) -> PgResult<Vec<CommandTemplate>> {
    let client = db_pool.get().await?;

    let rows = client
        .query(
            r#"
            SELECT
                command_id,
                organization_id,
                template,
                description,
                is_streaming
            FROM command_template
            WHERE organization_id = $1
            AND ($2::TEXT IS NULL OR template ILIKE '%' || $2 || '%')
            ORDER BY
                CASE WHEN $3::BOOLEAN THEN template END ASC,
                CASE WHEN NOT $3::BOOLEAN THEN template END DESC
            LIMIT $4 OFFSET $5
            "#,
            &[
                &organization_id,
                &query.template,
                &query.sort_ascending,
                &query.limit,
                &query.offset
            ]
        ).await?;

    Ok(CommandTemplate::from_rows(rows))
}


pub async fn get_cmd_template(db_pool: &PgPool, organization_id: uuid::Uuid, command_id: i64) -> PgResult<Option<CommandTemplate>> {
    let client = db_pool.get().await?;

    let row = client
        .query_opt(
            r#"
            SELECT
                command_id,
                organization_id,
                template,
                description,
                is_streaming
            FROM command_template
            WHERE organization_id = $1 AND command_id = $2
            "#,
            &[
                &organization_id,
                &command_id
            ]
        ).await?;

    Ok(row.map(CommandTemplate::from))
}


pub async fn delete_cmd_template(db_pool: &PgPool, organization_id: uuid::Uuid, command_id: i64) -> PgResult<u64> {
    let client = db_pool.get().await?;

    let result = client
        .execute(
            r#"
            DELETE FROM command_template
            WHERE organization_id = $1 AND command_id = $2
            "#,
            &[
                &organization_id,
                &command_id
            ]
        )
        .await?;

    Ok(result)
}
