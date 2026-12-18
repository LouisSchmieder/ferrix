//! Records that something happened, and the subscribers that react to them.
//!
//! An event is stored in the transaction of the change it describes and becomes one job per
//! subscriber. The sender does not know them: it receives the [`Subscribers`] that were registered
//! at start-up as a value. Like every job, a subscriber can run more than once and in any order.

use std::collections::HashMap;

use serde::Serialize;
use serde::de::DeserializeOwned;
use sqlx::PgTransaction;
use sqlx::types::Json;

use crate::jobs::{DEFAULT_MAX_ATTEMPTS, HandlerError, Handlers};

/// Starts the kind of every job that belongs to a subscriber. [`Handlers::register`] refuses
/// ordinary kinds of job that start with it.
pub(crate) const JOB_KIND_PREFIX: &str = "subscriber:";

/// A kind of event. The value is the payload and is stored as JSON.
///
/// The payload contains IDs rather than copies of data, and never secrets: error messages may quote
/// it. Its texts must not contain the character NUL, which PostgreSQL cannot store.
pub trait Event: Serialize + DeserializeOwned + Send + Sync + 'static {
    /// The stable and unique name of this kind.
    const KIND: &'static str;
}

/// Two subscribers were registered with the same name.
#[derive(Debug, thiserror::Error)]
#[error("there are two subscribers with the name {0:?}")]
pub struct DuplicateSubscriber(&'static str);

/// Who reacts to which kind of event, registered at start-up.
#[derive(Debug, Clone, Default)]
pub struct Subscribers {
    /// The kinds of job to create for each kind of event.
    job_kinds: HashMap<&'static str, Vec<String>>,
}

impl Subscribers {
    pub fn new() -> Self {
        Self::default()
    }

    /// Runs `handler` for every event of the kind `E` that is stored from now on.
    ///
    /// The worker that gets `handlers` runs the jobs of this subscriber. `name` is unique among all
    /// subscribers and stays the same, also after an update of Ferrix, because waiting jobs are
    /// found by it.
    pub fn register<E, H, F>(
        &mut self,
        handlers: &mut Handlers,
        name: &'static str,
        handler: H,
    ) -> Result<(), DuplicateSubscriber>
    where
        E: Event,
        H: Fn(E) -> F + Send + Sync + 'static,
        F: Future<Output = Result<(), HandlerError>> + Send + 'static,
    {
        let job_kind = format!("{JOB_KIND_PREFIX}{name}");
        if !handlers.insert(job_kind.clone(), handler) {
            return Err(DuplicateSubscriber(name));
        }
        self.job_kinds.entry(E::KIND).or_default().push(job_kind);
        Ok(())
    }
}

/// Stores an event and creates one job for each of its subscribers, all in `transaction`.
pub async fn store<E: Event>(
    transaction: &mut PgTransaction<'_>,
    subscribers: &Subscribers,
    event: &E,
) -> Result<(), sqlx::Error> {
    let job_kinds = subscribers
        .job_kinds
        .get(E::KIND)
        .map(Vec::as_slice)
        .unwrap_or_default();
    // A single statement, so that a caller who stops waiting cannot commit only a part of it.
    sqlx::query!(
        "WITH event AS (
             INSERT INTO events (kind, payload) VALUES ($1, $2)
             RETURNING payload
         )
         INSERT INTO jobs (kind, payload, max_attempts)
         SELECT job_kind, payload, $4
         FROM event, unnest($3::text[]) AS job_kind",
        E::KIND,
        Json(event) as _,
        job_kinds,
        i32::from(DEFAULT_MAX_ATTEMPTS),
    )
    .execute(&mut **transaction)
    .await?;
    Ok(())
}
