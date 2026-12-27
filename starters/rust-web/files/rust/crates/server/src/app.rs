use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::middleware::from_fn;
use axum::routing::get;
use axum::{Json, Router};
use platform::{AppError, AppState, ErrorCode, with_request_id};
use utoipa::OpenApi as _;
use utoipa::openapi::OpenApi;
use utoipa_axum::router::OpenApiRouter;

#[derive(utoipa::OpenApi)]
#[openapi(info(title = "API"), components(schemas(platform::ErrorBody)))]
struct Description;

#[derive(utoipa::ToSchema, serde::Serialize)]
struct Health {
    status: &'static str,
}

/// Every route of the service and its description.
pub(crate) fn router(state: AppState) -> Router {
    let (features, _) = described();
    features
        .route("/health", get(async || Json(Health { status: "ok" })))
        .route("/ready", get(ready))
        .fallback(async |_: Request| AppError::not_found())
        .method_not_allowed_fallback(async || AppError::new(ErrorCode::MethodNotAllowed))
        .layer(from_fn(with_request_id))
        .with_state(state)
}

pub(crate) fn description() -> OpenApi {
    described().1
}

fn described() -> (Router<AppState>, OpenApi) {
    OpenApiRouter::with_openapi(Description::openapi())
        .merge(features::router())
        .split_for_parts()
}

async fn ready(State(state): State<AppState>) -> (StatusCode, Json<Health>) {
    match sqlx::query("SELECT 1").execute(&state.db).await {
        Ok(_) => (StatusCode::OK, Json(Health { status: "ok" })),
        Err(error) => {
            tracing::warn!(%error, "the database does not answer");
            let status = "degraded";
            (StatusCode::SERVICE_UNAVAILABLE, Json(Health { status }))
        }
    }
}
