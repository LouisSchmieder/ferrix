use any_spawner::Executor;
use axum::Router;
use axum::routing::get;
use ferrix_accounts::Accounts;

use crate::assets;
use crate::pages::{StartPage, invitation};

/// The address of an invitation is this path, a slash and the token. Logs must not contain it.
pub const INVITATION_PATH: &str = "/-/invitation";

/// Serves the pages and the assets they load.
pub fn router(accounts: Accounts) -> Router {
    // Fails only if an executor is set already, which then stays in use.
    let _ = Executor::init_tokio();
    Router::new()
        .route("/", get(leptos_axum::render_app_to_stream(StartPage)))
        .nest(INVITATION_PATH, invitation::router(accounts))
        .nest(&format!("/{}", assets::URL_DIRECTORY), assets::router())
}
