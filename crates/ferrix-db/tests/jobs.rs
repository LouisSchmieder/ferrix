//! Creating and running jobs, against real PostgreSQL.

#![allow(clippy::expect_used, clippy::panic)]

use std::future::Ready;
use std::io::{self, Write};
use std::net::SocketAddr;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use ferrix_db::jobs::{self, HandlerError, Handlers, Job, Worker, WorkerSettings};
use ferrix_db::test_database::TestDatabase;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
use time::OffsetDateTime;
use tokio::io::copy_bidirectional;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};
use tokio::sync::{Barrier, Notify, watch};
use tokio::task::{JoinHandle, JoinSet};
use tokio::time::{Instant, sleep, timeout};
use tracing::subscriber::DefaultGuard;

const TIMEOUT: Duration = Duration::from_secs(10);

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Greet {
    name: String,
}

impl Job for Greet {
    const KIND: &'static str = "greet";
}

fn greet(name: &str) -> Greet {
    Greet {
        name: name.to_owned(),
    }
}

async fn database() -> (TestDatabase, PgPool) {
    let database = TestDatabase::migrated().await.expect("a test database");
    let pool = ferrix_db::connect(database.url()).await.expect("a pool");
    (database, pool)
}

async fn create(pool: &PgPool, job: &Greet) {
    let mut transaction = pool.begin().await.expect("a transaction");
    jobs::create(&mut transaction, job).await.expect("a job");
    transaction.commit().await.expect("a commit");
}

fn settings() -> WorkerSettings {
    WorkerSettings {
        poll_interval: Duration::from_millis(10),
        ..WorkerSettings::default()
    }
}

/// Gives up on the database quickly.
fn impatient() -> WorkerSettings {
    WorkerSettings {
        database_timeout: Duration::from_millis(300),
        ..settings()
    }
}

fn start(pool: &PgPool, handlers: Handlers, settings: WorkerSettings) -> JoinHandle<()> {
    tokio::spawn(Worker::new(pool.clone(), handlers, settings).run())
}

/// A handler that reports the name in each job it runs.
fn reporting() -> (Handlers, UnboundedReceiver<String>) {
    let (sender, names) = unbounded_channel();
    let mut handlers = Handlers::new();
    handlers
        .register(move |job: Greet| {
            let sender = sender.clone();
            async move { Ok(sender.send(job.name)?) }
        })
        .expect("the first handler of this kind");
    (handlers, names)
}

async fn next(names: &mut UnboundedReceiver<String>) -> String {
    timeout(TIMEOUT, names.recv())
        .await
        .expect("a job should run")
        .expect("the handler should exist")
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

/// Collects the logs of the current thread, on which a test and its worker run.
#[derive(Clone, Default)]
struct Logs(Arc<Mutex<Vec<u8>>>);

impl Logs {
    fn capture() -> (Self, DefaultGuard) {
        let logs = Self::default();
        let writer = logs.clone();
        let subscriber = tracing_subscriber::fmt()
            .json()
            .with_writer(move || writer.clone())
            .finish();
        (logs, tracing::subscriber::set_default(subscriber))
    }

    async fn wait_for(&self, text: &str) {
        timeout(TIMEOUT, async {
            while !self.text().contains(text) {
                sleep(Duration::from_millis(5)).await;
            }
        })
        .await
        .unwrap_or_else(|_| panic!("no log entry with {text:?}: {}", self.text()));
    }

    fn text(&self) -> String {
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

#[tokio::test]
async fn a_job_exists_exactly_when_its_transaction_is_committed() {
    let (_database, pool) = database().await;
    let mut rolled_back = pool.begin().await.expect("a transaction");
    jobs::create(&mut rolled_back, &greet("nobody"))
        .await
        .expect("a job");
    rolled_back.rollback().await.expect("a rollback");
    create(&pool, &greet("Ada")).await;
    assert_eq!(stored_jobs(&pool).await, 1);

    let (handlers, mut names) = reporting();
    start(&pool, handlers, settings());

    assert_eq!(next(&mut names).await, "Ada");
}

#[tokio::test]
async fn a_completed_job_is_deleted() {
    let (_database, pool) = database().await;
    create(&pool, &greet("Ada")).await;

    let (handlers, mut names) = reporting();
    start(&pool, handlers, settings());

    assert_eq!(next(&mut names).await, "Ada");
    wait_for_stored_jobs(&pool, 0).await;
}

#[tokio::test]
async fn a_postponed_job_does_not_run_early() {
    let (_database, pool) = database().await;
    let time = OffsetDateTime::now_utc() + Duration::from_millis(500);
    let mut transaction = pool.begin().await.expect("a transaction");
    jobs::create_at(&mut transaction, &greet("later"), time)
        .await
        .expect("a job");
    transaction.commit().await.expect("a commit");
    create(&pool, &greet("now")).await;

    let (handlers, mut names) = reporting();
    start(&pool, handlers, settings());

    assert_eq!(next(&mut names).await, "now");
    assert_eq!(next(&mut names).await, "later");
    assert!(OffsetDateTime::now_utc() >= time);
}

#[tokio::test]
async fn jobs_run_at_once_up_to_the_limit() {
    const LIMIT: usize = 2;

    let (_database, pool) = database().await;
    for _ in 0..3 * LIMIT {
        create(&pool, &greet("Ada")).await;
    }
    let running = Arc::new(AtomicUsize::new(0));
    let highest = Arc::new(AtomicUsize::new(0));
    // Lets nobody pass until as many jobs as allowed are running.
    let barrier = Arc::new(Barrier::new(LIMIT));

    let mut handlers = Handlers::new();
    let most = highest.clone();
    handlers
        .register(move |_: Greet| {
            let (running, most, barrier) = (running.clone(), most.clone(), barrier.clone());
            async move {
                most.fetch_max(running.fetch_add(1, Ordering::SeqCst) + 1, Ordering::SeqCst);
                barrier.wait().await;
                // The worker looks for more jobs several times in the meantime.
                sleep(10 * settings().poll_interval).await;
                running.fetch_sub(1, Ordering::SeqCst);
                Ok(())
            }
        })
        .expect("the first handler of this kind");
    let settings = WorkerSettings {
        concurrency: 2,
        ..settings()
    };
    start(&pool, handlers, settings);

    wait_for_stored_jobs(&pool, 0).await;
    assert_eq!(highest.load(Ordering::SeqCst), LIMIT);
}

#[tokio::test]
async fn two_workers_do_not_run_the_same_job() {
    const JOBS: usize = 100;

    let (_database, pool) = database().await;
    for number in 0..JOBS {
        create(&pool, &greet(&format!("{number:03}"))).await;
    }

    let (first, mut first_names) = reporting();
    let (second, mut second_names) = reporting();
    start(&pool, first, settings());
    start(&pool, second, settings());
    wait_for_stored_jobs(&pool, 0).await;

    let mut names = Vec::new();
    for receiver in [&mut first_names, &mut second_names] {
        while let Ok(name) = receiver.try_recv() {
            names.push(name);
        }
    }
    names.sort();
    let expected: Vec<String> = (0..JOBS).map(|number| format!("{number:03}")).collect();
    assert_eq!(names, expected);
}

#[tokio::test]
async fn no_transaction_is_open_while_a_handler_runs() {
    let (_database, pool) = database().await;
    create(&pool, &greet("Ada")).await;
    let (sender, mut started) = unbounded_channel();

    let mut handlers = Handlers::new();
    handlers
        .register(move |job: Greet| {
            let sender = sender.clone();
            async move {
                sender.send(job.name)?;
                std::future::pending().await
            }
        })
        .expect("the first handler of this kind");
    start(&pool, handlers, settings());
    next(&mut started).await;

    let open = sqlx::query_scalar!(
        r#"SELECT count(*) AS "count!" FROM pg_stat_activity
           WHERE datname = current_database() AND state LIKE 'idle in transaction%'"#
    )
    .fetch_one(&pool)
    .await
    .expect("the activity should be readable");
    assert_eq!(open, 0);
}

/// Retries quickly.
fn eager() -> WorkerSettings {
    WorkerSettings {
        retry_delay: Duration::from_millis(1),
        max_retry_delay: Duration::from_millis(10),
        ..settings()
    }
}

/// A kind of job with its own number of attempts.
#[derive(Serialize, Deserialize)]
struct Fragile;

impl Job for Fragile {
    const KIND: &'static str = "fragile";
    const MAX_ATTEMPTS: u16 = 3;
}

async fn create_fragile(pool: &PgPool) {
    let mut transaction = pool.begin().await.expect("a transaction");
    jobs::create(&mut transaction, &Fragile)
        .await
        .expect("a job");
    transaction.commit().await.expect("a commit");
}

/// Registers a handler that counts its runs and always fails.
fn failing<J: Job>(handlers: &mut Handlers) -> Arc<AtomicUsize> {
    let runs = Arc::new(AtomicUsize::new(0));
    let counter = runs.clone();
    handlers
        .register(move |_: J| {
            counter.fetch_add(1, Ordering::SeqCst);
            async { Err("no \0 voice".into()) }
        })
        .expect("the first handler of this kind");
    runs
}

struct FailedJob {
    attempts: i32,
    last_error: String,
}

async fn wait_for_final_failure(pool: &PgPool, kind: &str) -> FailedJob {
    timeout(TIMEOUT, async {
        loop {
            let failed = sqlx::query_as!(
                FailedJob,
                r#"SELECT attempts, last_error AS "last_error!" FROM jobs
                   WHERE kind = $1 AND failed_at BETWEEN now() - interval '1 minute' AND now()"#,
                kind
            )
            .fetch_optional(pool)
            .await
            .expect("the jobs should be readable");
            if let Some(failed) = failed {
                return failed;
            }
            sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .expect("the job should finally fail")
}

#[tokio::test]
async fn a_job_that_fails_at_first_runs_again_and_succeeds() {
    let (_database, pool) = database().await;
    create(&pool, &greet("Ada")).await;
    let runs = Arc::new(AtomicUsize::new(0));
    let counter = runs.clone();

    let mut handlers = Handlers::new();
    handlers
        .register(move |_: Greet| {
            let earlier = counter.fetch_add(1, Ordering::SeqCst);
            async move {
                if earlier < 2 {
                    return Err("not yet".into());
                }
                Ok(())
            }
        })
        .expect("the first handler of this kind");
    start(&pool, handlers, eager());

    wait_for_stored_jobs(&pool, 0).await;
    assert_eq!(runs.load(Ordering::SeqCst), 3);
}

#[tokio::test]
async fn a_job_finally_fails_after_its_last_attempt() {
    let (logs, _guard) = Logs::capture();
    let (_database, pool) = database().await;
    create_fragile(&pool).await;
    let (mut handlers, mut names) = reporting();
    let runs = failing::<Fragile>(&mut handlers);
    start(&pool, handlers, eager());

    let failed = wait_for_final_failure(&pool, "fragile").await;

    assert_eq!(failed.attempts, 3);
    assert_eq!(failed.last_error, "no \u{fffd} voice");
    logs.wait_for("a job finally failed").await;
    let entry = entry(&logs, "a job finally failed");
    for part in ["ERROR", "fragile", "voice", r#""attempts":3"#] {
        assert!(entry.contains(part), "{entry}");
    }

    // The worker goes on with other jobs, but not with this one.
    sleep(10 * eager().max_retry_delay).await;
    create(&pool, &greet("Ada")).await;
    assert_eq!(next(&mut names).await, "Ada");
    assert_eq!(runs.load(Ordering::SeqCst), 3);
    wait_for_stored_jobs(&pool, 1).await;
}

#[tokio::test]
async fn a_job_has_10_attempts_by_default() {
    let (_database, pool) = database().await;
    create(&pool, &greet("Ada")).await;
    let mut handlers = Handlers::new();
    let runs = failing::<Greet>(&mut handlers);
    start(&pool, handlers, eager());

    wait_for_final_failure(&pool, "greet").await;

    assert_eq!(runs.load(Ordering::SeqCst), 10);
}

#[tokio::test]
async fn a_panic_and_an_unreadable_payload_are_failed_attempts() {
    /// Its handler panics before it returns a future.
    #[derive(Serialize, Deserialize)]
    struct Hasty;

    impl Job for Hasty {
        const KIND: &'static str = "hasty";
        const MAX_ATTEMPTS: u16 = 3;
    }

    /// A payload from an older version, which the current one cannot read.
    #[derive(Serialize, Deserialize)]
    struct Outdated {
        size: u32,
    }

    impl Job for Outdated {
        const KIND: &'static str = "unreadable";
        const MAX_ATTEMPTS: u16 = 2;
    }

    #[derive(Serialize, Deserialize)]
    struct Current {
        length: u32,
    }

    impl Job for Current {
        const KIND: &'static str = Outdated::KIND;
    }

    let (_database, pool) = database().await;
    create_fragile(&pool).await;
    let mut transaction = pool.begin().await.expect("a transaction");
    jobs::create(&mut transaction, &Outdated { size: 1 })
        .await
        .expect("a job");
    jobs::create(&mut transaction, &Hasty).await.expect("a job");
    transaction.commit().await.expect("a commit");

    let (mut handlers, mut names) = reporting();
    handlers
        .register(|_: Fragile| async { panic!("dropped it") })
        .expect("the first handler of this kind");
    handlers
        .register(|_: Hasty| -> Ready<Result<(), HandlerError>> { panic!("dropped it") })
        .expect("the first handler of this kind");
    handlers
        .register(|job: Current| async move { Err(format!("read {}", job.length).into()) })
        .expect("the first handler of this kind");
    start(&pool, handlers, eager());

    for kind in ["fragile", "hasty"] {
        let panicked = wait_for_final_failure(&pool, kind).await;
        assert_eq!(panicked.attempts, 3);
        assert!(panicked.last_error.contains("dropped it"));
    }
    let unreadable = wait_for_final_failure(&pool, "unreadable").await;
    assert_eq!(unreadable.attempts, 2);
    assert!(unreadable.last_error.contains("length"));
    create(&pool, &greet("Ada")).await;
    assert_eq!(next(&mut names).await, "Ada");
}

#[tokio::test]
async fn the_delay_doubles_up_to_one_hour() {
    #[derive(Serialize, Deserialize)]
    struct Stubborn;

    impl Job for Stubborn {
        const KIND: &'static str = "stubborn";
        const MAX_ATTEMPTS: u16 = 12;
    }

    let (_database, pool) = database().await;
    let mut transaction = pool.begin().await.expect("a transaction");
    jobs::create(&mut transaction, &Stubborn)
        .await
        .expect("a job");
    transaction.commit().await.expect("a commit");
    let mut handlers = Handlers::new();
    failing::<Stubborn>(&mut handlers);
    // The default delays.
    start(&pool, handlers, settings());

    for (attempts, expected) in (1..).zip([10, 20, 40, 80, 160, 320, 640, 1280, 2560, 3600, 3600]) {
        let delay = timeout(TIMEOUT, async {
            loop {
                let delay = sqlx::query_scalar!(
                    r#"SELECT extract(epoch FROM run_at - now())::float8 AS "delay!" FROM jobs
                       WHERE attempts = $1 AND reservation_id IS NULL"#,
                    attempts
                )
                .fetch_optional(&pool)
                .await
                .expect("the job should be readable");
                if let Some(delay) = delay {
                    return delay;
                }
                sleep(Duration::from_millis(5)).await;
            }
        })
        .await
        .expect("the attempt should fail");
        let expected = f64::from(expected);
        // Not exact: time passes before the query, and its clock can start just before the failure.
        assert!(
            (delay - expected).abs() < 5.0,
            "{delay} seconds after attempt {attempts}"
        );
        sqlx::query!("UPDATE jobs SET run_at = now()")
            .execute(&pool)
            .await
            .expect("the job should become due");
    }
}

/// Reservations that expire quickly, but are extended often enough for a busy machine.
fn short_lived() -> WorkerSettings {
    WorkerSettings {
        reservation: Duration::from_secs(1),
        extension_interval: Duration::from_millis(100),
        ..eager()
    }
}

/// Registers a handler that reports its start and never ends.
fn endless<J: Job>(handlers: &mut Handlers) -> UnboundedReceiver<String> {
    let (sender, started) = unbounded_channel();
    handlers
        .register(move |_: J| {
            let sender = sender.clone();
            async move {
                sender.send(J::KIND.to_owned())?;
                std::future::pending().await
            }
        })
        .expect("the first handler of this kind");
    started
}

#[tokio::test]
async fn a_job_longer_than_its_reservation_runs_once() {
    let (_database, pool) = database().await;
    create(&pool, &greet("Ada")).await;
    let runs = Arc::new(AtomicUsize::new(0));

    for _ in 0..2 {
        let runs = runs.clone();
        let mut handlers = Handlers::new();
        handlers
            .register(move |_: Greet| {
                runs.fetch_add(1, Ordering::SeqCst);
                async {
                    sleep(short_lived().reservation * 5 / 2).await;
                    Ok(())
                }
            })
            .expect("the first handler of this kind");
        start(&pool, handlers, short_lived());
    }

    wait_for_stored_jobs(&pool, 0).await;
    assert_eq!(runs.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn another_worker_takes_over_the_job_of_an_aborted_one() {
    let (_database, pool) = database().await;
    create(&pool, &greet("Ada")).await;
    let mut handlers = Handlers::new();
    let mut started = endless::<Greet>(&mut handlers);
    let first = start(&pool, handlers, short_lived());
    next(&mut started).await;

    let (handlers, mut names) = reporting();
    start(&pool, handlers, short_lived());
    first.abort();
    let aborted = Instant::now();

    assert_eq!(next(&mut names).await, "Ada");
    assert!(aborted.elapsed() > short_lived().reservation / 2);
    wait_for_stored_jobs(&pool, 0).await;
}

/// A kind of job with a single attempt.
#[derive(Serialize, Deserialize)]
struct Deadly;

impl Job for Deadly {
    const KIND: &'static str = "deadly";
    const MAX_ATTEMPTS: u16 = 1;
}

async fn create_deadly(pool: &PgPool) {
    let mut transaction = pool.begin().await.expect("a transaction");
    jobs::create(&mut transaction, &Deadly)
        .await
        .expect("a job");
    transaction.commit().await.expect("a commit");
}

#[tokio::test]
async fn a_job_whose_last_worker_died_finally_fails() {
    let (logs, _guard) = Logs::capture();
    let (_database, pool) = database().await;
    create_deadly(&pool).await;
    let mut handlers = Handlers::new();
    let mut started = endless::<Deadly>(&mut handlers);
    let first = start(&pool, handlers, short_lived());
    next(&mut started).await;
    first.abort();

    let mut handlers = Handlers::new();
    let runs = failing::<Deadly>(&mut handlers);
    start(&pool, handlers, short_lived());

    let failed = wait_for_final_failure(&pool, "deadly").await;
    assert_eq!(failed.attempts, 1);
    assert!(failed.last_error.contains("expired"));
    assert_eq!(runs.load(Ordering::SeqCst), 0);
    logs.wait_for("a job finally failed").await;
    let text = logs.text();
    let entry = text
        .lines()
        .find(|line| line.contains("a job finally failed"))
        .expect("the log entry");
    for part in ["ERROR", "deadly", "expired"] {
        assert!(entry.contains(part), "{entry}");
    }
}

#[tokio::test]
async fn a_worker_without_a_valid_reservation_cannot_change_the_job() {
    // What the first worker tries after it lost the reservation, and what it logs then.
    for (action, message) in [
        (
            "complete",
            "a job was completed after losing its reservation",
        ),
        ("fail", "a job failed after losing its reservation"),
        (
            "extend",
            "a running job lost its reservation and was aborted",
        ),
    ] {
        let (logs, _guard) = Logs::capture();
        let (_database, pool) = database().await;
        create(&pool, &greet("Ada")).await;
        let (sender, mut started) = unbounded_channel();
        let lost = Arc::new(Notify::new());
        let reservation_is_lost = lost.clone();
        // Closed as soon as the handler has ended, also if it was aborted.
        let (alive, mut ended) = unbounded_channel::<()>();
        let alive = Arc::new(Mutex::new(Some(alive)));
        let mut handlers = Handlers::new();
        handlers
            .register(move |job: Greet| {
                let (sender, lost) = (sender.clone(), reservation_is_lost.clone());
                let alive = alive.lock().expect("the sender").take();
                async move {
                    let _alive = alive;
                    sender.send(job.name)?;
                    lost.notified().await;
                    match action {
                        "complete" => Ok(()),
                        "fail" => Err("no voice".into()),
                        _ => std::future::pending().await,
                    }
                }
            })
            .expect("the first handler of this kind");
        let settings = WorkerSettings {
            // Otherwise the loss is noticed before the handler ends.
            extension_interval: if action == "extend" {
                Duration::from_millis(50)
            } else {
                TIMEOUT
            },
            ..eager()
        };
        start(&pool, handlers, settings);
        next(&mut started).await;

        // Stands in for a successor that took the job over, which had also failed before.
        let successor = sqlx::query!(
            r#"UPDATE jobs
               SET reservation_id = gen_random_uuid(), reserved_until = now() + interval '1 hour',
                   failed_reservations = ARRAY[gen_random_uuid()]
               RETURNING to_jsonb(jobs) AS "job!""#
        )
        .fetch_one(&pool)
        .await
        .expect("the job should be reserved");
        lost.notify_one();
        logs.wait_for(message).await;
        timeout(TIMEOUT, ended.recv())
            .await
            .expect("the handler should have ended");

        let job = sqlx::query_scalar!(r#"SELECT to_jsonb(jobs) AS "job!" FROM jobs"#)
            .fetch_one(&pool)
            .await
            .expect("the job should still exist");
        assert_eq!(job, successor.job, "after trying to {action}");
    }
}

/// Stands between a worker and PostgreSQL, so that a test can interrupt only its own connections.
struct Proxy {
    address: SocketAddr,
    target: String,
    silent: watch::Sender<bool>,
    connections: JoinHandle<()>,
}

impl Proxy {
    /// Passes connections on to the PostgreSQL that `pool` uses.
    async fn start(pool: &PgPool) -> Self {
        let options = pool.connect_options();
        let target = format!("{}:{}", options.get_host(), options.get_port());
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("a free port");
        let address = listener.local_addr().expect("the address");
        let silent = watch::Sender::new(false);
        let connections = tokio::spawn(forward(listener, target.clone(), silent.subscribe()));
        Self {
            address,
            target,
            silent,
            connections,
        }
    }

    /// A pool with a single connection, so that a connection lost for good is noticed.
    fn pool(&self, database: &TestDatabase) -> PgPool {
        let port = self.address.port();
        PgPoolOptions::new()
            .max_connections(1)
            // Lets the queries of the worker meet the interruption instead of the pool's own test.
            .test_before_acquire(false)
            // The last parameters in an address win.
            .connect_lazy(&format!("{}&host=127.0.0.1&port={port}", database.url()))
            .expect("a pool")
    }

    /// Ends all connections and refuses new ones.
    async fn refuse(&mut self) {
        self.connections.abort();
        let _ = (&mut self.connections).await;
    }

    async fn accept_again(&mut self) {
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

#[tokio::test]
async fn the_worker_resumes_after_the_database_refused_connections() {
    let (logs, _guard) = Logs::capture();
    let (database, pool) = database().await;
    let mut proxy = Proxy::start(&pool).await;
    let (handlers, mut names) = reporting();
    start(&proxy.pool(&database), handlers, impatient());
    create(&pool, &greet("before")).await;
    assert_eq!(next(&mut names).await, "before");

    proxy.refuse().await;
    logs.wait_for("cannot look for due jobs").await;
    proxy.accept_again().await;
    create(&pool, &greet("after")).await;

    assert_eq!(next(&mut names).await, "after");
}

#[tokio::test]
async fn the_worker_resumes_after_its_connection_went_silent() {
    let (logs, _guard) = Logs::capture();
    let (database, pool) = database().await;
    let proxy = Proxy::start(&pool).await;
    let (handlers, mut names) = reporting();
    start(&proxy.pool(&database), handlers, impatient());
    create(&pool, &greet("before")).await;
    assert_eq!(next(&mut names).await, "before");

    proxy.silent.send_replace(true);
    logs.wait_for("cannot look for due jobs").await;
    proxy.silent.send_replace(false);
    create(&pool, &greet("after")).await;

    assert_eq!(next(&mut names).await, "after");
}

/// Waits until the only job is reserved, or until its reservation has expired.
async fn wait_for_reservation(pool: &PgPool, valid: bool) {
    timeout(TIMEOUT, async {
        loop {
            let current = sqlx::query_scalar!(
                r#"SELECT coalesce(reserved_until > now(), false) AS "valid!" FROM jobs"#
            )
            .fetch_one(pool)
            .await
            .expect("the job should still exist");
            if current == valid {
                return;
            }
            sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .expect("the reservation should change");
}

#[tokio::test]
async fn a_running_job_survives_an_outage_longer_than_its_reservation() {
    for ends_during_outage in [false, true] {
        let (logs, _guard) = Logs::capture();
        let (database, pool) = database().await;
        create_deadly(&pool).await;
        let mut proxy = Proxy::start(&pool).await;
        let finish = Arc::new(Notify::new());
        let finished = finish.clone();
        let (sender, mut started) = unbounded_channel();
        let mut handlers = Handlers::new();
        handlers
            .register(move |_: Deadly| {
                let (sender, finished) = (sender.clone(), finished.clone());
                async move {
                    sender.send("started".to_owned())?;
                    finished.notified().await;
                    Ok(())
                }
            })
            .expect("the first handler of this kind");
        let settings = WorkerSettings {
            database_timeout: Duration::from_millis(300),
            ..short_lived()
        };
        start(&proxy.pool(&database), handlers, settings);
        next(&mut started).await;

        proxy.refuse().await;
        wait_for_reservation(&pool, false).await;
        if ends_during_outage {
            finish.notify_one();
            logs.wait_for("cannot store the result of a job yet").await;
        }
        proxy.accept_again().await;
        if !ends_during_outage {
            wait_for_reservation(&pool, true).await;
            finish.notify_one();
        }

        // The job is completed, neither repeated nor marked as failed.
        wait_for_stored_jobs(&pool, 0).await;
        assert!(started.try_recv().is_err());
        assert!(!logs.text().contains("finally failed"));
    }
}

/// Registers a handler that reports its start, waits for the notification and ends as told.
fn controlled(succeeds: bool) -> (Handlers, UnboundedReceiver<String>, Arc<Notify>) {
    let (sender, started) = unbounded_channel();
    let finish = Arc::new(Notify::new());
    let finished = finish.clone();
    let mut handlers = Handlers::new();
    handlers
        .register(move |job: Greet| {
            let (sender, finished) = (sender.clone(), finished.clone());
            async move {
                sender.send(job.name)?;
                finished.notified().await;
                if succeeds {
                    Ok(())
                } else {
                    Err("no voice".into())
                }
            }
        })
        .expect("the first handler of this kind");
    (handlers, started, finish)
}

#[tokio::test]
async fn a_worker_does_not_reserve_a_job_that_it_is_still_running() {
    let (_database, pool) = database().await;
    create(&pool, &greet("Ada")).await;
    let (handlers, mut started, finish) = controlled(true);
    let settings = WorkerSettings {
        reservation: Duration::from_millis(100),
        // The reservation expires although the handler is fine, as after an outage.
        extension_interval: TIMEOUT,
        ..settings()
    };
    start(&pool, handlers, settings);
    assert_eq!(next(&mut started).await, "Ada");
    wait_for_reservation(&pool, false).await;

    // The older job would be reserved before this one.
    create(&pool, &greet("Grace")).await;

    assert_eq!(next(&mut started).await, "Grace");
    finish.notify_waiters();
    wait_for_stored_jobs(&pool, 0).await;
    assert!(started.try_recv().is_err());
}

/// Makes PostgreSQL store the result of a job only after `impatient` workers stopped waiting.
async fn delay_results(pool: &PgPool) {
    sqlx::raw_sql(
        "CREATE FUNCTION delay() RETURNS trigger LANGUAGE plpgsql AS $$
         BEGIN
             PERFORM pg_sleep(1);
             RETURN coalesce(NEW, OLD);
         END $$;
         CREATE TRIGGER delay_completion BEFORE DELETE ON jobs
             FOR EACH ROW EXECUTE FUNCTION delay();
         CREATE TRIGGER delay_failure BEFORE UPDATE ON jobs
             FOR EACH ROW WHEN (NEW.reservation_id IS NULL) EXECUTE FUNCTION delay();",
    )
    .execute(pool)
    .await
    .expect("the triggers");
}

const NOT_STORED_YET: &str = "cannot store the result of a job yet";
const LOST: &str = "after losing its reservation";

/// Returns the only log entry that contains `text`.
fn entry(logs: &Logs, text: &str) -> String {
    let logs = logs.text();
    let entries: Vec<&str> = logs.lines().filter(|line| line.contains(text)).collect();
    assert_eq!(entries.len(), 1, "{text:?} in {logs}");
    entries.concat()
}

#[tokio::test]
async fn a_late_answer_to_a_completed_job_causes_no_warning_about_its_reservation() {
    let (logs, _guard) = Logs::capture();
    let (_database, pool) = database().await;
    delay_results(&pool).await;
    create(&pool, &greet("Ada")).await;
    create(&pool, &greet("Grace")).await;
    let (handlers, mut names) = reporting();
    let settings = WorkerSettings {
        // The second job starts once the worker is done with the first one.
        concurrency: 1,
        ..impatient()
    };
    start(&pool, handlers, settings);

    assert_eq!(next(&mut names).await, "Ada");
    assert_eq!(next(&mut names).await, "Grace");

    assert!(logs.text().contains(NOT_STORED_YET), "{}", logs.text());
    assert!(!logs.text().contains(LOST), "{}", logs.text());
}

#[tokio::test]
async fn a_late_answer_to_a_failed_job_does_not_change_its_log_entry() {
    for (finally, message, level) in [
        (false, "a job failed and will run again", "WARN"),
        (true, "a job finally failed", "ERROR"),
    ] {
        let (logs, _guard) = Logs::capture();
        let (_database, pool) = database().await;
        delay_results(&pool).await;
        let mut handlers = Handlers::new();
        if finally {
            create_deadly(&pool).await;
            failing::<Deadly>(&mut handlers);
        } else {
            create(&pool, &greet("Ada")).await;
            failing::<Greet>(&mut handlers);
        }
        start(&pool, handlers, impatient());

        logs.wait_for(message).await;

        let entry = entry(&logs, message);
        for part in [level, "voice", r#""attempts":1"#] {
            assert!(entry.contains(part), "{entry}");
        }
        assert!(logs.text().contains(NOT_STORED_YET), "{}", logs.text());
        assert!(!logs.text().contains(LOST), "{}", logs.text());
    }
}

#[tokio::test]
async fn a_failure_is_recognised_after_another_worker_ran_the_job_again() {
    for successor in ["runs", "fails", "completes"] {
        let (logs, _guard) = Logs::capture();
        let (database, pool) = database().await;
        delay_results(&pool).await;
        create(&pool, &greet("Ada")).await;
        let mut proxy = Proxy::start(&pool).await;
        let (handlers, mut started, finish) = controlled(false);
        let settings = WorkerSettings {
            retry_delay: Duration::from_millis(1),
            ..impatient()
        };
        start(&proxy.pool(&database), handlers, settings);
        next(&mut started).await;

        // PostgreSQL stores the failure, but the worker cannot learn about it.
        finish.notify_one();
        logs.wait_for(NOT_STORED_YET).await;
        proxy.refuse().await;
        let (handlers, mut again, finish) = controlled(successor == "completes");
        start(&pool, handlers, self::settings());
        next(&mut again).await;
        if successor != "runs" {
            finish.notify_one();
        }
        match successor {
            "fails" => logs.wait_for(r#""attempts":2"#).await,
            "completes" => wait_for_stored_jobs(&pool, 0).await,
            _ => {}
        }
        proxy.accept_again().await;

        logs.wait_for(r#""attempts":1"#).await;
        let entry = entry(&logs, r#""attempts":1"#);
        assert!(entry.contains("a job failed and will run again"), "{entry}");
        assert!(!logs.text().contains(LOST), "{}", logs.text());
    }
}

/// Whether the job succeeds, and what the log says if its reservation was lost.
const LOST_RESULTS: [(bool, &str); 2] = [
    (true, "a job was completed after losing its reservation"),
    (false, "a job failed after losing its reservation"),
];

#[tokio::test]
async fn a_reservation_lost_before_an_unanswered_result_is_logged() {
    for (succeeds, message) in LOST_RESULTS {
        let (logs, _guard) = Logs::capture();
        let (database, pool) = database().await;
        create(&pool, &greet("Ada")).await;
        let proxy = Proxy::start(&pool).await;
        let (handlers, mut started, finish) = controlled(succeeds);
        start(&proxy.pool(&database), handlers, impatient());
        next(&mut started).await;

        // Stands in for a successor that took the job over, which had also failed before.
        sqlx::query!(
            "UPDATE jobs SET reservation_id = gen_random_uuid(),
                             reserved_until = now() + interval '1 hour',
                             failed_reservations = ARRAY[gen_random_uuid()]"
        )
        .execute(&pool)
        .await
        .expect("the job should be reserved");
        proxy.silent.send_replace(true);
        finish.notify_one();
        logs.wait_for(NOT_STORED_YET).await;
        proxy.silent.send_replace(false);

        logs.wait_for(message).await;
    }
}

#[tokio::test]
async fn a_job_that_is_gone_before_its_result_is_sent_had_lost_its_reservation() {
    for (succeeds, message) in LOST_RESULTS {
        let (logs, _guard) = Logs::capture();
        let (database, pool) = database().await;
        create(&pool, &greet("Ada")).await;
        let single = PgPoolOptions::new()
            .max_connections(1)
            .connect(database.url())
            .await
            .expect("a pool");
        let (handlers, mut started, finish) = controlled(succeeds);
        start(&single, handlers, impatient());
        next(&mut started).await;

        // Without a connection, the worker cannot even send the result.
        let connection = single.acquire().await.expect("the only connection");
        finish.notify_one();
        logs.wait_for(NOT_STORED_YET).await;
        // Stands in for a successor that completed the job.
        sqlx::query!("DELETE FROM jobs")
            .execute(&pool)
            .await
            .expect("the job should be deleted");
        drop(connection);

        logs.wait_for(message).await;
    }
}

#[tokio::test]
async fn a_job_that_is_gone_after_its_result_was_rejected_had_lost_its_reservation() {
    for (succeeds, message) in LOST_RESULTS {
        let (logs, _guard) = Logs::capture();
        let (_database, pool) = database().await;
        create(&pool, &greet("Ada")).await;
        let (handlers, mut started, finish) = controlled(succeeds);
        start(&pool, handlers, settings());
        next(&mut started).await;

        sqlx::raw_sql(
            "CREATE FUNCTION reject() RETURNS trigger LANGUAGE plpgsql AS $$
             BEGIN
                 RAISE 'rejected';
             END $$;
             CREATE TRIGGER reject BEFORE UPDATE OR DELETE ON jobs
                 FOR EACH ROW EXECUTE FUNCTION reject();",
        )
        .execute(&pool)
        .await
        .expect("the trigger");
        finish.notify_one();
        logs.wait_for(NOT_STORED_YET).await;
        // Stands in for a successor that completed the job. Both statements are one transaction.
        sqlx::raw_sql("DROP TRIGGER reject ON jobs; DELETE FROM jobs;")
            .execute(&pool)
            .await
            .expect("the job should be deleted");

        logs.wait_for(message).await;
    }
}

/// Stores an event and a failed job of the kind `name`, both from `days` ago.
async fn store_old(pool: &PgPool, name: &str, days: i32) {
    sqlx::query!(
        "WITH event AS (
             INSERT INTO events (kind, payload, stored_at)
             VALUES ($1, 'null', now() - make_interval(days => $2))
         )
         INSERT INTO jobs (kind, payload, max_attempts, failed_at)
         VALUES ($1, 'null', 1, now() - make_interval(days => $2))",
        name,
        days,
    )
    .execute(pool)
    .await
    .expect("an event and a failed job");
}

async fn wait_for_kinds(pool: &PgPool, jobs: &[&str], events: &[&str]) {
    let stored = async || {
        sqlx::query!(
            r#"SELECT ARRAY(SELECT kind FROM jobs ORDER BY kind) AS "jobs!",
                      ARRAY(SELECT kind FROM events ORDER BY kind) AS "events!""#
        )
        .fetch_one(pool)
        .await
        .expect("jobs and events should be readable")
    };
    let expected = timeout(TIMEOUT, async {
        loop {
            let stored = stored().await;
            if stored.jobs == jobs && stored.events == events {
                return;
            }
            sleep(Duration::from_millis(5)).await;
        }
    });
    if expected.await.is_err() {
        let stored = stored().await;
        panic!("jobs {:?}, events {:?}", stored.jobs, stored.events);
    }
}

#[tokio::test]
async fn old_failed_jobs_and_events_are_deleted_at_the_start_and_regularly() {
    let (_database, pool) = database().await;
    store_old(&pool, "expired", 31).await;
    store_old(&pool, "recent", 29).await;
    // Waits for a handler, for longer than failed jobs are kept.
    let mut transaction = pool.begin().await.expect("a transaction");
    let long_ago = OffsetDateTime::now_utc() - Duration::from_secs(60 * 24 * 60 * 60);
    jobs::create_at(&mut transaction, &greet("Ada"), long_ago)
        .await
        .expect("a job");
    transaction.commit().await.expect("a commit");

    // The default interval is an hour, so only the clean-up at the start can be seen here.
    let first = start(&pool, Handlers::new(), settings());
    wait_for_kinds(&pool, &["greet", "recent"], &["recent"]).await;
    first.abort();

    let settings = WorkerSettings {
        clean_up_interval: Duration::from_millis(50),
        ..settings()
    };
    start(&pool, Handlers::new(), settings);
    for _ in 0..2 {
        store_old(&pool, "expired", 31).await;
        wait_for_kinds(&pool, &["greet", "recent"], &["recent"]).await;
    }
}

#[tokio::test]
async fn several_workers_clean_up_at_the_same_time() {
    let (logs, _guard) = Logs::capture();
    let (_database, pool) = database().await;
    // More than one worker deletes at once.
    sqlx::query!(
        "WITH old AS (
             INSERT INTO events (kind, payload, stored_at)
             SELECT 'expired', 'null', now() - interval '31 days' FROM generate_series(1, 5000)
         )
         INSERT INTO jobs (kind, payload, max_attempts, failed_at)
         SELECT 'expired', 'null', 1, now() - interval '31 days' FROM generate_series(1, 5000)"
    )
    .execute(&pool)
    .await
    .expect("old events and failed jobs");

    // The default interval is an hour, so the first clean-up has to delete every batch.
    for _ in 0..3 {
        start(&pool, Handlers::new(), settings());
    }

    wait_for_kinds(&pool, &[], &[]).await;
    assert!(!logs.text().contains("ERROR"), "{}", logs.text());
}

#[tokio::test]
async fn the_worker_survives_a_failed_clean_up() {
    let (logs, _guard) = Logs::capture();
    let (_database, pool) = database().await;
    store_old(&pool, "expired", 31).await;
    sqlx::query!("ALTER TABLE events RENAME TO hidden")
        .execute(&pool)
        .await
        .expect("the table should be renamed");
    let (handlers, mut names) = reporting();
    let settings = WorkerSettings {
        clean_up_interval: Duration::from_millis(50),
        ..settings()
    };
    start(&pool, handlers, settings);

    logs.wait_for("cannot delete old events").await;
    create(&pool, &greet("Ada")).await;
    assert_eq!(next(&mut names).await, "Ada");

    sqlx::query("ALTER TABLE hidden RENAME TO events")
        .execute(&pool)
        .await
        .expect("the table should be renamed back");
    wait_for_kinds(&pool, &[], &[]).await;
}

#[test]
fn a_kind_of_job_has_only_one_handler() {
    let (mut handlers, _names) = reporting();

    let error = handlers
        .register(|_: Greet| async { Ok(()) })
        .expect_err("the second handler of this kind");

    assert!(error.to_string().contains("greet"), "{error}");
}
