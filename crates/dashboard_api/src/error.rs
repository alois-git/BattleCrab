//! One error type for every handler, rendered as the envelope the SPA expects:
//! `{"error": {"code": "...", "message": "..."}}`.

use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde_json::json;

#[derive(Debug, thiserror::Error)]
pub enum ApiError {
    #[error("{0}")]
    BadRequest(String),

    /// Deliberately vague at the edge: never distinguish "no such account" from
    /// "wrong password" (DASHBOARD.md §5.2).
    #[error("invalid credentials")]
    InvalidCredentials,

    #[error("authentication required")]
    Unauthorized,

    #[error("username is already taken")]
    LoginTaken,

    /// This tells anyone who asks that the address is registered. The alternative, "check
    /// your inbox", would leave users stuck who forgot that they signed up. The password
    /// reset never tells.
    #[error("an account already exists for that email address")]
    EmailTaken,

    /// The address on file has not been confirmed, and the endpoint requires it.
    #[error("please confirm your email address first")]
    EmailNotVerified,

    /// The master account already owns as many game accounts as it may.
    #[error("you can have at most {0} game accounts")]
    TooManyGameAccounts(usize),

    #[error("registration is currently disabled")]
    RegistrationDisabled,

    /// The user is logged in but cannot do this: they are not an admin, or the other
    /// account has the same level or a higher one.
    #[error("you don't have permission to do that")]
    Forbidden,

    /// The account exists and the password was right, but `accessLevel < 0`.
    /// Only ever returned *after* the password verified, so it is not an
    /// enumeration oracle.
    #[error("this account is suspended")]
    AccountBanned,

    #[error("not found")]
    NotFound,

    #[error("too many attempts, try again later")]
    RateLimited,

    /// The endpoint demands a captcha and none was sent. Distinct from
    /// `RateLimited` so the SPA knows to render the widget and retry.
    #[error("please complete the captcha and try again")]
    CaptchaRequired,

    /// The captcha is wrong, too old or used already, or Cloudflare could not be reached.
    /// The log says which.
    #[error("captcha verification failed, please try again")]
    CaptchaFailed,

    #[error("this link is invalid or has expired")]
    InvalidToken,

    /// The feature is off or could not start, such as the monitoring without
    /// `MonitorTargets`. The 503 tells the client that the address itself is right.
    #[error("{0}")]
    Unavailable(&'static str),

    /// A game or login server this request needed did not answer.
    #[error("{0}")]
    Upstream(String),

    #[error("internal error")]
    Internal(#[from] anyhow_lite::Error),
}

/// Minimal stand-in so we don't pull `anyhow` in just for opaque internals.
pub mod anyhow_lite {
    #[derive(Debug, thiserror::Error)]
    #[error("{0}")]
    pub struct Error(pub String);
}

impl From<models::sea_orm::DbErr> for ApiError {
    fn from(e: models::sea_orm::DbErr) -> Self {
        // The message is only logged, because it can contain SQL and paths.
        tracing::error!("database error: {e}");
        ApiError::Internal(anyhow_lite::Error("database error".into()))
    }
}

impl From<crate::turnstile::CaptchaError> for ApiError {
    fn from(e: crate::turnstile::CaptchaError) -> Self {
        use crate::turnstile::CaptchaError;
        match e {
            CaptchaError::Missing => ApiError::CaptchaRequired,
            // Fail closed: an unreachable siteverify answers like a bad token.
            CaptchaError::Rejected | CaptchaError::Unavailable => ApiError::CaptchaFailed,
        }
    }
}

impl From<sqlx::Error> for ApiError {
    fn from(e: sqlx::Error) -> Self {
        // The message is only logged, because it can contain SQL and paths.
        tracing::error!("database error: {e}");
        ApiError::Internal(anyhow_lite::Error("database error".into()))
    }
}

impl ApiError {
    fn parts(&self) -> (StatusCode, &'static str) {
        match self {
            ApiError::BadRequest(_) => (StatusCode::BAD_REQUEST, "bad_request"),
            ApiError::InvalidCredentials => (StatusCode::UNAUTHORIZED, "invalid_credentials"),
            ApiError::Unauthorized => (StatusCode::UNAUTHORIZED, "unauthorized"),
            ApiError::LoginTaken => (StatusCode::CONFLICT, "login_taken"),
            ApiError::EmailTaken => (StatusCode::CONFLICT, "email_taken"),
            ApiError::EmailNotVerified => (StatusCode::FORBIDDEN, "email_not_verified"),
            ApiError::TooManyGameAccounts(_) => (StatusCode::CONFLICT, "too_many_game_accounts"),
            ApiError::RegistrationDisabled => (StatusCode::FORBIDDEN, "registration_disabled"),
            ApiError::Forbidden => (StatusCode::FORBIDDEN, "forbidden"),
            ApiError::AccountBanned => (StatusCode::FORBIDDEN, "account_banned"),
            ApiError::NotFound => (StatusCode::NOT_FOUND, "not_found"),
            ApiError::RateLimited => (StatusCode::TOO_MANY_REQUESTS, "rate_limited"),
            ApiError::CaptchaRequired => (StatusCode::TOO_MANY_REQUESTS, "captcha_required"),
            ApiError::CaptchaFailed => (StatusCode::FORBIDDEN, "captcha_failed"),
            ApiError::InvalidToken => (StatusCode::BAD_REQUEST, "invalid_token"),
            ApiError::Unavailable(_) => (StatusCode::SERVICE_UNAVAILABLE, "unavailable"),
            ApiError::Upstream(_) => (StatusCode::BAD_GATEWAY, "upstream"),
            ApiError::Internal(_) => (StatusCode::INTERNAL_SERVER_ERROR, "internal"),
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, code) = self.parts();
        let message = self.to_string();
        (
            status,
            Json(json!({ "error": { "code": code, "message": message } })),
        )
            .into_response()
    }
}

pub type ApiResult<T> = Result<T, ApiError>;
