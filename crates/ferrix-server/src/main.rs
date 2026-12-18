use std::env::{self, VarError};
use std::io::{self, Write};
use std::process::ExitCode;

use axum::Router;
use axum::http::StatusCode;
use axum::routing::get;
use ferrix_db::events::{SubscribeError, Subscribers};
use ferrix_db::jobs::{Handlers, Worker, WorkerSettings};
use tokio::net::TcpListener;
use tokio::runtime::Runtime;
use tower_http::trace::{DefaultMakeSpan, DefaultOnResponse, TraceLayer};
use tracing::{Level, error, info};

const DATABASE_URL_VARIABLE: &str = "FERRIX_DATABASE_URL";
const LISTEN_ADDRESS_VARIABLE: &str = "FERRIX_LISTEN_ADDRESS";
const DEFAULT_LISTEN_ADDRESS: &str = "127.0.0.1:3000";

/// Why the server stopped. The operator sees the message as the last log entry.
#[derive(Debug, thiserror::Error)]
enum ServerError {
    #[error(
        "{DATABASE_URL_VARIABLE} is not set; it must contain the address of a PostgreSQL database, such as postgres://user:password@localhost:5432/ferrix"
    )]
    MissingDatabaseUrl,
    // Without the value, which may contain a password.
    #[error("{0} is not valid Unicode")]
    NotUnicode(&'static str),
    #[error("cannot start the async runtime: {0}")]
    Runtime(io::Error),
    #[error(transparent)]
    Database(#[from] ferrix_db::Error),
    #[error(transparent)]
    Subscriber(#[from] SubscribeError),
    #[error("cannot listen on {address:?}: {source}")]
    Listen { address: String, source: io::Error },
    #[error("the server failed: {0}")]
    Serve(io::Error),
}

fn main() -> ExitCode {
    if let Err(error) = tracing_subscriber::fmt().json().try_init() {
        let _ = writeln!(io::stderr(), "cannot set up logging: {error}");
        return ExitCode::FAILURE;
    }
    let result = Runtime::new()
        .map_err(ServerError::Runtime)
        .and_then(|runtime| {
            let result = runtime.block_on(run());
            // Dropping the runtime would wait for a name lookup that is still running.
            runtime.shutdown_background();
            result
        });
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            error!("{error}");
            ExitCode::FAILURE
        }
    }
}

async fn run() -> Result<(), ServerError> {
    let database_url = setting(DATABASE_URL_VARIABLE)?.ok_or(ServerError::MissingDatabaseUrl)?;
    let address =
        setting(LISTEN_ADDRESS_VARIABLE)?.unwrap_or_else(|| DEFAULT_LISTEN_ADDRESS.to_owned());

    let database = ferrix_db::connect(&database_url).await?;
    ferrix_db::migrate(&database).await?;

    let mut handlers = handlers();
    // For the parts of Ferrix that store events. None exists yet.
    let _subscribers = subscribers(&mut handlers)?;
    let worker = Worker::new(database, handlers, WorkerSettings::default());
    tokio::spawn(worker.run());

    let listener = match TcpListener::bind(&address).await {
        Ok(listener) => listener,
        Err(source) => return Err(ServerError::Listen { address, source }),
    };
    let address = listener.local_addr().map_err(ServerError::Serve)?;
    info!(%address, "listening");

    axum::serve(listener, router())
        .await
        .map_err(ServerError::Serve)
}

/// The handlers of all kinds of job. The epics that need background work add theirs here.
fn handlers() -> Handlers {
    Handlers::new()
}

/// All subscribers to events. The epics that react to events add theirs here.
fn subscribers(_handlers: &mut Handlers) -> Result<Subscribers, SubscribeError> {
    Ok(Subscribers::new())
}

fn setting(variable: &'static str) -> Result<Option<String>, ServerError> {
    match env::var(variable) {
        Ok(value) => Ok(Some(value)),
        Err(VarError::NotPresent) => Ok(None),
        Err(VarError::NotUnicode(_)) => Err(ServerError::NotUnicode(variable)),
    }
}

fn router() -> Router {
    // Instance-level routes live below `/-/`, apart from the paths of groups and projects.
    Router::new()
        .route("/-/health", get(StatusCode::OK))
        .merge(ferrix_web::router())
        .layer(
            TraceLayer::new_for_http()
                .make_span_with(DefaultMakeSpan::new().level(Level::INFO))
                .on_response(DefaultOnResponse::new().level(Level::INFO)),
        )
}
