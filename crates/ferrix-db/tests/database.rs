//! Queries and transactions, also on connections that fail, against real PostgreSQL.

#![allow(clippy::expect_used, clippy::panic)]

use std::time::Duration;

use common::{Logs, Proxy};
use ferrix_db::test_database::TestDatabase;
use ferrix_db::{Database, DatabaseSettings};
use sqlx::{Connection, PgConnection};
use tokio::sync::{Barrier, oneshot};
use tokio::time::{Instant, sleep, timeout};

mod common;

const TIMEOUT: Duration = Duration::from_secs(10);

/// A single connection, so that one lost for good is noticed.
fn settings() -> DatabaseSettings {
    DatabaseSettings {
        max_connections: 1,
        timeout: Duration::from_secs(1),
        test_timeout: Duration::from_millis(300),
    }
}

async fn behind_proxy(settings: DatabaseSettings) -> (TestDatabase, Proxy, Database) {
    let test_database = TestDatabase::empty().await.expect("a test database");
    let proxy = Proxy::start(&test_database).await;
    let database = proxy.connect(settings).await;
    (test_database, proxy, database)
}

async fn answer(connection: &mut PgConnection) -> Result<i32, sqlx::Error> {
    sqlx::query_scalar("SELECT 42").fetch_one(connection).await
}

/// Waits until queries work again.
async fn recovery(database: &Database) {
    timeout(TIMEOUT, async {
        while database.query(answer).await.is_err() {}
    })
    .await
    .expect("the pool should recover");
}

#[derive(Debug, PartialEq)]
enum Failure {
    Rule,
    Database,
}

impl From<sqlx::Error> for Failure {
    fn from(_: sqlx::Error) -> Self {
        Self::Database
    }
}

#[tokio::test]
async fn a_transaction_is_committed_only_if_its_work_succeeds() {
    let test_database = TestDatabase::empty().await.expect("a test database");
    let database = ferrix_db::connect_with(test_database.url(), settings())
        .await
        .expect("a connection");
    database
        .query(async |connection| {
            sqlx::query("CREATE TABLE numbers (number int)")
                .execute(connection)
                .await
        })
        .await
        .expect("a table");

    for (number, result) in [(1, Ok("done")), (2, Err(Failure::Rule))] {
        let expected = match &result {
            Ok(text) => Ok(*text),
            Err(_) => Err(Failure::Rule),
        };
        let returned = database
            .transaction(async |transaction| {
                sqlx::query("INSERT INTO numbers VALUES ($1)")
                    .bind(number)
                    .execute(&mut **transaction)
                    .await?;
                result
            })
            .await;
        assert_eq!(returned, expected);
    }

    let stored: Vec<i32> = database
        .query(async |connection| {
            sqlx::query_scalar("SELECT number FROM numbers")
                .fetch_all(connection)
                .await
        })
        .await
        .expect("the numbers");
    assert_eq!(stored, [1]);
}

#[tokio::test]
async fn queries_succeed_at_once_after_idle_connections_went_silent() {
    const CONNECTIONS: u32 = 3;

    let (_test_database, proxy, database) = behind_proxy(DatabaseSettings {
        max_connections: CONNECTIONS,
        timeout: Duration::from_secs(5),
        ..settings()
    })
    .await;
    let barrier = Barrier::new(3);
    let use_connection = || {
        database.query(async |connection| {
            barrier.wait().await;
            answer(connection).await
        })
    };
    let (first, second, third) = tokio::join!(use_connection(), use_connection(), use_connection());
    for result in [first, second, third] {
        result.expect("an answer");
    }
    // Lets the connections return to the pool.
    sleep(Duration::from_millis(100)).await;

    proxy.silence();
    sleep(Duration::from_millis(50)).await;
    proxy.end_silence();

    for _ in 0..CONNECTIONS {
        database.query(answer).await.expect("an answer");
    }
}

#[tokio::test]
async fn the_pool_recovers_after_silence_during_a_query() {
    let (_test_database, proxy, database) = behind_proxy(settings()).await;

    let result = timeout(
        TIMEOUT,
        database.query(async |connection| {
            answer(connection).await?;
            proxy.silence();
            answer(connection).await
        }),
    )
    .await
    .expect("the query should end");

    let error = result.expect_err("nobody answers");
    assert!(error.to_string().contains("no answer within 1s"), "{error}");
    proxy.end_silence();
    recovery(&database).await;
}

#[tokio::test]
async fn the_pool_recovers_after_silence_during_a_transaction() {
    let (_test_database, proxy, database) = behind_proxy(settings()).await;

    // Once for a query of the transaction, once for the commit.
    for query_after_silence in [true, false] {
        let result: Result<(), sqlx::Error> = timeout(
            TIMEOUT,
            database.transaction(async |transaction| {
                answer(transaction).await?;
                proxy.silence();
                if query_after_silence {
                    answer(transaction).await?;
                    panic!("nobody should answer");
                }
                Ok(())
            }),
        )
        .await
        .expect("the transaction should end");

        result.expect_err("nobody answers");
        proxy.end_silence();
        recovery(&database).await;
    }
}

#[tokio::test]
async fn the_pool_recovers_after_silence_while_a_query_returns_its_connection() {
    let (logs, _guard) = Logs::capture();
    let (_test_database, proxy, database) = behind_proxy(settings()).await;

    let result = database
        .query(async |connection| {
            let result = answer(connection).await;
            proxy.silence();
            result
        })
        .await;

    assert_eq!(result.expect("the answer from before the silence"), 42);
    logs.wait_for("did not answer when it was returned").await;
    proxy.end_silence();
    recovery(&database).await;
}

#[tokio::test]
async fn the_pool_recovers_after_silence_while_a_transaction_is_rolled_back() {
    let (logs, _guard) = Logs::capture();
    let (_test_database, proxy, database) = behind_proxy(settings()).await;

    let result: Result<(), Failure> = database
        .transaction(async |transaction| {
            answer(transaction).await?;
            proxy.silence();
            Err(Failure::Rule)
        })
        .await;

    assert_eq!(result, Err(Failure::Rule));
    logs.wait_for("did not answer when it was returned").await;
    proxy.end_silence();
    recovery(&database).await;
}

#[tokio::test]
async fn the_pool_recovers_after_callers_gave_up_on_a_silent_connection() {
    let (_test_database, proxy, database) = behind_proxy(DatabaseSettings {
        // Only the caller ends the wait.
        timeout: Duration::from_secs(60),
        ..settings()
    })
    .await;
    let (sender, silent) = oneshot::channel();
    let caller = tokio::spawn({
        let database = database.clone();
        async move {
            database
                .transaction(async |transaction| {
                    answer(transaction).await?;
                    let _ = sender.send(());
                    std::future::pending::<Result<(), sqlx::Error>>().await
                })
                .await
        }
    });
    silent.await.expect("the transaction should start");

    proxy.silence();
    sleep(Duration::from_millis(50)).await;
    caller.abort();
    proxy.end_silence();

    recovery(&database).await;
}

#[tokio::test]
async fn a_query_ends_and_the_pool_recovers_if_the_database_refuses_connections() {
    let (_test_database, mut proxy, database) = behind_proxy(settings()).await;
    database.query(answer).await.expect("an answer");

    proxy.refuse().await;
    timeout(TIMEOUT, database.query(answer))
        .await
        .expect("the query should end")
        .expect_err("the database is gone");
    proxy.accept_again().await;

    recovery(&database).await;
}

const NO_CONNECTION: &str = "cannot connect to the database";
const NO_FREE_CONNECTION: &str = "no connection came from the pool in time";

#[tokio::test]
async fn the_log_names_the_cause_while_the_database_refuses_connections() {
    let (logs, _guard) = Logs::capture();
    let (_test_database, mut proxy, database) = behind_proxy(settings()).await;
    database.query(answer).await.expect("an answer");

    proxy.refuse().await;
    database
        .query(answer)
        .await
        .expect_err("the database is gone");

    logs.wait_for("Connection refused").await;
    let text = logs.text();
    assert!(text.contains(NO_CONNECTION), "{text}");
    assert!(!text.contains(NO_FREE_CONNECTION), "{text}");
}

#[tokio::test]
async fn the_log_names_a_missing_answer_while_the_database_is_silent() {
    let (logs, _guard) = Logs::capture();
    let (_test_database, proxy, database) = behind_proxy(settings()).await;
    database.query(answer).await.expect("an answer");

    proxy.silence();
    database.query(answer).await.expect_err("nobody answers");

    logs.wait_for(NO_CONNECTION).await;
    let text = logs.text();
    assert!(text.contains("no answer within 1s"), "{text}");
    assert!(!text.contains(NO_FREE_CONNECTION), "{text}");
}

#[tokio::test]
async fn the_log_names_a_pool_without_a_free_connection() {
    let (logs, _guard) = Logs::capture();
    let test_database = TestDatabase::migrated().await.expect("a test database");
    let database = ferrix_db::connect_with(test_database.url(), settings())
        .await
        .expect("a connection");
    // A migration has no time limit, so it keeps the only connection while it waits for the lock.
    let mut other = PgConnection::connect(test_database.url())
        .await
        .expect("a connection");
    let mut lock = other.begin().await.expect("a transaction");
    sqlx::query("LOCK TABLE _sqlx_migrations")
        .execute(&mut *lock)
        .await
        .expect("a lock");

    let (migrated, ()) = tokio::join!(ferrix_db::migrate(&database), async {
        // Lets the migration take the connection.
        sleep(Duration::from_millis(100)).await;
        database
            .query(answer)
            .await
            .expect_err("no connection is free");
        logs.wait_for(NO_FREE_CONNECTION).await;
        lock.rollback().await.expect("a rollback");
    });

    migrated.expect("a migration");
    assert!(!logs.text().contains(NO_CONNECTION), "{}", logs.text());
}

#[tokio::test]
async fn queries_that_fail_together_try_a_single_connection_outside_the_pool() {
    let (logs, _guard) = Logs::capture();
    let (_test_database, proxy, database) = behind_proxy(DatabaseSettings {
        max_connections: 3,
        ..settings()
    })
    .await;
    database.query(answer).await.expect("an answer");

    proxy.silence();
    let (first, second, third) = tokio::join!(
        database.query(answer),
        database.query(answer),
        database.query(answer)
    );
    for result in [first, second, third] {
        result.expect_err("nobody answers");
    }

    logs.wait_for(NO_CONNECTION).await;
    // Leaves time for a second attempt, which would also fail after 1 second.
    sleep(Duration::from_millis(1500)).await;
    assert_eq!(
        logs.text().matches(NO_CONNECTION).count(),
        1,
        "{}",
        logs.text()
    );
}

#[tokio::test]
async fn the_cause_is_logged_again_in_a_later_outage() {
    let (logs, _guard) = Logs::capture();
    let (_test_database, mut proxy, database) = behind_proxy(settings()).await;
    database.query(answer).await.expect("an answer");

    for outage in 1..=2 {
        proxy.refuse().await;
        database
            .query(answer)
            .await
            .expect_err("the database is gone");
        timeout(TIMEOUT, async {
            while logs.text().matches("Connection refused").count() < outage {
                sleep(Duration::from_millis(5)).await;
            }
        })
        .await
        .unwrap_or_else(|_| panic!("no cause for outage {outage}: {}", logs.text()));
        proxy.accept_again().await;
        recovery(&database).await;
    }
}

#[tokio::test]
async fn a_slow_query_does_not_look_for_a_cause() {
    let (logs, _guard) = Logs::capture();
    let (_test_database, _proxy, database) = behind_proxy(settings()).await;

    database
        .query(async |connection| sqlx::query("SELECT pg_sleep(2)").execute(connection).await)
        .await
        .expect_err("the query takes longer than its limit");
    // A connection outside the pool would have answered by now.
    sleep(Duration::from_millis(1000)).await;

    let text = logs.text();
    assert!(!text.contains(NO_CONNECTION), "{text}");
    assert!(!text.contains(NO_FREE_CONNECTION), "{text}");
}

#[tokio::test]
async fn a_connection_is_closed_if_its_caller_gave_up() {
    async fn process(connection: &mut PgConnection) -> Result<i32, sqlx::Error> {
        sqlx::query_scalar("SELECT pg_backend_pid()")
            .fetch_one(connection)
            .await
    }

    let (_test_database, _proxy, database) = behind_proxy(settings()).await;
    let returned = database.query(process).await.expect("a process");
    let mut abandoned = None;
    database
        .query(async |connection| {
            abandoned = Some(process(connection).await?);
            std::future::pending::<Result<(), sqlx::Error>>().await
        })
        .await
        .expect_err("the query never ends");

    assert_eq!(abandoned, Some(returned));
    assert_ne!(database.query(process).await.expect("a process"), returned);
}

#[tokio::test]
async fn by_default_a_query_has_5_seconds_and_a_returned_connection_1_second() {
    let (logs, _guard) = Logs::capture();
    let (_test_database, proxy, database) = behind_proxy(DatabaseSettings::default()).await;
    database
        .query(async |connection| {
            let result = answer(connection).await;
            proxy.silence();
            // From here on, the clock jumps ahead as soon as nothing is left to do but wait.
            tokio::time::pause();
            result
        })
        .await
        .expect("the answer from before the silence");

    let start = Instant::now();
    logs.wait_for("did not answer when it was returned").await;
    assert_eq!(start.elapsed().as_secs(), 1);

    let start = Instant::now();
    database.query(answer).await.expect_err("nobody answers");
    assert_eq!(start.elapsed().as_secs(), 5);
}

#[tokio::test]
async fn extreme_settings_do_not_panic() {
    let (_test_database, _proxy, database) = behind_proxy(DatabaseSettings {
        max_connections: 0,
        timeout: Duration::MAX,
        test_timeout: Duration::MAX,
    })
    .await;

    for _ in 0..2 {
        database.query(answer).await.expect("an answer");
    }
}

#[tokio::test]
async fn a_migration_may_take_longer_than_a_query() {
    let test_database = TestDatabase::migrated().await.expect("a test database");
    let database = ferrix_db::connect_with(test_database.url(), settings())
        .await
        .expect("a connection");
    let mut other = PgConnection::connect(test_database.url())
        .await
        .expect("a connection");
    let mut lock = other.begin().await.expect("a transaction");
    sqlx::query("LOCK TABLE _sqlx_migrations")
        .execute(&mut *lock)
        .await
        .expect("a lock");

    let (migrated, ()) = tokio::join!(ferrix_db::migrate(&database), async {
        sleep(2 * settings().timeout).await;
        lock.rollback().await.expect("a rollback");
    });

    migrated.expect("the migration should wait for the lock");
}
