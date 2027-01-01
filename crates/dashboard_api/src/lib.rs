//! The REST API of the web dashboard: registering and managing accounts. The design is in
//! `docs/DASHBOARD.md`.
//!
//! - Passwords are stored as `Base64(SHA1(pw))`, because the game client requires it (§3.1,
//!   §5.2).
//! - `characters` is only read, because the game server keeps characters in memory and
//!   overwrites the table (§3.2).
//! - Sessions and mail links are signed, so they need no tables (§5.3, §5.4). Monitoring
//!   samples are in a separate `metrics.db` (`monitor`).

pub mod auth;
pub mod config;
pub mod cors;
pub mod csrf;
pub mod db;
pub mod error;
pub mod items;
pub mod logsearch;
pub mod mail;
pub mod monitor;
pub mod routes;
pub mod state;
pub mod turnstile;
pub mod web;

use std::time::Duration;

use axum::Router;
use axum::http::request::Parts;
use axum::http::{HeaderValue, Method, header};
use tower_http::compression::CompressionLayer;
use tower_http::cors::{AllowOrigin, CorsLayer};
use tower_http::trace::TraceLayer;

use crate::state::AppState;

/// Lets the website call this API from another origin (`battlecrab.com` calls
/// `api.battlecrab.com`).
///
/// - `cors::OriginPolicy` decides which origins are allowed. Allowing every origin would
///   let any website use a logged-in user's account.
/// - `Allow-Credentials: true` is needed, or the browser does not send the session cookie.
/// - `X-Requested-With` must be allowed, because `csrf.rs` refuses changes without it.
///
/// The cookie can stay `SameSite=Lax`, because both hosts belong to the same site. A
/// website on another domain would need `SameSite=None`.
fn cors_layer(state: &AppState) -> CorsLayer {
    let policy = state.origin_policy.clone();

    if policy.is_empty() {
        tracing::warn!(
            "AllowedOrigins is empty — no browser origin may call this API. \
             Set it to the site's domain, e.g. battlecrab.com"
        );
    } else {
        tracing::info!("CORS origin rules: {:?}", policy.rules());
    }

    // Ask `OriginPolicy` for each request instead of listing the origins, so every
    // subdomain works.
    let allow_origin = AllowOrigin::predicate(move |origin: &HeaderValue, _parts: &Parts| {
        origin
            .to_str()
            .map(|origin| policy.allows(origin))
            .unwrap_or(false)
    });

    CorsLayer::new()
        .allow_origin(allow_origin)
        .allow_credentials(true)
        .allow_methods([Method::GET, Method::POST, Method::OPTIONS])
        .allow_headers([
            header::CONTENT_TYPE,
            header::HeaderName::from_static("x-requested-with"),
        ])
        .max_age(Duration::from_secs(600))
}

/// The public website and its API. It has no admin routes: those are in [`admin_app`].
pub fn app(state: AppState) -> Router {
    // Layer order matters: CORS is outermost so that *error* responses carry the
    // headers too. Without that a 401 or 429 reaches the browser as an opaque
    // "network error" and the SPA cannot show why the request failed.
    let api = routes::website_router()
        // Only for the API, because the website itself only answers GET requests. OPTIONS
        // requests pass, so that browsers can ask for permission.
        .layer(axum::middleware::from_fn(csrf::require_custom_header))
        .layer(cors_layer(&state));

    Router::new()
        .nest("/api/v1", api)
        .fallback(web::serve_website)
        .layer(CompressionLayer::new())
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

/// The admin page and its API, for `AdminBindAddress` and `AdminPort`. No other website may
/// call it, so it has no CORS rules.
pub fn admin_app(state: AppState) -> Router {
    let api = routes::admin_router().layer(axum::middleware::from_fn(csrf::require_custom_header));

    Router::new()
        .nest("/api/v1", api)
        .fallback(web::serve_admin_page)
        .layer(CompressionLayer::new())
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
