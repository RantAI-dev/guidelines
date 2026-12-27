use platform::{ApiResult, Page, PageRequest};
use sqlx::PgConnection;
use uuid::Uuid;

use super::types::{Project, ProjectInput};

pub(super) async fn list(
    db: &mut PgConnection,
    tenant_id: Uuid,
    page: PageRequest,
) -> ApiResult<Page<Project>> {
    let rows = sqlx::query_as::<_, Project>(
        "SELECT * FROM projects
         WHERE tenant_id = $1 AND ($2::uuid IS NULL OR id < $2)
         ORDER BY id DESC LIMIT $3",
    )
    .bind(tenant_id)
    .bind(page.after)
    .bind(page.fetch)
    .fetch_all(db)
    .await?;
    Ok(Page::new(rows, page, |project| project.id))
}

pub(super) async fn get(db: &mut PgConnection, tenant_id: Uuid, id: Uuid) -> ApiResult<Project> {
    let project = sqlx::query_as("SELECT * FROM projects WHERE tenant_id = $1 AND id = $2")
        .bind(tenant_id)
        .bind(id)
        .fetch_one(db)
        .await?;
    Ok(project)
}

/// Reads a row and holds it until the transaction ends. Use it when a rule depends on the row's
/// current state, so that two requests at once cannot both pass the rule.
pub(super) async fn get_for_update(
    db: &mut PgConnection,
    tenant_id: Uuid,
    id: Uuid,
) -> ApiResult<Project> {
    let project =
        sqlx::query_as("SELECT * FROM projects WHERE tenant_id = $1 AND id = $2 FOR UPDATE")
            .bind(tenant_id)
            .bind(id)
            .fetch_one(db)
            .await?;
    Ok(project)
}

pub(super) async fn create(
    db: &mut PgConnection,
    tenant_id: Uuid,
    input: &ProjectInput,
) -> ApiResult<Project> {
    let project = sqlx::query_as(
        "INSERT INTO projects (id, tenant_id, name) VALUES ($1, $2, $3) RETURNING *",
    )
    .bind(Uuid::now_v7())
    .bind(tenant_id)
    .bind(&input.name)
    .fetch_one(db)
    .await?;
    Ok(project)
}

pub(super) async fn update(
    db: &mut PgConnection,
    tenant_id: Uuid,
    id: Uuid,
    input: &ProjectInput,
) -> ApiResult<Project> {
    let project = sqlx::query_as(
        "UPDATE projects SET name = $3, updated_at = now()
         WHERE tenant_id = $1 AND id = $2 RETURNING *",
    )
    .bind(tenant_id)
    .bind(id)
    .bind(&input.name)
    .fetch_one(db)
    .await?;
    Ok(project)
}

pub(super) async fn archive(
    db: &mut PgConnection,
    tenant_id: Uuid,
    id: Uuid,
) -> ApiResult<Project> {
    let project = sqlx::query_as(
        "UPDATE projects SET is_archived = true, updated_at = now()
         WHERE tenant_id = $1 AND id = $2 RETURNING *",
    )
    .bind(tenant_id)
    .bind(id)
    .fetch_one(db)
    .await?;
    Ok(project)
}
