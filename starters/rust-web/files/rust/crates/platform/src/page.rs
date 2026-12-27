use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{ApiResult, AppError};

const DEFAULT_LIMIT: i64 = 50;
const MAX_LIMIT: i64 = 100;

/// The `?limit=&cursor=` of every list endpoint.
#[derive(Debug, Default, Deserialize, utoipa::IntoParams)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct PageQuery {
    /// How many rows to return: 50 when left out, at most 100.
    pub limit: Option<i64>,
    /// `nextCursor` of the page before this one.
    pub cursor: Option<String>,
}

/// A checked page request. In SQL: `($2::uuid IS NULL OR id < $2) ORDER BY id DESC LIMIT $3`,
/// binding `after` and `fetch`.
#[derive(Debug, Clone, Copy)]
pub struct PageRequest {
    pub after: Option<Uuid>,
    /// One row more than the page, which is how [`Page::new`] knows that there is a next page.
    pub fetch: i64,
}

impl PageQuery {
    pub fn check(&self) -> ApiResult<PageRequest> {
        let limit = self.limit.unwrap_or(DEFAULT_LIMIT);
        if limit < 1 {
            return Err(AppError::field("limit", "Use a limit of 1 or more."));
        }
        let after = match self.cursor.as_deref().map(Uuid::parse_str) {
            None => None,
            Some(Ok(id)) => Some(id),
            Some(Err(_)) => return Err(AppError::field("cursor", "Use the nextCursor of a page.")),
        };
        Ok(PageRequest {
            after,
            fetch: limit.min(MAX_LIMIT) + 1,
        })
    }
}

/// The body of every list endpoint. `next_cursor` is null on the last page.
#[derive(Debug, Serialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Page<T> {
    pub data: Vec<T>,
    #[schema(required)]
    pub next_cursor: Option<String>,
}

impl<T> Page<T> {
    /// `rows` as fetched with [`PageRequest::fetch`]; `id_of` is the id the rows are ordered by.
    pub fn new(mut rows: Vec<T>, request: PageRequest, id_of: impl Fn(&T) -> Uuid) -> Self {
        let size = usize::try_from(request.fetch - 1).unwrap_or(usize::MAX);
        let has_more = rows.len() > size;
        rows.truncate(size);
        let last = rows.last().filter(|_| has_more);
        Self {
            next_cursor: last.map(|row| id_of(row).to_string()),
            data: rows,
        }
    }
}
