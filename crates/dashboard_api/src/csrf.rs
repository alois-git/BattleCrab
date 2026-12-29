//! Protects against requests that another website sends in the user's name (CSRF).
//!
//! `SameSite=Lax` keeps the cookie out of most such requests, but some browsers still send
//! it with a form POST. So every request that changes something must also carry a custom
//! header, which a form cannot set. A script on another site cannot send it either, because
//! the browser asks this server first.
//!
//! GET and HEAD are exempt, so they must never change anything.

use axum::extract::Request;
use axum::http::{Method, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

pub const REQUIRED_HEADER: &str = "x-requested-with";

pub async fn require_custom_header(request: Request, next: Next) -> Response {
    let is_safe = matches!(
        *request.method(),
        Method::GET | Method::HEAD | Method::OPTIONS
    );

    if !is_safe && !request.headers().contains_key(REQUIRED_HEADER) {
        return (
            StatusCode::FORBIDDEN,
            axum::Json(serde_json::json!({
                "error": { "code": "csrf", "message": "missing X-Requested-With header" }
            })),
        )
            .into_response();
    }

    next.run(request).await
}
