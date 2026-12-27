use axum::extract::FromRequestParts;
use axum::http::header::AUTHORIZATION;
use axum::http::request::Parts;
use rand::RngCore as _;
use sha2::{Digest as _, Sha256};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{ApiResult, AppError, AppState, ErrorCode};

/// Who sent this request. A handler that takes a `Caller` answers 401 to everybody else, and every
/// query filters by `caller.tenant_id`.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct Caller {
    pub tenant_id: Uuid,
    pub user_id: Uuid,
    role: String,
}

impl Caller {
    pub fn require_admin(&self) -> ApiResult<()> {
        if self.role == "admin" {
            return Ok(());
        }
        Err(AppError::forbidden())
    }
}

impl FromRequestParts<AppState> for Caller {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> ApiResult<Self> {
        let header = parts.headers.get(AUTHORIZATION);
        let token = header
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.strip_prefix("Bearer "))
            .ok_or(AppError::new(ErrorCode::Unauthenticated))?;
        let caller = sqlx::query_as::<_, Self>(
            "SELECT users.tenant_id, users.id AS user_id, users.role
             FROM access_tokens JOIN users ON users.id = access_tokens.user_id
             WHERE access_tokens.token_hash = $1 AND access_tokens.expires_at > now()",
        )
        .bind(hash(token))
        .fetch_optional(&state.db)
        .await?;
        caller.ok_or(AppError::new(ErrorCode::Unauthenticated))
    }
}

/// Makes a token that is valid for `days` and returns it. Only its hash is stored.
pub async fn issue_token(db: &mut PgConnection, user_id: Uuid, days: i32) -> ApiResult<String> {
    let mut secret = [0_u8; 32];
    rand::rng().fill_bytes(&mut secret);
    let token = hex::encode(secret);
    sqlx::query(
        "INSERT INTO access_tokens (id, tenant_id, user_id, token_hash, expires_at)
         SELECT $1, tenant_id, id, $3, now() + make_interval(days => $4) FROM users WHERE id = $2",
    )
    .bind(Uuid::now_v7())
    .bind(user_id)
    .bind(hash(&token))
    .bind(days)
    .execute(db)
    .await?;
    Ok(token)
}

fn hash(token: &str) -> String {
    hex::encode(Sha256::digest(token.as_bytes()))
}
