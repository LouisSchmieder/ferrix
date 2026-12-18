//! Storing events and delivering them to subscribers, against real PostgreSQL.

#![allow(clippy::expect_used)]

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::Duration;

use ferrix_db::events::{self, Event, Subscribers};
use ferrix_db::jobs::{Handlers, Job, Worker, WorkerSettings};
use ferrix_db::test_database::TestDatabase;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::PgPool;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};
use tokio::time::{sleep, timeout};

const TIMEOUT: Duration = Duration::from_secs(10);

#[derive(Debug, Serialize, Deserialize)]
struct Planted {
    tree: i64,
}

impl Event for Planted {
    const KIND: &'static str = "planted";
}

#[derive(Debug, Serialize, Deserialize)]
struct Felled {
    tree: i64,
}

impl Event for Felled {
    const KIND: &'static str = "felled";
}

async fn database() -> (TestDatabase, PgPool) {
    let database = TestDatabase::migrated().await.expect("a test database");
    let pool = PgPool::connect(database.url()).await.expect("a pool");
    (database, pool)
}

async fn store<E: Event>(pool: &PgPool, subscribers: &Subscribers, event: &E) {
    let mut transaction = pool.begin().await.expect("a transaction");
    events::store(&mut transaction, subscribers, event)
        .await
        .expect("an event");
    transaction.commit().await.expect("a commit");
}

async fn start(database: &TestDatabase, handlers: Handlers) {
    let database = ferrix_db::connect(database.url())
        .await
        .expect("a connection");
    let settings = WorkerSettings {
        poll_interval: Duration::from_millis(10),
        retry_delay: Duration::from_millis(1),
        max_retry_delay: Duration::from_millis(10),
        ..WorkerSettings::default()
    };
    tokio::spawn(Worker::new(database, handlers, settings).run());
}

/// The name of a subscriber and the tree in the event it received.
type Delivery = (&'static str, i64);

/// Subscribers that report what they receive.
struct Reporting {
    handlers: Handlers,
    subscribers: Subscribers,
    sender: UnboundedSender<Delivery>,
    deliveries: UnboundedReceiver<Delivery>,
}

impl Reporting {
    fn new() -> Self {
        let (sender, deliveries) = unbounded_channel();
        Self {
            handlers: Handlers::new(),
            subscribers: Subscribers::new(),
            sender,
            deliveries,
        }
    }

    fn subscribe<E: Event>(&mut self, name: &'static str, tree: fn(E) -> i64) {
        let sender = self.sender.clone();
        self.subscribers
            .register(&mut self.handlers, name, move |event: E| {
                let sent = sender.send((name, tree(event)));
                async move { Ok(sent?) }
            })
            .expect("a new name");
    }

    fn on_planted(&mut self, name: &'static str) {
        self.subscribe(name, |event: Planted| event.tree);
    }
}

/// Everything that was delivered once no job is left, in a fixed order.
async fn all_deliveries(
    pool: &PgPool,
    deliveries: &mut UnboundedReceiver<Delivery>,
) -> Vec<Delivery> {
    wait_for_stored_jobs(pool, 0).await;
    let mut received = Vec::new();
    while let Ok(delivery) = deliveries.try_recv() {
        received.push(delivery);
    }
    received.sort_unstable();
    received
}

async fn stored_jobs(pool: &PgPool) -> i64 {
    sqlx::query_scalar!(r#"SELECT count(*) AS "count!" FROM jobs"#)
        .fetch_one(pool)
        .await
        .expect("the jobs should be readable")
}

async fn wait_for_stored_jobs(pool: &PgPool, expected: i64) {
    timeout(TIMEOUT, async {
        while stored_jobs(pool).await != expected {
            sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .expect("the number of stored jobs should change");
}

async fn stored_events(pool: &PgPool) -> i64 {
    sqlx::query_scalar!(r#"SELECT count(*) AS "count!" FROM events"#)
        .fetch_one(pool)
        .await
        .expect("the events should be readable")
}

#[tokio::test]
async fn an_event_and_its_jobs_exist_exactly_when_the_transaction_is_committed() {
    let (database, pool) = database().await;
    let mut reporting = Reporting::new();
    reporting.on_planted("gardener");
    reporting.on_planted("surveyor");

    let mut rolled_back = pool.begin().await.expect("a transaction");
    events::store(
        &mut rolled_back,
        &reporting.subscribers,
        &Planted { tree: 1 },
    )
    .await
    .expect("an event");
    rolled_back.rollback().await.expect("a rollback");
    assert_eq!(stored_events(&pool).await, 0);
    assert_eq!(stored_jobs(&pool).await, 0);

    store(&pool, &reporting.subscribers, &Planted { tree: 2 }).await;
    assert_eq!(stored_events(&pool).await, 1);
    assert_eq!(stored_jobs(&pool).await, 2);

    start(&database, reporting.handlers).await;
    assert_eq!(
        all_deliveries(&pool, &mut reporting.deliveries).await,
        [("gardener", 2), ("surveyor", 2)]
    );
}

#[tokio::test]
async fn a_subscriber_receives_only_its_kind_of_event() {
    let (database, pool) = database().await;
    let mut reporting = Reporting::new();
    reporting.on_planted("gardener");
    reporting.subscribe("carpenter", |event: Felled| event.tree);

    store(&pool, &reporting.subscribers, &Planted { tree: 1 }).await;
    store(&pool, &reporting.subscribers, &Felled { tree: 2 }).await;
    start(&database, reporting.handlers).await;

    assert_eq!(
        all_deliveries(&pool, &mut reporting.deliveries).await,
        [("carpenter", 2), ("gardener", 1)]
    );
}

#[tokio::test]
async fn an_event_without_subscribers_is_stored() {
    let (_database, pool) = database().await;

    store(&pool, &Subscribers::new(), &Planted { tree: 1 }).await;

    let event = sqlx::query!(
        r#"SELECT kind, payload,
                  stored_at BETWEEN now() - interval '1 minute' AND now() AS "recent!"
           FROM events"#
    )
    .fetch_one(&pool)
    .await
    .expect("exactly one event");
    assert_eq!(event.kind, "planted");
    assert_eq!(event.payload, json!({ "tree": 1 }));
    assert!(event.recent);
    assert_eq!(stored_jobs(&pool).await, 0);
}

#[tokio::test]
async fn deleting_an_event_does_not_affect_its_jobs() {
    let (database, pool) = database().await;
    let mut reporting = Reporting::new();
    reporting.on_planted("gardener");
    reporting.on_planted("surveyor");
    store(&pool, &reporting.subscribers, &Planted { tree: 1 }).await;

    sqlx::query!("DELETE FROM events")
        .execute(&pool)
        .await
        .expect("the event should be deletable");
    start(&database, reporting.handlers).await;

    assert_eq!(
        all_deliveries(&pool, &mut reporting.deliveries).await,
        [("gardener", 1), ("surveyor", 1)]
    );
}

#[tokio::test]
async fn a_failing_subscriber_is_retried_without_affecting_another() {
    let (database, pool) = database().await;
    let mut reporting = Reporting::new();
    // Fails until the other subscriber has received the event, so holding that one up would be
    // noticed.
    let delivered = Arc::new(AtomicBool::new(false));
    let other_is_done = delivered.clone();
    let runs = Arc::new(AtomicUsize::new(0));
    let counter = runs.clone();
    reporting
        .subscribers
        .register(&mut reporting.handlers, "forgetful", move |_: Planted| {
            let earlier = counter.fetch_add(1, Ordering::SeqCst);
            let done = other_is_done.load(Ordering::SeqCst);
            async move {
                if earlier == 0 || !done {
                    return Err("not yet".into());
                }
                Ok(())
            }
        })
        .expect("a new name");
    let sender = reporting.sender.clone();
    reporting
        .subscribers
        .register(
            &mut reporting.handlers,
            "gardener",
            move |event: Planted| {
                delivered.store(true, Ordering::SeqCst);
                let sent = sender.send(("gardener", event.tree));
                async move { Ok(sent?) }
            },
        )
        .expect("a new name");

    store(&pool, &reporting.subscribers, &Planted { tree: 1 }).await;
    start(&database, reporting.handlers).await;

    assert_eq!(
        all_deliveries(&pool, &mut reporting.deliveries).await,
        [("gardener", 1)]
    );
    assert!(runs.load(Ordering::SeqCst) >= 2);
}

#[tokio::test]
async fn a_subscriber_finally_fails_after_10_attempts() {
    let (database, pool) = database().await;
    let mut handlers = Handlers::new();
    let mut subscribers = Subscribers::new();
    subscribers
        .register(&mut handlers, "hopeless", |_: Planted| async {
            Err("never".into())
        })
        .expect("a new name");

    store(&pool, &subscribers, &Planted { tree: 1 }).await;
    start(&database, handlers).await;

    let attempts = timeout(TIMEOUT, async {
        loop {
            let failed = sqlx::query_scalar!(
                "SELECT attempts FROM jobs
                 WHERE kind = 'subscriber:hopeless' AND failed_at IS NOT NULL"
            )
            .fetch_optional(&pool)
            .await
            .expect("the jobs should be readable");
            if let Some(attempts) = failed {
                return attempts;
            }
            sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .expect("the job should finally fail");
    assert_eq!(attempts, 10);
}

#[test]
fn two_subscribers_with_the_same_name_are_rejected() {
    let mut reporting = Reporting::new();
    reporting.on_planted("gardener");

    // Also if they subscribe to different kinds of event.
    let error = reporting
        .subscribers
        .register(&mut reporting.handlers, "gardener", |_: Felled| async {
            Ok(())
        })
        .expect_err("the second subscriber with this name");

    assert_eq!(
        error.to_string(),
        "there are two subscribers with the name \"gardener\""
    );
}

#[tokio::test]
async fn two_types_of_event_cannot_share_a_kind() {
    #[derive(Serialize, Deserialize)]
    struct AlsoPlanted;

    impl Event for AlsoPlanted {
        const KIND: &'static str = Planted::KIND;
    }

    let (_database, pool) = database().await;
    let mut reporting = Reporting::new();
    reporting.on_planted("gardener");

    let error = reporting
        .subscribers
        .register(
            &mut reporting.handlers,
            "carpenter",
            |_: AlsoPlanted| async { Ok(()) },
        )
        .expect_err("the kind belongs to another type");
    assert!(error.to_string().contains("planted"), "{error}");

    let mut transaction = pool.begin().await.expect("a transaction");
    let error = events::store(&mut transaction, &reporting.subscribers, &AlsoPlanted)
        .await
        .expect_err("the kind belongs to another type");
    assert!(error.to_string().contains("planted"), "{error}");
}

#[derive(Serialize, Deserialize)]
struct Impostor;

impl Job for Impostor {
    const KIND: &'static str = "subscriber:gardener";
}

#[test]
fn an_ordinary_kind_of_job_cannot_pass_as_a_subscriber() {
    let error = Handlers::new()
        .register(|_: Impostor| async { Ok(()) })
        .expect_err("the kind is reserved");

    assert!(error.to_string().contains("subscriber:gardener"), "{error}");
}
