//! The connection pool, protected against connections that die silently.

use std::fmt;
use std::io;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use sqlx::pool::PoolConnection;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use sqlx::{Connection, PgConnection, PgPool, PgTransaction, Postgres};
use tokio::runtime::Handle;
use tokio::time::timeout;
use tracing::warn;

#[derive(Debug, Clone)]
pub struct DatabaseSettings {
    /// How many connections are open at most. At least 1.
    pub max_connections: u32,
    /// How long a query or a whole transaction may take, including the wait for a connection.
    pub timeout: Duration,
    /// How long a connection may take to show that it still works, before and after its use. Well
    /// below `timeout`, so that a query which meets a dead connection has time for a new one.
    pub test_timeout: Duration,
}

impl Default for DatabaseSettings {
    fn default() -> Self {
        Self {
            max_connections: 10,
            timeout: Duration::from_secs(5),
            test_timeout: Duration::from_secs(1),
        }
    }
}

/// The only way to the connections of the pool. Clones share them.
///
/// A connection can go silent at any moment, for example because a firewall forgets it. sqlx would
/// wait for an answer until the operating system gives up, and the connection would keep its place
/// in the pool. Everything except a migration therefore has a time limit.
///
/// While the pool keeps trying to open a connection, sqlx hides the reason why it fails. When no
/// connection comes in time, a single connection outside the pool finds the cause and logs it.
#[derive(Clone)]
pub struct Database {
    pool: PgPool,
    options: PgConnectOptions,
    settings: DatabaseSettings,
    /// Whether a connection outside the pool is looking for the cause of a failure.
    probing: Arc<AtomicBool>,
}

impl Database {
    /// Opens connections only when they are needed.
    pub(crate) fn new(options: PgConnectOptions, settings: DatabaseSettings) -> Self {
        let test_timeout = settings.test_timeout;
        let pool = PgPoolOptions::new()
            // sqlx panics without a place in the pool.
            .max_connections(settings.max_connections.max(1))
            // Replaces the test of sqlx, which has no time limit. After a failure, the pool opens
            // a new connection at once.
            .test_before_acquire(false)
            .before_acquire(move |connection, _| {
                Box::pin(async move {
                    timeout(test_timeout, connection.ping())
                        .await
                        .unwrap_or_else(|_| Err(no_answer(test_timeout)))?;
                    Ok(true)
                })
            })
            .connect_lazy_with(options.clone());
        Self {
            pool,
            options,
            settings,
            probing: Arc::default(),
        }
    }

    /// Runs one or more queries on a connection.
    ///
    /// After an error because of the time limit, it is unknown whether they took effect.
    pub async fn query<T>(
        &self,
        query: impl AsyncFnOnce(&mut PgConnection) -> Result<T, sqlx::Error>,
    ) -> Result<T, sqlx::Error> {
        self.limited(query).await
    }

    /// Runs `work` in a transaction, which is committed if it succeeds and rolled back if not.
    ///
    /// The time limit covers everything that `work` does, so it contains nothing slow besides the
    /// queries. After an error because of the limit, it is unknown whether the transaction was
    /// committed.
    pub async fn transaction<T, E: From<sqlx::Error>>(
        &self,
        work: impl AsyncFnOnce(&mut PgTransaction<'_>) -> Result<T, E>,
    ) -> Result<T, E> {
        self.limited(async |connection: &mut PgConnection| {
            let mut transaction = connection.begin().await?;
            // After an error, dropping the transaction rolls it back.
            let result = work(&mut transaction).await?;
            transaction.commit().await?;
            Ok(result)
        })
        .await
    }

    /// Waits until all connections are returned and closes them.
    pub async fn close(&self) {
        self.pool.close().await;
    }

    async fn limited<T, E: From<sqlx::Error>>(
        &self,
        work: impl AsyncFnOnce(&mut PgConnection) -> Result<T, E>,
    ) -> Result<T, E> {
        let limit = self.settings.timeout;
        let mut connected = false;
        let result = timeout(limit, async {
            let mut lease = self.lease().await?;
            connected = true;
            let result = work(&mut lease.connection).await;
            lease.finished = true;
            result
        })
        .await;
        result.unwrap_or_else(|_| {
            if !connected {
                self.find_cause();
            }
            Err(no_answer(limit).into())
        })
    }

    /// Takes a connection whose use has no time limit.
    pub(crate) async fn lease(&self) -> Result<Lease, sqlx::Error> {
        let connection = self.pool.acquire().await.inspect_err(|error| {
            // Other errors of a new connection, such as a wrong password, carry their cause.
            if matches!(error, sqlx::Error::PoolTimedOut) {
                self.find_cause();
            }
        })?;
        Ok(Lease {
            connection,
            finished: false,
            test_timeout: self.settings.test_timeout,
        })
    }

    /// Logs why no connection came from the pool in time, unless this is already being done.
    ///
    /// The connection outside the pool is the only one that exceeds `max_connections`.
    fn find_cause(&self) {
        let Ok(runtime) = Handle::try_current() else {
            return;
        };
        let Some(probe) = Probe::start(&self.probing) else {
            return;
        };
        let options = self.options.clone();
        let limit = self.settings.timeout;
        let max_connections = self.settings.max_connections.max(1);
        runtime.spawn(async move {
            match connection_outside_pool(&options, limit).await {
                Err(cause) => warn!(%cause, "cannot connect to the database"),
                Ok(()) => warn!(
                    max_connections,
                    "the database accepts connections, but no connection of the pool became free \
                     in time"
                ),
            }
            drop(probe);
        });
    }
}

/// Without the connection options, which contain the password.
impl fmt::Debug for Database {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Database")
            .field("pool", &self.pool)
            .field("settings", &self.settings)
            .finish_non_exhaustive()
    }
}

/// Marks that a connection outside the pool is looking for a cause, until it is dropped.
struct Probe(Arc<AtomicBool>);

impl Probe {
    fn start(probing: &Arc<AtomicBool>) -> Option<Self> {
        probing
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .ok()
            .map(|_| Self(Arc::clone(probing)))
    }
}

impl Drop for Probe {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

/// Opens and closes a connection, and describes why that fails, without the password.
async fn connection_outside_pool(
    options: &PgConnectOptions,
    limit: Duration,
) -> Result<(), String> {
    let connection = timeout(limit, PgConnection::connect_with(options))
        .await
        .map_err(|_| no_answer(limit).to_string())?
        .map_err(|error| error.to_string())?;
    // The database answered, so a failure to close says nothing about the outage.
    let _ = timeout(limit, connection.close()).await;
    Ok(())
}

/// A connection taken from the pool. Dropping it frees its place, also if it went silent.
pub(crate) struct Lease {
    pub(crate) connection: PoolConnection<Postgres>,
    /// Whether nothing waits for an answer any more. If the time limit expired or the caller gave
    /// up before that, the connection is closed instead of returned.
    pub(crate) finished: bool,
    test_timeout: Duration,
}

impl Drop for Lease {
    fn drop(&mut self) {
        // Dropping this future before its end closes the connection and frees its place.
        let returned = self.connection.return_to_pool();
        if !self.finished {
            return;
        }
        // Without a runtime, the connection cannot be tested and is closed.
        if let Ok(runtime) = Handle::try_current() {
            let limit = self.test_timeout;
            runtime.spawn(async move {
                if timeout(limit, returned).await.is_err() {
                    warn!(
                        ?limit,
                        "closed a database connection that did not answer when it was returned"
                    );
                }
            });
        }
    }
}

fn no_answer(limit: Duration) -> sqlx::Error {
    sqlx::Error::Io(io::Error::new(
        io::ErrorKind::TimedOut,
        format!("no answer within {limit:?}"),
    ))
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;
    use std::time::Duration;

    use sqlx::postgres::PgConnectOptions;
    use tokio::net::TcpListener;

    use super::{Database, DatabaseSettings, connection_outside_pool};

    const PASSWORD: &str = "a-password-81";

    async fn options_for(listener: &TcpListener) -> PgConnectOptions {
        let address = listener.local_addr().expect("the address");
        PgConnectOptions::from_str(&format!("postgres://ferrix:{PASSWORD}@{address}/ferrix"))
            .expect("an address")
    }

    #[tokio::test]
    async fn the_cause_of_a_refused_connection_does_not_contain_the_password() {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("a free port");
        let options = options_for(&listener).await;
        drop(listener);

        let cause = connection_outside_pool(&options, Duration::from_secs(10))
            .await
            .expect_err("nobody listens");

        assert!(cause.contains("Connection refused"), "{cause}");
        assert!(!cause.contains(PASSWORD), "{cause}");
    }

    #[tokio::test(start_paused = true)]
    async fn the_cause_of_a_silent_connection_does_not_contain_the_password() {
        // Accepts connections but never answers.
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("a free port");
        let options = options_for(&listener).await;

        let cause = connection_outside_pool(&options, Duration::from_secs(3))
            .await
            .expect_err("nobody answers");

        assert_eq!(
            cause,
            "error communicating with database: no answer within 3s"
        );
    }

    #[tokio::test]
    async fn the_debug_form_does_not_contain_the_password() {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("a free port");
        let database = Database::new(options_for(&listener).await, DatabaseSettings::default());

        let text = format!("{database:?}");

        assert!(!text.contains(PASSWORD), "{text}");
    }
}
