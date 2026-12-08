use pg_row_derive::RowFrom;
use serde::Serialize;
use uuid::Uuid;



#[derive(Serialize, RowFrom)]
pub struct CommandTemplate {
    pub command_id: i64,
    pub organization_id: Uuid,

    pub template: String,
    pub description: String,
    pub is_streaming: bool,
}
