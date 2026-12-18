//! The WASM, JavaScript and CSS that cargo-leptos builds. Release builds contain them, see
//! `build.rs`. Other builds read them from disk and also work if they are missing.

#[cfg(any(test, embedded_assets))]
mod embedded;

#[cfg(not(embedded_assets))]
pub(crate) use on_disk::{OUTPUT_NAME, router};
#[cfg(embedded_assets)]
pub(crate) use release::{OUTPUT_NAME, router};

/// Below `/-/`, apart from the paths of groups and projects.
pub(crate) const URL_DIRECTORY: &str = "-/assets";

#[cfg(embedded_assets)]
mod release {
    use axum::Router;
    // Only the assets on disk need it, and Cargo reports unused dependencies.
    use tower_http as _;

    use super::embedded::{self, Asset};

    // Written by `build.rs`.
    include!(concat!(env!("OUT_DIR"), "/assets.rs"));

    pub(crate) fn router() -> Router {
        embedded::router(ASSETS)
    }
}

#[cfg(not(embedded_assets))]
mod on_disk {
    use axum::Router;
    use axum::http::{HeaderValue, header};
    use tower_http::services::ServeDir;
    use tower_http::set_header::SetResponseHeaderLayer;

    pub(crate) const OUTPUT_NAME: &str = "ferrix";
    const DIRECTORY: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../target/site/pkg");

    pub(crate) fn router() -> Router {
        Router::new()
            .fallback_service(ServeDir::new(DIRECTORY))
            // The names stay the same when the content changes.
            .layer(SetResponseHeaderLayer::overriding(
                header::CACHE_CONTROL,
                const { HeaderValue::from_static("no-cache") },
            ))
    }
}
