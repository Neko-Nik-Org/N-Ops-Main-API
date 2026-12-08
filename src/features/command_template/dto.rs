use serde::Deserialize;



#[derive(Deserialize)]
pub struct CmdTemplateDto {
    pub template: String,
    pub description: String,
    pub is_streaming: bool,
}
