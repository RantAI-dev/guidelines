//! Calls a feature over HTTP in a test, as a signed-in user, against a real database.

#![allow(
    clippy::unwrap_used,
    reason = "test support: a failure here is a failed test"
)]

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use futures_util::future::join_all;
use http_body_util::BodyExt as _;
use serde_json::Value;
use sqlx::PgPool;
use tower::ServiceExt as _;
use utoipa_axum::router::OpenApiRouter;
use uuid::Uuid;

use crate::{AppState, issue_token};

pub struct TestApp {
    router: Router,
    db: PgPool,
}

pub struct TestUser {
    router: Router,
    token: String,
}

#[derive(Debug)]
pub struct TestResponse {
    pub status: StatusCode,
    /// The JSON body, or null when there is none.
    pub body: Value,
}

impl TestApp {
    pub fn new(db: PgPool, router: OpenApiRouter<AppState>) -> Self {
        let (router, _) = router.split_for_parts();
        Self {
            router: router.with_state(AppState { db: db.clone() }),
            db,
        }
    }

    /// A new tenant with an admin.
    pub async fn admin(&self) -> TestUser {
        let tenant_id = Uuid::now_v7();
        sqlx::query("INSERT INTO tenants (id, name) VALUES ($1, 'Test')")
            .bind(tenant_id)
            .execute(&self.db)
            .await
            .unwrap();
        self.user(tenant_id, "admin").await
    }

    /// A member of the same tenant as `other`.
    pub async fn member_with(&self, other: &TestUser) -> TestUser {
        let tenant_id: Uuid =
            sqlx::query_scalar("SELECT tenant_id FROM access_tokens WHERE token_hash = $1")
                .bind(hex::encode(<sha2::Sha256 as sha2::Digest>::digest(
                    other.token.as_bytes(),
                )))
                .fetch_one(&self.db)
                .await
                .unwrap();
        self.user(tenant_id, "member").await
    }

    /// Somebody without a token.
    pub fn stranger(&self) -> TestUser {
        TestUser {
            router: self.router.clone(),
            token: String::new(),
        }
    }

    async fn user(&self, tenant_id: Uuid, role: &str) -> TestUser {
        let user_id = Uuid::now_v7();
        sqlx::query("INSERT INTO users (id, tenant_id, email, role) VALUES ($1, $2, $3, $4)")
            .bind(user_id)
            .bind(tenant_id)
            .bind(format!("{user_id}@example.test"))
            .bind(role)
            .execute(&self.db)
            .await
            .unwrap();
        let mut connection = self.db.acquire().await.unwrap();
        TestUser {
            router: self.router.clone(),
            token: issue_token(&mut connection, user_id, 1).await.unwrap(),
        }
    }
}

impl TestUser {
    pub async fn get(&self, path: &str) -> TestResponse {
        self.send("GET", path, None).await
    }

    pub async fn post(&self, path: &str, body: Value) -> TestResponse {
        self.send("POST", path, Some(body)).await
    }

    /// The same request `times` times at the same moment, for a rule two callers can race for.
    pub async fn post_at_once(&self, path: &str, body: Value, times: usize) -> Vec<TestResponse> {
        join_all((0..times).map(|_| self.post(path, body.clone()))).await
    }

    pub async fn patch(&self, path: &str, body: Value) -> TestResponse {
        self.send("PATCH", path, Some(body)).await
    }

    pub async fn delete(&self, path: &str) -> TestResponse {
        self.send("DELETE", path, None).await
    }

    pub async fn send(&self, method: &str, path: &str, body: Option<Value>) -> TestResponse {
        let mut request = Request::builder().method(method).uri(path);
        if !self.token.is_empty() {
            request = request.header(header::AUTHORIZATION, format!("Bearer {}", self.token));
        }
        let body = body.map_or_else(Body::empty, |json| Body::from(json.to_string()));
        let request = request
            .header(header::CONTENT_TYPE, "application/json")
            .body(body)
            .unwrap();
        let response = self.router.clone().oneshot(request).await.unwrap();
        let status = response.status();
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        TestResponse {
            status,
            body: serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        }
    }
}

impl TestResponse {
    /// The status and the error code, which is what a client branches on: `(409, "conflict")`.
    #[must_use]
    pub fn error(&self) -> (u16, &str) {
        let code = self.body.pointer("/error/code").and_then(Value::as_str);
        (self.status.as_u16(), code.unwrap_or("no error code"))
    }

    /// The fields an `invalid_request` names, in order: `["/name"]`.
    #[must_use]
    pub fn bad_fields(&self) -> Vec<&str> {
        let errors = self.body.pointer("/error/errors").and_then(Value::as_array);
        errors
            .into_iter()
            .flatten()
            .filter_map(|error| error.get("field").and_then(Value::as_str))
            .collect()
    }

    /// The `id` of a created record.
    #[must_use]
    pub fn id(&self) -> &str {
        self.body.get("id").and_then(Value::as_str).unwrap()
    }
}
