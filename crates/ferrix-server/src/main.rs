use std::env::{self, VarError};
use std::error::Error;

use axum::Router;
use axum::http::StatusCode;
use axum::routing::get;
use tokio::net::TcpListener;
use tower_http::trace::{DefaultMakeSpan, DefaultOnResponse, TraceLayer};
use tracing::{Level, info};

const LISTEN_ADDRESS_VARIABLE: &str = "FERRIX_LISTEN_ADDRESS";
const DEFAULT_LISTEN_ADDRESS: &str = "127.0.0.1:3000";

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    tracing_subscriber::fmt().json().try_init()?;

    let address = match env::var(LISTEN_ADDRESS_VARIABLE) {
        Ok(address) => address,
        Err(VarError::NotPresent) => DEFAULT_LISTEN_ADDRESS.to_owned(),
        Err(error) => return Err(format!("{LISTEN_ADDRESS_VARIABLE}: {error}").into()),
    };
    let listener = TcpListener::bind(&address)
        .await
        .map_err(|error| format!("cannot listen on {address:?}: {error}"))?;
    info!(address = %listener.local_addr()?, "listening");

    axum::serve(listener, router()).await?;
    Ok(())
}

fn router() -> Router {
    // Instance-level routes live below `/-/`, apart from the paths of groups and projects.
    Router::new().route("/-/health", get(StatusCode::OK)).layer(
        TraceLayer::new_for_http()
            .make_span_with(DefaultMakeSpan::new().level(Level::INFO))
            .on_response(DefaultOnResponse::new().level(Level::INFO)),
    )
}
