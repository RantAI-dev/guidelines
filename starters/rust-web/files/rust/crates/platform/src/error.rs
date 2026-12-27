use axum::response::{IntoResponse, Response};

use crate::request_id::current_request_id;
use crate::{ApiError, ErrorCode, FieldError};

pub type ApiResult<T> = Result<T, AppError>;

/// Why a request failed. A handler returns it with `?`; the response body is built here only.
#[derive(Debug)]
pub struct AppError(ApiError);

impl AppError {
    #[must_use]
    pub const fn new(code: ErrorCode) -> Self {
        Self(ApiError::new(code))
    }

    /// It does not exist, or it belongs to another tenant. The caller cannot tell which.
    #[must_use]
    pub const fn not_found() -> Self {
        Self::new(ErrorCode::NotFound)
    }

    #[must_use]
    pub const fn forbidden() -> Self {
        Self::new(ErrorCode::PermissionDenied)
    }

    /// A duplicate, or the wrong state for this action. The message is for a person.
    #[must_use]
    pub fn conflict(message: &str) -> Self {
        Self(ApiError::new(ErrorCode::Conflict).message(message))
    }

    /// One bad query or path parameter. For a body, use [`crate::Check`].
    #[must_use]
    pub fn field(name: &str, message: &str) -> Self {
        Self::fields(vec![FieldError::new(name.to_owned(), message.to_owned())])
    }

    #[must_use]
    pub(crate) fn fields(errors: Vec<FieldError>) -> Self {
        Self(ApiError::invalid(errors))
    }

    #[must_use]
    pub(crate) fn invalid(message: &str) -> Self {
        Self(ApiError::new(ErrorCode::InvalidRequest).message(message))
    }

    /// A bug on our side. The cause goes to the log and never to the caller.
    pub fn internal(cause: impl std::fmt::Display) -> Self {
        let request_id = current_request_id();
        tracing::error!(error = %cause, request_id, "request failed");
        Self::new(ErrorCode::Internal)
    }

    #[must_use]
    pub const fn code(&self) -> ErrorCode {
        self.0.code
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        self.0.into_response(&current_request_id())
    }
}

/// So that `?` on a query is enough: no row is a 404, a unique constraint is a 409, a missing
/// reference is a 400, and anything else is a 500 with the cause in the log.
impl From<sqlx::Error> for AppError {
    fn from(error: sqlx::Error) -> Self {
        if matches!(error, sqlx::Error::RowNotFound) {
            return Self::not_found();
        }
        let kind = error.as_database_error().map(|database| database.kind());
        match kind {
            Some(sqlx::error::ErrorKind::UniqueViolation) => {
                Self::conflict("A record with these values already exists.")
            }
            Some(sqlx::error::ErrorKind::ForeignKeyViolation) => {
                Self::invalid("A record this request refers to does not exist.")
            }
            _ => Self::internal(error),
        }
    }
}
