//! The connection pool, protected against connections that die silently.

use std::io;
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
/// in the pool. Everything here therefore has a time limit.
#[derive(Debug, Clone)]
pub struct Database {
    pool: PgPool,
    settings: DatabaseSettings,
}

impl Database {
    /// Opens connections only when they are needed.
    pub(crate) fn new(options: PgConnectOptions, settings: DatabaseSettings) -> Self {
        let test_timeout = settings.test_timeout;
        let pool = PgPoolOptions::new()
            // sqlx panics without a place in the pool.
            .max_connections(settings.max_connections.max(1))
            .acquire_timeout(settings.timeout)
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
            .connect_lazy_with(options);
        Self { pool, settings }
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
        timeout(limit, async {
            let mut lease = self.lease().await?;
            let result = work(&mut lease.connection).await;
            lease.finished = true;
            result
        })
        .await
        .unwrap_or_else(|_| Err(no_answer(limit).into()))
    }

    /// Takes a connection whose use has no time limit.
    pub(crate) async fn lease(&self) -> Result<Lease, sqlx::Error> {
        Ok(Lease {
            connection: self.pool.acquire().await?,
            finished: false,
            test_timeout: self.settings.test_timeout,
        })
    }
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
