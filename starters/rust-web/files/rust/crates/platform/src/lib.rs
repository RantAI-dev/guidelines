//! What every feature needs and no feature owns: who is calling, errors, request parsing, lists,
//! validation. It knows nothing about any feature. Features import from the root of this crate.

mod api_error;
mod caller;
mod check;
mod error;
mod error_codes;
mod extract;
mod nullable;
mod page;
mod request_id;
mod state;
#[cfg(feature = "testing")]
pub mod testing;
mod time;

pub use api_error::{ApiError, ErrorBody, FieldError};
pub use caller::{Caller, issue_token};
pub use check::Check;
pub use error::{ApiResult, AppError};
pub use error_codes::ErrorCode;
pub use extract::{JsonBody, PathId, QueryParams};
pub use nullable::Nullable;
pub use page::{Page, PageQuery, PageRequest};
pub use request_id::with_request_id;
pub use state::AppState;
pub use time::{Day, Instant};
