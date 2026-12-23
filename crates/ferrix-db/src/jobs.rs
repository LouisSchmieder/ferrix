//! Work that Ferrix does in the background.
//!
//! A job is created in the transaction of the change that needs it, and a [`Worker`] runs it later.
//! A job can run more than once and in any order, so handlers must tolerate both.

use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::pin::{Pin, pin};
use std::sync::Arc;
use std::time::Duration;

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use sqlx::types::{Json, Uuid};
use sqlx::{PgConnection, PgTransaction};
use time::OffsetDateTime;
use tokio::task::JoinSet;
use tracing::{error, warn};

use crate::Database;
use crate::events::JOB_KIND_PREFIX;

/// How often a job is tried if its kind does not set its own number.
pub(crate) const DEFAULT_MAX_ATTEMPTS: u16 = 10;

/// The error of a job whose worker died during the last attempt.
const ABANDONED: &str = "the reservation expired during the last attempt";

/// How many rows the clean-up deletes at once, so that each query stays short.
const CLEAN_UP_BATCH: u32 = 1000;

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
    /// How long a job stays reserved. If its worker dies, another one takes over after this time.
    pub reservation: Duration,
    /// How often the reservation of a running job is extended. Well below `reservation`, so that
    /// one failed extension does no harm.
    pub extension_interval: Duration,
    /// How long a job waits after its first failure. The delay doubles with each further one.
    pub retry_delay: Duration,
    /// The longest delay between two attempts.
    pub max_retry_delay: Duration,
    /// How often old failed jobs and old events are deleted.
    pub clean_up_interval: Duration,
    /// How long failed jobs and events are kept.
    pub retention: Duration,
}

impl Default for WorkerSettings {
    fn default() -> Self {
        Self {
            poll_interval: Duration::from_secs(1),
            concurrency: 4,
            reservation: Duration::from_secs(60),
            extension_interval: Duration::from_secs(20),
            retry_delay: Duration::from_secs(10),
            max_retry_delay: Duration::from_secs(60 * 60),
            clean_up_interval: Duration::from_secs(60 * 60),
            retention: Duration::from_secs(30 * 24 * 60 * 60),
        }
    }
}

/// Runs jobs in the background. Several workers can share a database.
pub struct Worker {
    database: Database,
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
    /// Attempts so far, including the one of this reservation.
    attempts: i32,
    max_attempts: i32,
}

impl Worker {
    pub fn new(database: Database, handlers: Handlers, settings: WorkerSettings) -> Self {
        let Handlers(handlers) = handlers;
        let kinds = handlers.keys().cloned().collect();
        Self {
            database,
            handlers,
            kinds,
            settings,
        }
    }

    /// Runs jobs and deletes old data until the future is dropped, which also aborts the jobs that
    /// are running.
    pub async fn run(self) {
        tokio::join!(self.run_jobs(), self.clean_up_regularly());
    }

    async fn clean_up_regularly(&self) {
        loop {
            if let Err(error) = self.delete_old_failed_jobs().await {
                error!(%error, "cannot delete old failed jobs");
            }
            if let Err(error) = self.delete_old_events().await {
                error!(%error, "cannot delete old events");
            }
            tokio::time::sleep(self.settings.clean_up_interval).await;
        }
    }

    /// Skips rows that another worker is deleting at the same time.
    async fn delete_old_failed_jobs(&self) -> Result<(), sqlx::Error> {
        loop {
            let deleted = self
                .database
                .query(async |connection| {
                    sqlx::query!(
                        "DELETE FROM jobs WHERE id = ANY(ARRAY(
                         SELECT id FROM jobs
                         WHERE failed_at < now() - make_interval(secs => $1)
                         LIMIT $2
                         FOR UPDATE SKIP LOCKED
                     ))",
                        self.settings.retention.as_secs_f64(),
                        i64::from(CLEAN_UP_BATCH),
                    )
                    .execute(connection)
                    .await
                })
                .await?;
            if deleted.rows_affected() < u64::from(CLEAN_UP_BATCH) {
                return Ok(());
            }
        }
    }

    /// Does not affect the jobs of these events, which have their own copy of the payload.
    async fn delete_old_events(&self) -> Result<(), sqlx::Error> {
        loop {
            let deleted = self
                .database
                .query(async |connection| {
                    sqlx::query!(
                        "DELETE FROM events WHERE id = ANY(ARRAY(
                         SELECT id FROM events
                         WHERE stored_at < now() - make_interval(secs => $1)
                         LIMIT $2
                         FOR UPDATE SKIP LOCKED
                     ))",
                        self.settings.retention.as_secs_f64(),
                        i64::from(CLEAN_UP_BATCH),
                    )
                    .execute(connection)
                    .await
                })
                .await?;
            if deleted.rows_affected() < u64::from(CLEAN_UP_BATCH) {
                return Ok(());
            }
        }
    }

    async fn run_jobs(&self) {
        if let Err(error) = self.warn_about_unknown_kinds().await {
            error!(%error, "cannot look for waiting jobs without a handler");
        }

        let mut running = JoinSet::new();
        // The jobs of this worker. While it runs one, only another worker may take it over: after an
        // outage, the reservation can have expired although the handler is fine.
        let mut own_jobs = HashMap::new();
        // The markers of tries to fail abandoned jobs that got no answer.
        let mut unanswered = Vec::new();
        loop {
            let free = usize::try_from(self.settings.concurrency)
                .unwrap_or(usize::MAX)
                .saturating_sub(running.len());
            let own_ids: Vec<i64> = own_jobs.values().copied().collect();
            if let Err(error) = self.fail_abandoned(&own_ids, &mut unanswered).await {
                error!(%error, "cannot look for abandoned jobs");
            }
            if free > 0 {
                match self.reserve(free, &own_ids).await {
                    Ok(jobs) => {
                        for job in jobs {
                            if let Some(handler) = self.handlers.get(job.kind.as_str()) {
                                let id = job.id;
                                let task = running.spawn(attempt(
                                    self.database.clone(),
                                    handler.clone(),
                                    job,
                                    self.settings.clone(),
                                ));
                                own_jobs.insert(task.id(), id);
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
                Some(finished) = running.join_next_with_id() => {
                    let task = match finished {
                        Ok((task, ())) => task,
                        Err(error) => {
                            error!(%error, "a job was aborted");
                            error.id()
                        }
                    };
                    own_jobs.remove(&task);
                }
            }
        }
    }

    async fn warn_about_unknown_kinds(&self) -> Result<(), sqlx::Error> {
        let unknown = self
            .database
            .query(async |connection| {
                sqlx::query!(
                    r#"SELECT kind, count(*) AS "count!" FROM jobs
               WHERE failed_at IS NULL AND kind <> ALL($1)
               GROUP BY kind"#,
                    &self.kinds,
                )
                .fetch_all(connection)
                .await
            })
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

    /// Marks jobs as failed whose last attempt ended with the death of its worker. A job that
    /// crashes the process every time therefore stops at some point.
    ///
    /// Each try stores a marker of its own in the jobs that it fails. Without an answer, the
    /// marker goes to `unanswered`, and later calls log the jobs that carry it. They are lost if
    /// the worker dies before that.
    async fn fail_abandoned(
        &self,
        own_ids: &[i64],
        unanswered: &mut Vec<Uuid>,
    ) -> Result<(), sqlx::Error> {
        if !unanswered.is_empty() {
            for job in self.find_unanswered(unanswered).await? {
                log_abandoned(&job);
            }
            unanswered.clear();
        }

        let mut marker = None;
        let abandoned = self
            .database
            .query(async |connection| {
                let chosen = sqlx::query_scalar!(r#"SELECT gen_random_uuid() AS "marker!""#)
                    .fetch_one(&mut *connection)
                    .await?;
                marker = Some(chosen);
                sqlx::query_as!(
                    AbandonedJob,
                    r#"WITH abandoned AS MATERIALIZED (
                       SELECT id FROM jobs
                       WHERE failed_at IS NULL
                         AND reserved_until <= now()
                         AND attempts >= max_attempts
                         AND id <> ALL($2)
                       FOR UPDATE SKIP LOCKED
                   )
                   UPDATE jobs
                   SET reservation_id = NULL,
                       reserved_until = NULL,
                       failed_reservations = array_append(failed_reservations, $3),
                       last_error = $1,
                       failed_at = now()
                   FROM abandoned
                   WHERE jobs.id = abandoned.id
                   RETURNING jobs.id, kind, attempts"#,
                    ABANDONED,
                    own_ids,
                    chosen,
                )
                .fetch_all(connection)
                .await
            })
            .await;
        let abandoned = match abandoned {
            Ok(abandoned) => abandoned,
            Err(error) => {
                // If PostgreSQL rejected the update, it stored nothing.
                if let Some(marker) = marker
                    && !matches!(error, sqlx::Error::Database(_))
                {
                    unanswered.push(marker);
                }
                return Err(error);
            }
        };
        for job in abandoned {
            log_abandoned(&job);
        }
        Ok(())
    }

    /// Returns the jobs that a try without an answer marked as failed.
    ///
    /// A try that is still running holds the locks of the jobs it fails. Locking the abandoned
    /// jobs waits for it, and PostgreSQL then checks the condition again against the stored row,
    /// which carries the marker if the try succeeded. A try that takes its locks only after the
    /// lookup, because its update was still on the way, is not logged.
    async fn find_unanswered(&self, markers: &[Uuid]) -> Result<Vec<AbandonedJob>, sqlx::Error> {
        let candidates = self
            .database
            .query(async |connection| {
                sqlx::query!(
                    r#"SELECT id, kind, attempts,
                          failed_reservations && $1 AS "marked!"
                   FROM jobs
                   WHERE failed_reservations && $1
                      OR (failed_at IS NULL
                          AND reserved_until <= now()
                          AND attempts >= max_attempts)
                   FOR SHARE"#,
                    markers,
                )
                .fetch_all(connection)
                .await
            })
            .await?;
        Ok(candidates
            .into_iter()
            .filter(|job| job.marked)
            .map(|job| AbandonedJob {
                id: job.id,
                kind: job.kind,
                attempts: job.attempts,
            })
            .collect())
    }

    /// Reserves up to `limit` due jobs, including those whose worker died. The single statement is its own short transaction, so none
    /// is open while a handler runs.
    async fn reserve(
        &self,
        limit: usize,
        own_ids: &[i64],
    ) -> Result<Vec<ReservedJob>, sqlx::Error> {
        self.database
            .query(async |connection| {
                sqlx::query_as!(
                    ReservedJob,
                    r#"WITH due AS MATERIALIZED (
                   SELECT id FROM jobs
                   WHERE failed_at IS NULL
                     AND (reservation_id IS NULL OR reserved_until <= now())
                     AND attempts < max_attempts
                     AND id <> ALL($4)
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
               RETURNING jobs.id, kind, payload, reservation_id AS "reservation_id!",
                         attempts, max_attempts"#,
                    &self.kinds,
                    i64::try_from(limit).unwrap_or(i64::MAX),
                    self.settings.reservation.as_secs_f64(),
                    own_ids,
                )
                .fetch_all(connection)
                .await
            })
            .await
    }
}

/// A job that [`Worker::fail_abandoned`] marked as failed.
struct AbandonedJob {
    id: i64,
    kind: String,
    attempts: i32,
}

fn log_abandoned(job: &AbandonedJob) {
    error!(
        id = job.id,
        kind = job.kind,
        attempts = job.attempts,
        error = ABANDONED,
        "a job finally failed"
    );
}

async fn attempt(database: Database, handler: Handler, job: ReservedJob, settings: WorkerSettings) {
    let ReservedJob {
        id,
        kind,
        payload,
        reservation_id,
        attempts,
        max_attempts,
    } = job;
    let mut handler = pin!(run_handler(handler, payload));
    let mut pause = settings.extension_interval;
    let result = loop {
        tokio::select! {
            result = &mut handler => break result,
            () = tokio::time::sleep(pause) => {}
        }
        let extended = database
            .query(async |connection| {
                extend(connection, id, reservation_id, settings.reservation).await
            })
            .await;
        match extended {
            Ok(true) => pause = settings.extension_interval,
            // The job belongs to another worker or has failed. Returning aborts the handler.
            Ok(false) => {
                warn!(
                    id,
                    kind, "a running job lost its reservation and was aborted"
                );
                return;
            }
            Err(error) => {
                warn!(id, kind, %error, "cannot extend the reservation of a job");
                pause = settings.poll_interval;
            }
        }
    };
    // PostgreSQL cannot store the character NUL.
    let result = result.map_err(|error| error.replace('\0', "\u{fffd}"));
    let stored = store_persistently(&database, &settings, id, &kind, reservation_id, &result).await;
    match result {
        Ok(()) if stored => {}
        Ok(()) => warn!(id, kind, "a job was completed after losing its reservation"),
        Err(error) if !stored => {
            warn!(id, kind, error, "a job failed after losing its reservation");
        }
        Err(error) if attempts >= max_attempts => {
            error!(id, kind, attempts, error, "a job finally failed");
        }
        Err(error) => warn!(id, kind, attempts, error, "a job failed and will run again"),
    }
}

/// What the database says when a worker stores the result of a job.
enum Answer {
    /// The result is stored, by this try or an earlier one.
    Stored,
    /// The job is still there, but the reservation ended without this result.
    ReservationLost,
    /// The job no longer exists.
    JobGone,
}

/// Stores the result of a job, however long the database is unavailable. Otherwise a job that
/// ended during an outage would run again, or count as failed after its last attempt.
///
/// Returns whether the result was stored. If the job is gone, an earlier try without an answer
/// counts as the one that stored it. That is a guess only if the reservation expired in the
/// meantime and another worker completed the job.
async fn store_persistently(
    database: &Database,
    settings: &WorkerSettings,
    id: i64,
    kind: &str,
    reservation_id: Uuid,
    result: &Result<(), String>,
) -> bool {
    let mut unanswered = false;
    loop {
        let mut sent = false;
        let answer = database
            .query(async |connection| {
                sent = true;
                match result {
                    Ok(()) => complete(connection, id, reservation_id).await,
                    Err(error) => fail(connection, id, reservation_id, error, settings).await,
                }
            })
            .await;
        match answer {
            Ok(Answer::Stored) => return true,
            Ok(Answer::ReservationLost) => return false,
            Ok(Answer::JobGone) => return unanswered,
            Err(error) => {
                let result = result.as_ref().err().map_or("completed", String::as_str);
                warn!(kind, result, %error, "cannot store the result of a job yet");
                // Without a connection, or if PostgreSQL rejected it, the try stored nothing.
                unanswered |= sent && !matches!(error, sqlx::Error::Database(_));
            }
        }
        tokio::time::sleep(settings.poll_interval).await;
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

/// Ends the reservation after a failed attempt and either postpones the job or marks it as failed.
async fn fail(
    connection: &mut PgConnection,
    id: i64,
    reservation_id: Uuid,
    error: &str,
    settings: &WorkerSettings,
) -> Result<Answer, sqlx::Error> {
    // The exponent is limited, because a large number of attempts would exceed the number range.
    let updated = sqlx::query!(
        "UPDATE jobs
         SET reservation_id = NULL,
             reserved_until = NULL,
             failed_reservations = array_append(failed_reservations, reservation_id),
             last_error = $3,
             run_at = now() + make_interval(
                 secs => least($4 * power(2::float8, least(attempts - 1, 60)), $5)
             ),
             failed_at = CASE WHEN attempts >= max_attempts THEN now() END
         WHERE id = $1 AND reservation_id = $2",
        id,
        reservation_id,
        error,
        settings.retry_delay.as_secs_f64(),
        settings.max_retry_delay.as_secs_f64(),
    )
    .execute(&mut *connection)
    .await?;
    if updated.rows_affected() > 0 {
        return Ok(Answer::Stored);
    }
    let stored_earlier = sqlx::query_scalar!(
        r#"SELECT $2 = ANY(failed_reservations) AS "stored!"
           FROM jobs WHERE id = $1"#,
        id,
        reservation_id,
    )
    .fetch_optional(connection)
    .await?;
    Ok(match stored_earlier {
        Some(true) => Answer::Stored,
        Some(false) => Answer::ReservationLost,
        None => Answer::JobGone,
    })
}

/// Returns whether the reservation was still valid.
async fn extend(
    connection: &mut PgConnection,
    id: i64,
    reservation_id: Uuid,
    reservation: Duration,
) -> Result<bool, sqlx::Error> {
    let updated = sqlx::query!(
        "UPDATE jobs SET reserved_until = now() + make_interval(secs => $3)
         WHERE id = $1 AND reservation_id = $2",
        id,
        reservation_id,
        reservation.as_secs_f64(),
    )
    .execute(connection)
    .await?;
    Ok(updated.rows_affected() > 0)
}

/// Deletes a job after a successful attempt.
async fn complete(
    connection: &mut PgConnection,
    id: i64,
    reservation_id: Uuid,
) -> Result<Answer, sqlx::Error> {
    let deleted = sqlx::query!(
        "DELETE FROM jobs WHERE id = $1 AND reservation_id = $2",
        id,
        reservation_id,
    )
    .execute(&mut *connection)
    .await?;
    if deleted.rows_affected() > 0 {
        return Ok(Answer::Stored);
    }
    let exists = sqlx::query_scalar!(
        r#"SELECT EXISTS (SELECT FROM jobs WHERE id = $1) AS "exists!""#,
        id,
    )
    .fetch_one(connection)
    .await?;
    Ok(if exists {
        Answer::ReservationLost
    } else {
        Answer::JobGone
    })
}
