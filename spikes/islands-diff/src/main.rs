//! `GET /{a|b}/{multi|single}`, with `?cold` to compute the diff in the request and `?lazy` for
//! `content-visibility: auto`.

use std::{
    collections::HashMap,
    path::Path,
    sync::{Arc, Mutex},
    time::Instant,
};

use axum::{
    Router,
    body::Body,
    extract::{Path as UrlPath, Request, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::get,
};
use islands_diff::{
    app::{Variant, page},
    diff::{self, File},
    highlight,
};
use similar::ChangeTag;
use tower_http::services::ServeDir;

type Cache = Arc<Mutex<HashMap<String, Arc<Vec<File>>>>>;

#[tokio::main]
async fn main() {
    any_spawner::Executor::init_tokio().unwrap();
    highlight::load();
    let app = Router::new()
        .route("/{variant}/{data}", get(show))
        .nest_service("/pkg", ServeDir::new("site/pkg"))
        .with_state(Cache::default());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3074").await.unwrap();
    println!("listening");
    axum::serve(listener, app).await.unwrap();
}

async fn show(
    State(cache): State<Cache>,
    UrlPath((variant, data)): UrlPath<(String, String)>,
    request: Request<Body>,
) -> Response {
    let variant = match variant.as_str() {
        "a" => Variant::A,
        "b" => Variant::B,
        _ => return StatusCode::NOT_FOUND.into_response(),
    };
    if !["multi", "single"].contains(&data.as_str()) {
        return StatusCode::NOT_FOUND.into_response();
    }
    let query = request.uri().query().unwrap_or_default();
    let (cold, lazy) = (query.contains("cold"), query.contains("lazy"));

    let cached = cache.lock().unwrap().get(&data).cloned().filter(|_| !cold);
    let files = match cached {
        Some(files) => files,
        None => {
            let dir = Path::new("testdata").join(&data);
            let started = Instant::now();
            let files = tokio::task::spawn_blocking(move || Arc::new(diff::compute(&dir))).await.unwrap();
            let lines = || files.iter().flat_map(|file| file.hunks.iter().flatten());
            println!(
                "{data}: {} files, {} lines, {} changed, {} hunks, computed in {:?}",
                files.len(),
                lines().count(),
                lines().filter(|line| line.tag != ChangeTag::Equal).count(),
                files.iter().map(|file| file.hunks.len()).sum::<usize>(),
                started.elapsed(),
            );
            if !cold {
                cache.lock().unwrap().insert(data, files.clone());
            }
            files
        }
    };
    leptos_axum::render_app_to_stream(move || page(variant, files.clone(), lazy))(request)
        .await
        .into_response()
}
