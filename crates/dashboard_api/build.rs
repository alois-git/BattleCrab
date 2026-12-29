//! Creates an empty `web/dashboard/dist` if it does not exist. The built website is not in
//! git, and `#[derive(RustEmbed)]` does not compile without the folder.
//!
//! It does not run Bun, so the workspace also builds on a machine without it.
//! `web::serve_spa` then answers "frontend not built". To build the real website:
//!
//!     cd web/dashboard && bun install && bun run build
//!     cargo build --release -p dashboard_api

use std::path::PathBuf;

fn main() {
    let manifest_dir =
        std::env::var("CARGO_MANIFEST_DIR").expect("cargo always sets CARGO_MANIFEST_DIR");
    let dist = PathBuf::from(manifest_dir).join("../../web/dashboard/dist");

    if let Err(e) = std::fs::create_dir_all(&dist) {
        panic!("cannot create {} for the embedded SPA: {e}", dist.display());
    }

    // Re-run when the built frontend changes so a release build re-embeds it
    // instead of baking in a stale bundle.
    println!("cargo:rerun-if-changed={}", dist.display());

    let is_empty = std::fs::read_dir(&dist)
        .map(|mut entries| entries.next().is_none())
        .unwrap_or(true);

    if is_empty {
        println!(
            "cargo:warning=web/dashboard/dist is empty — dashboard_api will serve a \
             'frontend not built' placeholder. Run `bun install && bun run build` in \
             web/dashboard to build the SPA."
        );
    }
}
