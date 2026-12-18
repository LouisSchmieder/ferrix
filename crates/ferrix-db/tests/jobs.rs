//! Creating and running jobs, against real PostgreSQL.

#![allow(clippy::expect_used, clippy::panic)]

use std::io::{self, Write};
use std::net::SocketAddr;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use ferrix_db::jobs::{self, Handlers, Job, Worker, WorkerSettings};
use ferrix_db::test_database::TestDatabase;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
use time::OffsetDateTime;
use tokio::io::copy_bidirectional;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};
use tokio::sync::{Barrier, watch};
use tokio::task::{JoinHandle, JoinSet};
use tokio::time::{sleep, timeout};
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
    sqlx::query_scalar!(r#"SELECT count(id) AS "count!" FROM jobs"#)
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

#[tokio::test]
async fn a_failed_job_is_logged_and_stays() {
    let (logs, _guard) = Logs::capture();
    let (_database, pool) = database().await;
    create(&pool, &greet("Ada")).await;

    let mut handlers = Handlers::new();
    handlers
        .register(|_: Greet| async { Err("no voice".into()) })
        .expect("the first handler of this kind");
    start(&pool, handlers, settings());

    logs.wait_for("no voice").await;
    assert_eq!(stored_jobs(&pool).await, 1);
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

#[test]
fn a_kind_of_job_has_only_one_handler() {
    let (mut handlers, _names) = reporting();

    let error = handlers
        .register(|_: Greet| async { Ok(()) })
        .expect_err("the second handler of this kind");

    assert!(error.to_string().contains("greet"), "{error}");
}
