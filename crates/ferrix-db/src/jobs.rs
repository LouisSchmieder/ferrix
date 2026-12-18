//! Work that Ferrix does in the background.
//!
//! A job is created in the transaction of the change that needs it, and a [`Worker`] runs it later.
//! A job can run more than once and in any order, so handlers must tolerate both.

use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::io;
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use sqlx::types::{Json, Uuid};
use sqlx::{PgConnection, PgPool, PgTransaction};
use time::OffsetDateTime;
use tokio::task::JoinSet;
use tokio::time::{Instant, timeout_at};
use tracing::{error, warn};

use crate::events::JOB_KIND_PREFIX;

/// How often a job is tried if its kind does not set its own number.
pub(crate) const DEFAULT_MAX_ATTEMPTS: u16 = 10;

/// A kind of job. The value is the payload and is stored as JSON.
///
/// The payload contains IDs rather than copies of data, and never secrets: error messages may quote
/// it. Its texts must not contain the character NUL, which PostgreSQL cannot store.
pub trait Job: Serialize + DeserializeOwned + Send + Sync + 'static {
    /// The stable name of this kind. Waiting jobs are found by it, also after an update of Ferrix.
    /// It must not start with `subscriber:`, which marks the jobs of subscribers to events.
    const KIND: &'static str;
    /// How often the job is tried before it finally fails. At least 1.
    const MAX_ATTEMPTS: u16 = DEFAULT_MAX_ATTEMPTS;
}

/// Creates a job that runs as soon as possible after `transaction` is committed.
pub async fn create<J: Job>(
    transaction: &mut PgTransaction<'_>,
    job: &J,
) -> Result<(), sqlx::Error> {
    insert(transaction, job, None).await
}

/// Creates a job that runs no earlier than `time`.
pub async fn create_at<J: Job>(
    transaction: &mut PgTransaction<'_>,
    job: &J,
    time: OffsetDateTime,
) -> Result<(), sqlx::Error> {
    insert(transaction, job, Some(time)).await
}

async fn insert<J: Job>(
    transaction: &mut PgTransaction<'_>,
    job: &J,
    time: Option<OffsetDateTime>,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "INSERT INTO jobs (kind, payload, max_attempts, run_at)
         VALUES ($1, $2, $3, coalesce($4, now()))",
        J::KIND,
        Json(job) as _,
        i32::from(J::MAX_ATTEMPTS),
        time,
    )
    .execute(&mut **transaction)
    .await?;
    Ok(())
}

/// Why a handler could not do its work.
pub type HandlerError = Box<dyn std::error::Error + Send + Sync>;

type Attempt = Pin<Box<dyn Future<Output = Result<(), HandlerError>> + Send>>;
type Handler = Arc<dyn Fn(Value) -> Attempt + Send + Sync>;

/// Why a handler cannot be registered.
#[derive(Debug, thiserror::Error)]
pub enum RegisterError {
    #[error("there is already a handler for jobs of the kind {0:?}")]
    Duplicate(&'static str),
    #[error(
        "the kind of job {0:?} starts with {JOB_KIND_PREFIX:?}, which is reserved for subscribers"
    )]
    Reserved(&'static str),
}

/// The handlers of all kinds of job, registered at start-up.
#[derive(Default)]
pub struct Handlers(HashMap<String, Handler>);

impl Handlers {
    pub fn new() -> Self {
        Self::default()
    }

    /// Runs `handler` for every job of the kind `J`.
    pub fn register<J, H, F>(&mut self, handler: H) -> Result<(), RegisterError>
    where
        J: Job,
        H: Fn(J) -> F + Send + Sync + 'static,
        F: Future<Output = Result<(), HandlerError>> + Send + 'static,
    {
        if J::KIND.starts_with(JOB_KIND_PREFIX) {
            return Err(RegisterError::Reserved(J::KIND));
        }
        if !self.insert(J::KIND.to_owned(), handler) {
            return Err(RegisterError::Duplicate(J::KIND));
        }
        Ok(())
    }

    /// Runs `handler` for every job of `kind`, unless that kind already has one. Returns whether
    /// the handler was added.
    #[must_use]
    pub(crate) fn insert<P, H, F>(&mut self, kind: String, handler: H) -> bool
    where
        P: DeserializeOwned,
        H: Fn(P) -> F + Send + Sync + 'static,
        F: Future<Output = Result<(), HandlerError>> + Send + 'static,
    {
        match self.0.entry(kind) {
            Entry::Occupied(_) => false,
            Entry::Vacant(entry) => {
                entry.insert(Arc::new(move |payload| {
                    match serde_json::from_value(payload) {
                        Ok(payload) => Box::pin(handler(payload)),
                        Err(error) => Box::pin(std::future::ready(Err(error.into()))),
                    }
                }));
                true
            }
        }
    }
}

#[derive(Debug, Clone)]
pub struct WorkerSettings {
    /// How often the worker looks for due jobs.
    pub poll_interval: Duration,
    /// How many jobs run at once.
    pub concurrency: u32,
    /// How long a job stays reserved.
    pub reservation: Duration,
    /// How long a job waits after its first failure. The delay doubles with each further one.
    pub retry_delay: Duration,
    /// The longest delay between two attempts.
    pub max_retry_delay: Duration,
    /// How long the worker waits for an answer of the database before it tries again.
    pub database_timeout: Duration,
}

impl Default for WorkerSettings {
    fn default() -> Self {
        Self {
            poll_interval: Duration::from_secs(1),
            concurrency: 4,
            reservation: Duration::from_secs(60),
            retry_delay: Duration::from_secs(10),
            max_retry_delay: Duration::from_secs(60 * 60),
            database_timeout: Duration::from_secs(5),
        }
    }
}

/// Runs jobs in the background. Several workers can share a database.
pub struct Worker {
    pool: PgPool,
    handlers: HashMap<String, Handler>,
    /// The kinds that have a handler, in the form that the queries need.
    kinds: Vec<String>,
    settings: WorkerSettings,
}

struct ReservedJob {
    id: i64,
    kind: String,
    payload: Value,
    reservation_id: Uuid,
}

impl Worker {
    pub fn new(pool: PgPool, handlers: Handlers, settings: WorkerSettings) -> Self {
        let Handlers(handlers) = handlers;
        let kinds = handlers.keys().cloned().collect();
        Self {
            pool,
            handlers,
            kinds,
            settings,
        }
    }

    /// Runs jobs until the future is dropped, which also aborts the jobs that are running.
    pub async fn run(self) {
        if let Err(error) = self.warn_about_unknown_kinds().await {
            error!(%error, "cannot look for waiting jobs without a handler");
        }

        let mut running = JoinSet::new();
        loop {
            let free = usize::try_from(self.settings.concurrency)
                .unwrap_or(usize::MAX)
                .saturating_sub(running.len());
            if free > 0 {
                match self.reserve(free).await {
                    Ok(jobs) => {
                        for job in jobs {
                            if let Some(handler) = self.handlers.get(job.kind.as_str()) {
                                running.spawn(attempt(
                                    self.pool.clone(),
                                    handler.clone(),
                                    job,
                                    self.settings.clone(),
                                ));
                            }
                        }
                    }
                    // The next round tries again, so the worker survives an outage.
                    Err(error) => error!(%error, "cannot look for due jobs"),
                }
            }

            // A finished job makes room, so the worker looks for the next one at once.
            tokio::select! {
                () = tokio::time::sleep(self.settings.poll_interval) => {}
                Some(finished) = running.join_next() => {
                    if let Err(error) = finished {
                        error!(%error, "a job was aborted");
                    }
                }
            }
        }
    }

    async fn warn_about_unknown_kinds(&self) -> Result<(), sqlx::Error> {
        let unknown = limited(
            &self.pool,
            self.settings.database_timeout,
            async |connection| {
                sqlx::query!(
                    r#"SELECT kind, count(*) AS "count!" FROM jobs
               WHERE failed_at IS NULL AND kind <> ALL($1)
               GROUP BY kind"#,
                    &self.kinds,
                )
                .fetch_all(connection)
                .await
            },
        )
        .await?;
        for jobs in unknown {
            warn!(
                kind = jobs.kind,
                count = jobs.count,
                "jobs are waiting, but there is no handler for their kind"
            );
        }
        Ok(())
    }

    /// Reserves up to `limit` due jobs. The single statement is its own short transaction, so none
    /// is open while a handler runs.
    async fn reserve(&self, limit: usize) -> Result<Vec<ReservedJob>, sqlx::Error> {
        limited(
            &self.pool,
            self.settings.database_timeout,
            async |connection| {
                sqlx::query_as!(
                    ReservedJob,
                    r#"WITH due AS MATERIALIZED (
                   SELECT id FROM jobs
                   WHERE failed_at IS NULL
                     AND reservation_id IS NULL
                     AND run_at <= now()
                     AND kind = ANY($1)
                   ORDER BY run_at, id
                   LIMIT $2
                   FOR UPDATE SKIP LOCKED
               )
               UPDATE jobs
               SET attempts = attempts + 1,
                   reservation_id = gen_random_uuid(),
                   reserved_until = now() + make_interval(secs => $3)
               FROM due
               WHERE jobs.id = due.id
               RETURNING jobs.id, kind, payload, reservation_id AS "reservation_id!""#,
                    &self.kinds,
                    i64::try_from(limit).unwrap_or(i64::MAX),
                    self.settings.reservation.as_secs_f64(),
                )
                .fetch_all(connection)
                .await
            },
        )
        .await
    }
}

async fn attempt(pool: PgPool, handler: Handler, job: ReservedJob, settings: WorkerSettings) {
    let ReservedJob {
        id,
        kind,
        payload,
        reservation_id,
    } = job;
    let Err(error) = run_handler(handler, payload).await else {
        let completed = limited(&pool, settings.database_timeout, async |connection| {
            complete(connection, id, reservation_id).await
        })
        .await;
        if let Err(error) = completed {
            error!(id, kind, %error, "cannot delete a completed job");
        }
        return;
    };

    // PostgreSQL cannot store the character NUL.
    let error = error.replace('\0', "\u{fffd}");
    let failed = limited(&pool, settings.database_timeout, async |connection| {
        fail(connection, id, reservation_id, &error, &settings).await
    })
    .await;
    match failed {
        Ok(Some(Failure {
            attempts,
            finally: false,
        })) => {
            warn!(id, kind, attempts, error, "a job failed and will run again");
        }
        Ok(Some(Failure {
            attempts,
            finally: true,
        })) => {
            error!(id, kind, attempts, error, "a job finally failed");
        }
        Ok(None) => warn!(id, kind, error, "a job failed after losing its reservation"),
        Err(database_error) => {
            error!(id, kind, error, %database_error, "cannot record the failure of a job");
        }
    }
}

/// Runs the handler in a task of its own, so that a panic ends only this attempt. That includes
/// the code that turns its error into text. Dropping the future aborts the handler.
async fn run_handler(handler: Handler, payload: Value) -> Result<(), String> {
    let mut task = JoinSet::new();
    task.spawn(async move { handler(payload).await.map_err(|error| error.to_string()) });
    match task.join_next().await {
        Some(Ok(result)) => result,
        Some(Err(error)) => Err(error.to_string()),
        None => Err("the handler did not run".to_owned()),
    }
}

struct Failure {
    attempts: i32,
    finally: bool,
}

/// Ends the reservation after a failed attempt and either postpones the job or marks it as failed.
/// Returns nothing if the reservation is no longer valid.
async fn fail(
    connection: &mut PgConnection,
    id: i64,
    reservation_id: Uuid,
    error: &str,
    settings: &WorkerSettings,
) -> Result<Option<Failure>, sqlx::Error> {
    // The exponent is limited, because a large number of attempts would exceed the number range.
    sqlx::query_as!(
        Failure,
        r#"UPDATE jobs
           SET reservation_id = NULL,
               reserved_until = NULL,
               last_error = $3,
               run_at = now() + make_interval(
                   secs => least($4 * power(2::float8, least(attempts - 1, 60)), $5)
               ),
               failed_at = CASE WHEN attempts >= max_attempts THEN now() END
           WHERE id = $1 AND reservation_id = $2
           RETURNING attempts, failed_at IS NOT NULL AS "finally!""#,
        id,
        reservation_id,
        error,
        settings.retry_delay.as_secs_f64(),
        settings.max_retry_delay.as_secs_f64(),
    )
    .fetch_optional(connection)
    .await
}

async fn complete(
    connection: &mut PgConnection,
    id: i64,
    reservation_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "DELETE FROM jobs WHERE id = $1 AND reservation_id = $2",
        id,
        reservation_id,
    )
    .execute(connection)
    .await?;
    Ok(())
}

/// Runs `query` and gives up after `limit`. Without it, a connection that has silently died would
/// block the worker for as long as the operating system waits for an answer.
async fn limited<T>(
    pool: &PgPool,
    limit: Duration,
    query: impl AsyncFnOnce(&mut PgConnection) -> Result<T, sqlx::Error>,
) -> Result<T, sqlx::Error> {
    let no_answer = |_| {
        sqlx::Error::Io(io::Error::new(
            io::ErrorKind::TimedOut,
            format!("no answer within {limit:?}"),
        ))
    };
    let deadline = Instant::now() + limit;
    let mut connection = timeout_at(deadline, pool.acquire())
        .await
        .map_err(no_answer)??;
    match timeout_at(deadline, query(&mut connection)).await {
        Ok(result) => {
            // Dropping the connection would return it as well, but the pool tests it first and
            // has no limit for that. If the limit expires here, the connection is closed.
            let _ = timeout_at(deadline, connection.return_to_pool()).await;
            result
        }
        Err(elapsed) => {
            // Closes the connection and frees its place in the pool.
            drop(connection.detach());
            Err(no_answer(elapsed))
        }
    }
}
