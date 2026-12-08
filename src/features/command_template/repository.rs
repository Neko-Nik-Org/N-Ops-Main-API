use deadpool_postgres::Pool as PgPool;
use super::dto::CmdTemplateDto;
use super::model::ResourceTag;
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
