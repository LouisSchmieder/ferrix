//! Helpers for tests that interrupt connections to PostgreSQL.

#![allow(clippy::expect_used, clippy::panic)]

use std::io::{self, Write};
use std::net::SocketAddr;
use std::str::FromStr;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use ferrix_db::test_database::TestDatabase;
use ferrix_db::{Database, DatabaseSettings};
use sqlx::postgres::PgConnectOptions;
use tokio::io::copy_bidirectional;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::watch;
use tokio::task::{JoinHandle, JoinSet};
use tokio::time::{sleep, timeout};
use tracing::subscriber::DefaultGuard;

const TIMEOUT: Duration = Duration::from_secs(10);

/// Collects the logs of the current thread, on which a test and its tasks run.
#[derive(Clone, Default)]
pub struct Logs(Arc<Mutex<Vec<u8>>>);

impl Logs {
    pub fn capture() -> (Self, DefaultGuard) {
        let logs = Self::default();
        let writer = logs.clone();
        let subscriber = tracing_subscriber::fmt()
            .json()
            .with_writer(move || writer.clone())
            .finish();
        (logs, tracing::subscriber::set_default(subscriber))
    }

    pub async fn wait_for(&self, text: &str) {
        timeout(TIMEOUT, async {
            while !self.text().contains(text) {
                sleep(Duration::from_millis(5)).await;
            }
        })
        .await
        .unwrap_or_else(|_| panic!("no log entry with {text:?}: {}", self.text()));
    }

    pub fn text(&self) -> String {
        String::from_utf8_lossy(&self.0.lock().expect("the logs")).into_owned()
    }
}

impl Write for Logs {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().expect("the logs").write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Stands between Ferrix and PostgreSQL, so that a test can interrupt only some connections.
pub struct Proxy {
    address: SocketAddr,
    target: String,
    /// The address of the database, through this proxy.
    url: String,
    silent: watch::Sender<bool>,
    connections: JoinHandle<()>,
}

impl Proxy {
    /// Passes connections on to the PostgreSQL that contains `database`.
    pub async fn start(database: &TestDatabase) -> Self {
        let options = PgConnectOptions::from_str(database.url()).expect("an address");
        let target = format!("{}:{}", options.get_host(), options.get_port());
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("a free port");
        let address = listener.local_addr().expect("the address");
        // The last parameters in an address win.
        let url = format!("{}&host=127.0.0.1&port={}", database.url(), address.port());
        let silent = watch::Sender::new(false);
        let connections = tokio::spawn(forward(listener, target.clone(), silent.subscribe()));
        Self {
            address,
            target,
            url,
            silent,
            connections,
        }
    }

    pub async fn connect(&self, settings: DatabaseSettings) -> Database {
        ferrix_db::connect_with(&self.url, settings)
            .await
            .expect("a connection through the proxy")
    }

    /// Silences all connections for good, and new ones until [`Self::end_silence`].
    pub fn silence(&self) {
        self.silent.send_replace(true);
    }

    /// Lets new connections work again.
    pub fn end_silence(&self) {
        self.silent.send_replace(false);
    }

    /// Ends all connections and refuses new ones.
    pub async fn refuse(&mut self) {
        self.connections.abort();
        let _ = (&mut self.connections).await;
    }

    pub async fn accept_again(&mut self) {
        let listener = TcpListener::bind(self.address)
            .await
            .expect("the same port");
        let silent = self.silent.subscribe();
        self.connections = tokio::spawn(forward(listener, self.target.clone(), silent));
    }
}

/// While `silent` is set, connections stay open but pass nothing on, and never recover.
async fn forward(listener: TcpListener, target: String, silent: watch::Receiver<bool>) {
    let mut connections = JoinSet::new();
    while let Ok((mut client, _)) = listener.accept().await {
        let target = target.clone();
        let mut silent = silent.clone();
        connections.spawn(async move {
            let mut server = TcpStream::connect(target).await.expect("PostgreSQL");
            let interrupted = async {
                let _ = silent.wait_for(|&silent| silent).await;
            };
            tokio::select! {
                _ = copy_bidirectional(&mut client, &mut server) => {}
                () = interrupted => std::future::pending().await,
            }
        });
    }
}
