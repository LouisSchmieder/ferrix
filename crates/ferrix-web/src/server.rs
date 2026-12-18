use any_spawner::Executor;
use axum::Router;
use axum::routing::get;

use crate::assets;
use crate::pages::StartPage;

/// Serves the pages and the assets they load.
pub fn router() -> Router {
    // Fails only if an executor is set already, which then stays in use.
    let _ = Executor::init_tokio();
    Router::new()
        .route("/", get(leptos_axum::render_app_to_stream(StartPage)))
        .nest(&format!("/{}", assets::URL_DIRECTORY), assets::router())
}
