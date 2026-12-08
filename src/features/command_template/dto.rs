use serde::Deserialize;



#[derive(Deserialize)]
pub struct CmdTemplateDto {
    pub template: String,
    pub description: String,
    pub is_streaming: bool,
}


#[derive(Deserialize)]
pub struct ListTemplatesQuery {
    pub template: Option<String>,   // Optional filter by template name
    pub sort_ascending: bool,   // Indicates if the results should be sorted in ascending order
    pub limit: i64,
    pub offset: i64,
}
