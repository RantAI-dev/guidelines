//! One folder per feature. `projects` is the example every other feature copies: start a new one
//! with `scripts/new-feature.sh <plural> <singular>`, which also writes the two lines below.

use platform::AppState;
use utoipa_axum::router::OpenApiRouter;

pub mod projects;
// new-feature: mod

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().merge(projects::router())
    // new-feature: router
}
