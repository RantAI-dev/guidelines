use axum::extract::Request;
use axum::http::HeaderValue;
use axum::middleware::Next;
use axum::response::Response;
use uuid::Uuid;

use crate::api_error::sent_request_id;

tokio::task_local! {
    static REQUEST_ID: String;
}

/// The outermost layer: gives the request an id, puts it on the response, writes one log line.
pub async fn with_request_id(request: Request, next: Next) -> Response {
    let id = sent_request_id(request.headers())
        .map_or_else(|| Uuid::now_v7().to_string(), ToOwned::to_owned);
    let (method, path) = (request.method().clone(), request.uri().path().to_owned());
    let started = std::time::Instant::now();
    let mut response = REQUEST_ID.scope(id.clone(), next.run(request)).await;
    if let Ok(value) = HeaderValue::from_str(&id) {
        response.headers_mut().insert("x-request-id", value);
    }
    let duration_ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
    let status = response.status().as_u16();
    tracing::info!(request_id = id, %method, path, status, duration_ms, "request");
    response
}

pub(crate) fn current_request_id() -> String {
    REQUEST_ID
        .try_with(Clone::clone)
        .unwrap_or_else(|_| Uuid::now_v7().to_string())
}
