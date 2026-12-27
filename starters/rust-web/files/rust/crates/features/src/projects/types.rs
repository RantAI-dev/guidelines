use platform::{ApiResult, Check, Instant};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// A project as the API returns it, read straight from its row.
#[derive(Debug, Serialize, sqlx::FromRow, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct Project {
    pub(super) id: Uuid,
    pub(super) name: String,
    pub(super) is_archived: bool,
    pub(super) created_at: Instant,
    pub(super) updated_at: Instant,
}

/// The body of a create and of a change.
#[derive(Debug, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct ProjectInput {
    #[schema(min_length = 1, max_length = 120)]
    pub(super) name: String,
}

impl ProjectInput {
    /// The input with its values cleaned, or every field that is wrong.
    pub(super) fn check(self) -> ApiResult<Self> {
        let mut check = Check::new();
        let name = check.text("name", &self.name, 1..=120);
        check.finish()?;
        Ok(Self { name })
    }
}
