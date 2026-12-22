//! `GET /` in the locale of the `Accept-Language` header: `en`, `de` and, in debug builds, `en-XA`.

use axum::{Router, routing::get};
use tower_http::services::ServeDir;

#[tokio::main]
async fn main() {
    any_spawner::Executor::init_tokio().unwrap();
    let app = Router::new()
        .route("/", get(leptos_axum::render_app_to_stream(translations::app::page)))
        .route("/api/{*name}", axum::routing::post(leptos_axum::handle_server_fns))
        .nest_service("/pkg", ServeDir::new("site/pkg"));
    let address = std::env::var("ADDRESS").unwrap_or_else(|_| "127.0.0.1:3089".into());
    let listener = tokio::net::TcpListener::bind(&address).await.unwrap();
    println!("listening on http://{address}");
    axum::serve(listener, app).await.unwrap();
}
