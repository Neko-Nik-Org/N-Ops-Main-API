use crate::features::command_template::{self, CmdTemplateDto, ListTemplatesQuery};
use actix_web::{HttpResponse, delete, get, post, put, web};
use crate::features::users::SessionUser;
use crate::errors::ApiResponse;
use crate::state::AppState;



#[post("/create")]
pub async fn create_command(session_user: web::ReqData<SessionUser>, data: web::Json<CmdTemplateDto>, state: web::Data<AppState>) -> ApiResponse {
    let session_user = session_user.into_inner();
    let new_project_data = data.into_inner(); 

    // Validate that the session user has the required permissions
    session_user.has_all_permissions(&["command_template:create"])?;

    // TODO: Validate the command template before creating it : https://github.com/Neko-Nik-Org/N-Ops-Command-Parser

    // Create the new command template
    let result = command_template::create_new_cmd_template(&state.pg_pool, session_user.organization_id, &new_project_data).await?;
    if result == 0 {
        return Ok(HttpResponse::NotAcceptable().body("Failed to create command template"));
    }

    Ok(HttpResponse::Created().finish())
}


#[put("/update/{command_id}")]
pub async fn update_command(session_user: web::ReqData<SessionUser>, path: web::Path<i64>, data: web::Json<CmdTemplateDto>, state: web::Data<AppState>) -> ApiResponse {
    let session_user = session_user.into_inner();
    let command_id = path.into_inner();
    let updated_data = data.into_inner();

    // Validate that the session user has the required permissions
    session_user.has_all_permissions(&["command_template:edit"])?;

    // TODO: Validate the command template before updating it : https://github.com/Neko-Nik-Org/N-Ops-Command-Parser

    // Update the command template
    let result = command_template::update_cmd_template(&state.pg_pool, session_user.organization_id, command_id, &updated_data).await?;
    if result == 0 {
        return Ok(HttpResponse::NotAcceptable().body("Failed to update command template"));
    }

    Ok(HttpResponse::Ok().finish())
}


#[get("/list")]
pub async fn list_commands(session_user: web::ReqData<SessionUser>, query: web::Query<ListTemplatesQuery>, state: web::Data<AppState>) -> ApiResponse {
    let session_user = session_user.into_inner();
    let list_cmd_query = query.into_inner();

    // List the command templates
    let templates = command_template::list_cmd_templates(&state.pg_pool, session_user.organization_id, &list_cmd_query).await?;

    Ok(HttpResponse::Ok().json(templates))
}


#[get("/get/{command_id}")]
pub async fn get_command(session_user: web::ReqData<SessionUser>, path: web::Path<i64>, state: web::Data<AppState>) -> ApiResponse {
    let session_user = session_user.into_inner();
    let command_id = path.into_inner();

    // Get the specific command template by ID
    let cmd_template = command_template::get_cmd_template(&state.pg_pool, session_user.organization_id, command_id).await?;

    Ok(HttpResponse::Ok().json(cmd_template))
}


#[delete("/delete/{command_id}")]
pub async fn delete_command(session_user: web::ReqData<SessionUser>, path: web::Path<i64>, state: web::Data<AppState>) -> ApiResponse {
    let session_user = session_user.into_inner();
    let command_id = path.into_inner();

    // Validate that the session user has the required permissions
    session_user.has_all_permissions(&["command_template:delete"])?;

    // Delete the command template
    let result = command_template::delete_cmd_template(&state.pg_pool, session_user.organization_id, command_id).await?;
    if result == 0 {
        return Ok(HttpResponse::NotFound().body("Command template not found, it may have already been deleted"));
    }

    Ok(HttpResponse::Ok().finish())
}
