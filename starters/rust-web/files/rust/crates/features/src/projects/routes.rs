use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use platform::{
    ApiResult, AppError, AppState, Caller, ErrorBody, JsonBody, Page, PageQuery, PathId,
    QueryParams,
};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use super::store;
use super::types::{Project, ProjectInput};

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list, create))
        .routes(routes!(get, update))
        .routes(routes!(archive))
}

/// Newest first, archived projects included.
#[utoipa::path(get, path = "/v1/projects", operation_id = "listProjects", params(PageQuery),
    responses((status = 200, body = Page<Project>), (status = "4XX", body = ErrorBody)))]
async fn list(
    State(state): State<AppState>,
    caller: Caller,
    QueryParams(query): QueryParams<PageQuery>,
) -> ApiResult<Json<Page<Project>>> {
    let page = query.check()?;
    let mut db = state.db.acquire().await?;
    Ok(Json(store::list(&mut db, caller.tenant_id, page).await?))
}

#[utoipa::path(get, path = "/v1/projects/{id}", operation_id = "getProject", params(("id" = Uuid, Path)),
    responses((status = 200, body = Project), (status = "4XX", body = ErrorBody)))]
async fn get(
    State(state): State<AppState>,
    caller: Caller,
    PathId(id): PathId,
) -> ApiResult<Json<Project>> {
    let mut db = state.db.acquire().await?;
    Ok(Json(store::get(&mut db, caller.tenant_id, id).await?))
}

/// The name is unique in the tenant; a second one is a 409.
#[utoipa::path(post, path = "/v1/projects", operation_id = "createProject", request_body = ProjectInput,
    responses((status = 201, body = Project), (status = "4XX", body = ErrorBody)))]
async fn create(
    State(state): State<AppState>,
    caller: Caller,
    JsonBody(input): JsonBody<ProjectInput>,
) -> ApiResult<(StatusCode, Json<Project>)> {
    let input = input.check()?;
    let mut tx = state.db.begin().await?;
    let project = store::create(&mut tx, caller.tenant_id, &input).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(project)))
}

/// An archived project cannot be changed.
#[utoipa::path(patch, path = "/v1/projects/{id}", operation_id = "updateProject", params(("id" = Uuid, Path)),
    request_body = ProjectInput,
    responses((status = 200, body = Project), (status = "4XX", body = ErrorBody)))]
async fn update(
    State(state): State<AppState>,
    caller: Caller,
    PathId(id): PathId,
    JsonBody(input): JsonBody<ProjectInput>,
) -> ApiResult<Json<Project>> {
    let input = input.check()?;
    let mut tx = state.db.begin().await?;
    let current = store::get_for_update(&mut tx, caller.tenant_id, id).await?;
    if current.is_archived {
        return Err(AppError::conflict("This project is archived."));
    }
    let project = store::update(&mut tx, caller.tenant_id, id, &input).await?;
    tx.commit().await?;
    Ok(Json(project))
}

/// Admins only. Archiving twice is not an error.
#[utoipa::path(post, path = "/v1/projects/{id}/archive", operation_id = "archiveProject",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = Project), (status = "4XX", body = ErrorBody)))]
async fn archive(
    State(state): State<AppState>,
    caller: Caller,
    PathId(id): PathId,
) -> ApiResult<Json<Project>> {
    caller.require_admin()?;
    let mut tx = state.db.begin().await?;
    let project = store::archive(&mut tx, caller.tenant_id, id).await?;
    tx.commit().await?;
    Ok(Json(project))
}
