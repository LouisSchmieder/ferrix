mod command_line;
mod public_url;

use std::env::{self, VarError};
use std::io::{self, Write};
use std::process::ExitCode;

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, Uri};
use axum::routing::get;
use clap::Parser;
use ferrix_accounts::{Accounts, CreateInvitationError};
use ferrix_db::events::{SubscribeError, Subscribers};
use ferrix_db::jobs::{Handlers, Worker, WorkerSettings};
use tokio::net::TcpListener;
use tokio::runtime::Runtime;
use tower_http::trace::{DefaultOnResponse, TraceLayer};
use tracing::{Level, Span, error, info, info_span};

use command_line::{AdminCommand, Command, CommandLine};
use public_url::{PublicUrl, PublicUrlError};

const DATABASE_URL_VARIABLE: &str = "FERRIX_DATABASE_URL";
const LISTEN_ADDRESS_VARIABLE: &str = "FERRIX_LISTEN_ADDRESS";
const DEFAULT_LISTEN_ADDRESS: &str = "127.0.0.1:3000";
const PUBLIC_URL_VARIABLE: &str = "FERRIX_PUBLIC_URL";
const DEFAULT_PUBLIC_URL: &str = "http://localhost:3000";

/// Why the server stopped or a command failed. The operator sees the message last.
#[derive(Debug, thiserror::Error)]
enum ServerError {
    #[error(
        "{DATABASE_URL_VARIABLE} is not set; it must contain the address of a PostgreSQL database, such as postgres://user:password@localhost:5432/ferrix"
    )]
    MissingDatabaseUrl,
    // Without the value, which may contain a password.
    #[error("{0} is not valid Unicode")]
    NotUnicode(&'static str),
    #[error("{PUBLIC_URL_VARIABLE} {0}")]
    PublicUrl(#[from] PublicUrlError),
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
    #[error(transparent)]
    CreateInvitation(#[from] CreateInvitationError),
    #[error("cannot write the result: {0}")]
    Output(io::Error),
}

fn main() -> ExitCode {
    match CommandLine::parse().command {
        None => start(),
        Some(command) => execute(command),
    }
}

/// Runs the server, which reports everything in its log.
fn start() -> ExitCode {
    if let Err(error) = tracing_subscriber::fmt().json().try_init() {
        let _ = writeln!(io::stderr(), "cannot set up logging: {error}");
        return ExitCode::FAILURE;
    }
    match block_on(run()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            error!("{error}");
            ExitCode::FAILURE
        }
    }
}

/// Runs a command, whose messages a person reads.
fn execute(command: Command) -> ExitCode {
    // Such as why the database does not answer. Without a log, the command still works.
    let _ = tracing_subscriber::fmt()
        .with_writer(io::stderr)
        .with_max_level(Level::WARN)
        .try_init();
    let result = block_on(async {
        match command {
            Command::Admin(AdminCommand::Invite(invite)) => {
                let public_url = public_url()?;
                let accounts = Accounts::new(ferrix_db::connect(&database_url()?).await?);
                command_line::invite(&invite, &accounts, &public_url).await
            }
        }
    });
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            let _ = writeln!(io::stderr(), "Error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn block_on(work: impl Future<Output = Result<(), ServerError>>) -> Result<(), ServerError> {
    let runtime = Runtime::new().map_err(ServerError::Runtime)?;
    let result = runtime.block_on(work);
    // Dropping the runtime would wait for a name lookup that is still running.
    runtime.shutdown_background();
    result
}

async fn run() -> Result<(), ServerError> {
    let database_url = database_url()?;
    // Checked here, because a wrong address would only show in the links of invitations.
    let public_url = public_url()?;
    let address =
        setting(LISTEN_ADDRESS_VARIABLE)?.unwrap_or_else(|| DEFAULT_LISTEN_ADDRESS.to_owned());

    let database = ferrix_db::connect(&database_url).await?;
    ferrix_db::migrate(&database).await?;

    let mut handlers = handlers();
    // For the parts of Ferrix that store events. None exists yet.
    let _subscribers = subscribers(&mut handlers)?;
    let worker = Worker::new(database.clone(), handlers, WorkerSettings::default());
    tokio::spawn(worker.run());

    let listener = match TcpListener::bind(&address).await {
        Ok(listener) => listener,
        Err(source) => return Err(ServerError::Listen { address, source }),
    };
    let address = listener.local_addr().map_err(ServerError::Serve)?;
    info!(%address, public_url = public_url.with_path(""), "listening");

    axum::serve(listener, router(Accounts::new(database)))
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

fn database_url() -> Result<String, ServerError> {
    setting(DATABASE_URL_VARIABLE)?.ok_or(ServerError::MissingDatabaseUrl)
}

fn public_url() -> Result<PublicUrl, ServerError> {
    let url = setting(PUBLIC_URL_VARIABLE)?;
    Ok(url.as_deref().unwrap_or(DEFAULT_PUBLIC_URL).parse()?)
}

fn setting(variable: &'static str) -> Result<Option<String>, ServerError> {
    match env::var(variable) {
        Ok(value) => Ok(Some(value)),
        Err(VarError::NotPresent) => Ok(None),
        Err(VarError::NotUnicode(_)) => Err(ServerError::NotUnicode(variable)),
    }
}

fn router(accounts: Accounts) -> Router {
    // Instance-level routes live below `/-/`, apart from the paths of groups and projects.
    Router::new()
        .route("/-/health", get(StatusCode::OK))
        .merge(ferrix_web::router(accounts))
        .layer(
            TraceLayer::new_for_http()
                .make_span_with(request_span)
                .on_response(DefaultOnResponse::new().level(Level::INFO)),
        )
}

/// What the log says about a request.
fn request_span(request: &Request<Body>) -> Span {
    info_span!(
        "request",
        method = %request.method(),
        uri = %loggable(request.uri()),
        version = ?request.version(),
    )
}

/// The address without the token of an invitation, which would let every reader of the log use it.
fn loggable(uri: &Uri) -> String {
    // Also covers addresses that only resemble an invitation, such as with a slash too many.
    let path = uri.path().trim_start_matches('/');
    let invitation = ferrix_web::INVITATION_PATH.trim_start_matches('/');
    if path.starts_with(invitation) {
        format!("{}/{{token}}", ferrix_web::INVITATION_PATH)
    } else {
        uri.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::loggable;

    #[test]
    fn the_log_contains_every_address_except_those_of_invitations() {
        for uri in [
            "/",
            "/-/health",
            "/acme/app?tab=files",
            "/acme/-/invitation/x",
        ] {
            assert_eq!(loggable(&uri.parse().expect("an address")), uri);
        }
        for uri in [
            "/-/invitation/secret",
            "/-/invitation/secret/",
            "/-/invitation/secret?a=b",
            "/-/invitation?secret",
            "/-/invitations/secret",
            "//-/invitation/secret",
            "http://localhost/-/invitation/secret",
        ] {
            let logged = loggable(&uri.parse().expect("an address"));
            assert_eq!(logged, "/-/invitation/{token}", "{uri}");
        }
    }
}
