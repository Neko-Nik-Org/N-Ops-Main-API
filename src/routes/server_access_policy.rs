use actix_web::{HttpResponse, delete, get, post, put, patch, web};
use crate::features::users::SessionUser;
use crate::errors::ApiResponse;
use crate::state::AppState;
use crate::features::server_access_policy::{
    ServerProcessManagementPolicy,
    SystemServiceManagementPolicy,
    ContainerManagementPolicy,
    FirewallManagementPolicy,
    UpdatePolicyBaseInfoDto,
    CronJobManagementPolicy,
    ServerLogsAccessPolicy,
    SSHKeyManagementPolicy,
    InteractiveShellPolicy,
    FileSystemAccessPolicy,
    ServerMetricsPolicy,
    UpdatePolicyCADto,
    CreatePolicyDto,
    ListPolicyDto,
    self
};



#[get("/get/policy/{policy_id}")]
pub async fn fetch_policy(session_user: web::ReqData<SessionUser>, path: web::Path<i64>, state: web::Data<AppState>) -> ApiResponse {
    let session_user = session_user.into_inner();
    let policy_id = path.into_inner();

    // Validate that the session user has the required permissions
    session_user.has_all_permissions(&["policy:sa:view"])?;

    // Get the server access policy using the provided data and the session user's context
    let policy_data = server_access_policy::get_policy(&state.pg_pool, session_user.organization_id, policy_id).await?;
    if policy_data.is_none() {
        return Ok(HttpResponse::NotFound().finish());
    }

    Ok(HttpResponse::Ok().json(policy_data))
}


#[get("/get/associations/{policy_id}")]
pub async fn list_policy_command_associations(session_user: web::ReqData<SessionUser>, path: web::Path<i64>, state: web::Data<AppState>) -> ApiResponse {
    let session_user = session_user.into_inner();
    let policy_id = path.into_inner();

    // Validate that the session user has the required permissions
    session_user.has_all_permissions(&["policy:sa:view"])?;

    // Get the server access policy using the provided data and the session user's context
    let policy_command_associations = server_access_policy::list_policy_command_associations(&state.pg_pool, session_user.organization_id, policy_id).await?;
    if policy_command_associations.is_empty() {
        return Ok(HttpResponse::NotFound().finish());
    }

    Ok(HttpResponse::Ok().json(policy_command_associations))
}


#[get("/list")]
pub async fn list_policies(session_user: web::ReqData<SessionUser>, path: web::Query<ListPolicyDto>, state: web::Data<AppState>) -> ApiResponse {
    let session_user = session_user.into_inner();
    let list_policy_dto = path.into_inner();

    // Validate that the session user has the required permissions
    session_user.has_all_permissions(&["policy:sa:view"])?;

    // Get the tag using the provided data and the session user's context
    let policy_data = server_access_policy::list_policies(&state.pg_pool, session_user.organization_id, list_policy_dto).await?;

    Ok(HttpResponse::Ok().json(policy_data))
}


#[post("/create")]
pub async fn create_policy(session_user: web::ReqData<SessionUser>, body: web::Json<CreatePolicyDto>, state: web::Data<AppState>) -> ApiResponse {
    let session_user = session_user.into_inner();
    let create_policy_dto = body.into_inner();

    // Validate that the session user has the required permissions
    session_user.has_all_permissions(&["policy:sa:view", "policy:sa:create"])?;

    // Create the policy and get its ID
    let policy_id = server_access_policy::create_policy(&state.pg_pool, session_user.organization_id, create_policy_dto).await?;

    Ok(HttpResponse::Created().json(policy_id))
}


#[delete("/delete/{policy_id}")]
pub async fn delete_policy(session_user: web::ReqData<SessionUser>, path: web::Path<i64>, state: web::Data<AppState>) -> ApiResponse {
    let session_user = session_user.into_inner();
    let policy_id = path.into_inner();

    // Validate that the session user has the required permissions
    session_user.has_all_permissions(&["policy:sa:view", "policy:sa:delete"])?;

    // Delete the policy - Fails if the policy has some associated servers
    server_access_policy::delete_policy(&state.pg_pool, session_user.organization_id, policy_id).await?;

    Ok(HttpResponse::NoContent().finish())
}


#[patch("/update/info/{policy_id}")]
pub async fn update_policy_info(session_user: web::ReqData<SessionUser>, path: web::Path<i64>, body: web::Json<UpdatePolicyBaseInfoDto>, state: web::Data<AppState>) -> ApiResponse {
    let session_user = session_user.into_inner();
    let policy_id = path.into_inner();
    let update_policy_dto = body.into_inner();

    // Validate that the session user has the required permissions
    session_user.has_all_permissions(&["policy:sa:view", "policy:sa:edit"])?;

    // Update the policy using the provided data and the session user's context
    let result = server_access_policy::update_policy_base_info(&state.pg_pool, session_user.organization_id, policy_id, update_policy_dto).await?;
    if result == 0 {
        return Ok(HttpResponse::NotAcceptable().json("Failed to update policy"));
    }

    Ok(HttpResponse::Ok().finish())
}


#[patch("/update/interactive-shell/{policy_id}")]
pub async fn update_interactive_shell_policy(session_user: web::ReqData<SessionUser>, path: web::Path<i64>, body: web::Json<InteractiveShellPolicy>, state: web::Data<AppState>) -> ApiResponse {
    let session_user = session_user.into_inner();
    let policy_id = path.into_inner();
    let update_policy_dto = body.into_inner();

    // Validate that the session user has the required permissions
    session_user.has_all_permissions(&["policy:sa:view", "policy:sa:edit"])?;

    // Update the policy using the provided data and the session user's context
    let result = server_access_policy::replace_interactive_shell_policy(&state.pg_pool, session_user.organization_id, policy_id, update_policy_dto).await?;
    if result == 0 {
        return Ok(HttpResponse::NotAcceptable().json("Failed to update policy"));
    }

    Ok(HttpResponse::Ok().finish())
}


#[patch("/update/server-metrics/{policy_id}")]
pub async fn update_server_metrics_policy(session_user: web::ReqData<SessionUser>, path: web::Path<i64>, body: web::Json<ServerMetricsPolicy>, state: web::Data<AppState>) -> ApiResponse {
    let session_user = session_user.into_inner();
    let policy_id = path.into_inner();
    let update_policy_dto = body.into_inner();

    // Validate that the session user has the required permissions
    session_user.has_all_permissions(&["policy:sa:view", "policy:sa:edit"])?;

    // Update the policy using the provided data and the session user's context
    let result = server_access_policy::replace_server_metrics_policy(&state.pg_pool, session_user.organization_id, policy_id, update_policy_dto).await?;
    if result == 0 {
        return Ok(HttpResponse::NotAcceptable().json("Failed to update policy"));
    }

    Ok(HttpResponse::Ok().finish())
}


#[patch("/update/file-system-access/{policy_id}")]
pub async fn update_file_system_access_policy(session_user: web::ReqData<SessionUser>, path: web::Path<i64>, body: web::Json<FileSystemAccessPolicy>, state: web::Data<AppState>) -> ApiResponse {
    let session_user = session_user.into_inner();
    let policy_id = path.into_inner();
    let update_policy_dto = body.into_inner();

    // Validate that the session user has the required permissions
    session_user.has_all_permissions(&["policy:sa:view", "policy:sa:edit"])?;

    // Update the policy using the provided data and the session user's context
    let result = server_access_policy::replace_file_system_access_policy(&state.pg_pool, session_user.organization_id, policy_id, update_policy_dto).await?;
    if result == 0 {
        return Ok(HttpResponse::NotAcceptable().json("Failed to update policy"));
    }

    Ok(HttpResponse::Ok().finish())
}


#[patch("/update/server-logs/{policy_id}")]
pub async fn update_server_logs_access_policy(session_user: web::ReqData<SessionUser>, path: web::Path<i64>, body: web::Json<ServerLogsAccessPolicy>, state: web::Data<AppState>) -> ApiResponse {
    let session_user = session_user.into_inner();
    let policy_id = path.into_inner();
    let update_policy_dto = body.into_inner();

    // Validate that the session user has the required permissions
    session_user.has_all_permissions(&["policy:sa:view", "policy:sa:edit"])?;

    // Update the policy using the provided data and the session user's context
    let result = server_access_policy::replace_server_logs_access_policy(&state.pg_pool, session_user.organization_id, policy_id, update_policy_dto).await?;
    if result == 0 {
        return Ok(HttpResponse::NotAcceptable().json("Failed to update policy"));
    }

    Ok(HttpResponse::Ok().finish())
}


#[patch("/update/server-process/{policy_id}")]
pub async fn update_server_process_management_policy(session_user: web::ReqData<SessionUser>, path: web::Path<i64>, body: web::Json<ServerProcessManagementPolicy>, state: web::Data<AppState>) -> ApiResponse {
    let session_user = session_user.into_inner();
    let policy_id = path.into_inner();
    let update_policy_dto = body.into_inner();

    // Validate that the session user has the required permissions
    session_user.has_all_permissions(&["policy:sa:view", "policy:sa:edit"])?;

    // Update the policy using the provided data and the session user's context
    let result = server_access_policy::replace_server_process_management_policy(&state.pg_pool, session_user.organization_id, policy_id, update_policy_dto).await?;
    if result == 0 {
        return Ok(HttpResponse::NotAcceptable().json("Failed to update policy"));
    }

    Ok(HttpResponse::Ok().finish())
}


#[patch("/update/system-service/{policy_id}")]
pub async fn update_system_service_management_policy(session_user: web::ReqData<SessionUser>, path: web::Path<i64>, body: web::Json<SystemServiceManagementPolicy>, state: web::Data<AppState>) -> ApiResponse {
    let session_user = session_user.into_inner();
    let policy_id = path.into_inner();
    let update_policy_dto = body.into_inner();

    // Validate that the session user has the required permissions
    session_user.has_all_permissions(&["policy:sa:view", "policy:sa:edit"])?;

    // Update the policy using the provided data and the session user's context
    let result = server_access_policy::replace_system_service_management_policy(&state.pg_pool, session_user.organization_id, policy_id, update_policy_dto).await?;
    if result == 0 {
        return Ok(HttpResponse::NotAcceptable().json("Failed to update policy"));
    }

    Ok(HttpResponse::Ok().finish())
}


#[patch("/update/cron-job/{policy_id}")]
pub async fn update_cron_job_management_policy(session_user: web::ReqData<SessionUser>, path: web::Path<i64>, body: web::Json<CronJobManagementPolicy>, state: web::Data<AppState>) -> ApiResponse {
    let session_user = session_user.into_inner();
    let policy_id = path.into_inner();
    let update_policy_dto = body.into_inner();

    // Validate that the session user has the required permissions
    session_user.has_all_permissions(&["policy:sa:view", "policy:sa:edit"])?;

    // Update the policy using the provided data and the session user's context
    let result = server_access_policy::replace_cron_job_management_policy(&state.pg_pool, session_user.organization_id, policy_id, update_policy_dto).await?;
    if result == 0 {
        return Ok(HttpResponse::NotAcceptable().json("Failed to update policy"));
    }

    Ok(HttpResponse::Ok().finish())
}


#[patch("/update/firewall/{policy_id}")]
pub async fn update_firewall_management_policy(session_user: web::ReqData<SessionUser>, path: web::Path<i64>, body: web::Json<FirewallManagementPolicy>, state: web::Data<AppState>) -> ApiResponse {
    let session_user = session_user.into_inner();
    let policy_id = path.into_inner();
    let update_policy_dto = body.into_inner();

    // Validate that the session user has the required permissions
    session_user.has_all_permissions(&["policy:sa:view", "policy:sa:edit"])?;

    // Update the policy using the provided data and the session user's context
    let result = server_access_policy::replace_firewall_management_policy(&state.pg_pool, session_user.organization_id, policy_id, update_policy_dto).await?;
    if result == 0 {
        return Ok(HttpResponse::NotAcceptable().json("Failed to update policy"));
    }

    Ok(HttpResponse::Ok().finish())
}


#[patch("/update/ssh-key/{policy_id}")]
pub async fn update_ssh_key_management_policy(session_user: web::ReqData<SessionUser>, path: web::Path<i64>, body: web::Json<SSHKeyManagementPolicy>, state: web::Data<AppState>) -> ApiResponse {
    let session_user = session_user.into_inner();
    let policy_id = path.into_inner();
    let update_policy_dto = body.into_inner();

    // Validate that the session user has the required permissions
    session_user.has_all_permissions(&["policy:sa:view", "policy:sa:edit"])?;

    // Update the policy using the provided data and the session user's context
    let result = server_access_policy::replace_ssh_key_management_policy(&state.pg_pool, session_user.organization_id, policy_id, update_policy_dto).await?;
    if result == 0 {
        return Ok(HttpResponse::NotAcceptable().json("Failed to update policy"));
    }

    Ok(HttpResponse::Ok().finish())
}


#[patch("/update/container/{policy_id}")]
pub async fn update_container_management_policy(session_user: web::ReqData<SessionUser>, path: web::Path<i64>, body: web::Json<ContainerManagementPolicy>, state: web::Data<AppState>) -> ApiResponse {
    let session_user = session_user.into_inner();
    let policy_id = path.into_inner();
    let update_policy_dto = body.into_inner();

    // Validate that the session user has the required permissions
    session_user.has_all_permissions(&["policy:sa:view", "policy:sa:edit"])?;

    // Update the policy using the provided data and the session user's context
    let result = server_access_policy::replace_container_management_policy(&state.pg_pool, session_user.organization_id, policy_id, update_policy_dto).await?;
    if result == 0 {
        return Ok(HttpResponse::NotAcceptable().json("Failed to update policy"));
    }

    Ok(HttpResponse::Ok().finish())
}


#[put("/update/associations/{policy_id}")]
pub async fn update_policy_command_associations(session_user: web::ReqData<SessionUser>, path: web::Path<i64>, body: web::Json<UpdatePolicyCADto>, state: web::Data<AppState>) -> ApiResponse {
    let session_user = session_user.into_inner();
    let policy_id = path.into_inner();
    let update_policy_cmd_asoc_dto = body.into_inner();

    // Validate that the session user has the required permissions
    session_user.has_all_permissions(&["policy:sa:view", "policy:sa:edit"])?;

    // Update the policy command associations
    let result = server_access_policy::update_policy_command_associations(&state.pg_pool, session_user.organization_id, policy_id, update_policy_cmd_asoc_dto).await?;
    if result == 0 {
        return Ok(HttpResponse::NotAcceptable().json("Failed to update policy"));
    }

    Ok(HttpResponse::Ok().finish())
}
