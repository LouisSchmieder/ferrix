//! The helper that gives each database test a fresh database, against real PostgreSQL.

#![allow(clippy::expect_used, clippy::panic)]

use std::net::TcpListener;
use std::time::Duration;

use ferrix_db::test_database::TestDatabase;
use sqlx::{Connection, PgConnection};
use tokio::time::{sleep, timeout};

async fn connect(url: &str) -> PgConnection {
    PgConnection::connect(url)
        .await
        .expect("the test database should accept connections")
}

/// The removal may take a moment longer than the test that used the database.
async fn assert_removed(url: &str) {
    const UNKNOWN_DATABASE: &str = "3D000";

    timeout(Duration::from_secs(10), async {
        loop {
            if let Err(error) = PgConnection::connect(url).await {
                let code = error.as_database_error().and_then(|error| error.code());
                if code.as_deref() == Some(UNKNOWN_DATABASE) {
                    return;
                }
            }
            sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("the test database should be gone");
}

async fn has_migration_history(url: &str) -> bool {
    sqlx::query_scalar("SELECT to_regclass('_sqlx_migrations') IS NOT NULL")
        .fetch_one(&mut connect(url).await)
        .await
        .expect("the catalogue should be readable")
}

#[tokio::test]
async fn databases_do_not_affect_each_other() {
    let (first, second) = tokio::join!(TestDatabase::empty(), TestDatabase::empty());
    let first = first.expect("first database");
    let second = second.expect("second database");

    // The same table in both would collide in a shared database.
    for database in [&first, &second] {
        sqlx::query("CREATE TABLE example (id int)")
            .execute(&mut connect(database.url()).await)
            .await
            .expect("the table should not exist yet");
    }
}

#[tokio::test]
async fn a_database_is_empty_or_migrated() {
    let empty = TestDatabase::empty().await.expect("empty database");
    let migrated = TestDatabase::migrated().await.expect("migrated database");

    assert!(!has_migration_history(empty.url()).await);
    assert!(has_migration_history(migrated.url()).await);
}

#[tokio::test]
async fn a_database_is_removed_after_the_test_despite_open_connections() {
    let database = TestDatabase::empty().await.expect("database");
    let url = database.url().to_owned();
    let _open = connect(&url).await;

    drop(database);

    assert_removed(&url).await;
}

#[tokio::test]
async fn a_database_is_removed_when_the_test_fails() {
    let database = TestDatabase::empty().await.expect("database");
    let url = database.url().to_owned();

    let test = tokio::spawn(async move {
        let _database = database;
        panic!("this test fails on purpose");
    });

    assert!(test.await.expect_err("the test should panic").is_panic());
    assert_removed(&url).await;
}

#[tokio::test]
async fn without_postgresql_the_error_says_how_to_start_it() {
    // Binding finds a free port; releasing it leaves nothing listening there.
    let port = TcpListener::bind("127.0.0.1:0")
        .and_then(|listener| listener.local_addr())
        .expect("a free port")
        .port();

    let error =
        TestDatabase::empty_on(&format!("postgres://ferrix:secret@127.0.0.1:{port}/ferrix"))
            .await
            .err()
            .expect("nothing listens on this port");

    // A failing test prints the `Debug` form.
    for message in [error.to_string(), format!("{error:?}")] {
        assert!(
            message.contains("docker compose up --detach --wait"),
            "{message}"
        );
        assert!(!message.contains("secret"), "{message}");
    }
}
