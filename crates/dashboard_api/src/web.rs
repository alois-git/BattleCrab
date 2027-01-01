//! Serves the website and the admin page. Release builds contain their files, and debug
//! builds read them from disk (DASHBOARD.md §9).

use axum::http::{StatusCode, Uri, header};
use axum::response::{IntoResponse, Response};
use rust_embed::RustEmbed;

#[derive(RustEmbed)]
#[folder = "../../web/dashboard/dist"]
struct Website;

#[derive(RustEmbed)]
#[folder = "../../web/dashboard/dist-admin"]
struct AdminPage;

pub async fn serve_website(uri: Uri) -> Response {
    serve::<Website>(uri)
}

pub async fn serve_admin_page(uri: Uri) -> Response {
    serve::<AdminPage>(uri)
}

/// Static file if one matches, otherwise `index.html` so client-side routes
/// survive a hard refresh.
fn serve<Files: RustEmbed>(uri: Uri) -> Response {
    let path = uri.path().trim_start_matches('/');

    if let Some(response) = asset::<Files>(path) {
        return response;
    }

    // An unknown `/api/` address must answer 404 and not the website with a 200.
    if path.starts_with("api/") {
        return (StatusCode::NOT_FOUND, "not found").into_response();
    }

    asset::<Files>("index.html").unwrap_or_else(|| {
        (
            StatusCode::NOT_FOUND,
            "frontend not built — run `bun run build` in web/dashboard",
        )
            .into_response()
    })
}

fn asset<Files: RustEmbed>(path: &str) -> Option<Response> {
    let file = Files::get(path)?;
    let mime = mime_guess::from_path(path).first_or_octet_stream();

    // Hashed filenames can be cached hard. The two that are NOT hashed cannot
    // be: a year-long immutable cache on either pins a stale copy that no
    // deploy can dislodge.
    let cache_control = match path {
        // A stale shell references bundles the deploy has already deleted.
        "index.html" => "no-cache",
        // The picture for link previews. Its address never changes, so with `immutable`
        // other sites would never load a new picture.
        "og-image.jpg" => "public, max-age=86400",
        _ => "public, max-age=31536000, immutable",
    };

    Some(
        (
            [
                (header::CONTENT_TYPE, mime.as_ref()),
                (header::CACHE_CONTROL, cache_control),
            ],
            file.data.into_owned(),
        )
            .into_response(),
    )
}
