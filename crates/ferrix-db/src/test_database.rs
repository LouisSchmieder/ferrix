//! A fresh database for each test.
//!
//! Errors are returned instead of panicking, and their `Debug` form is as readable as their
//! `Display` form, because that is what a failing test prints.

use std::env::{self, VarError};
use std::error::Error;
use std::fmt::{self, Debug, Display, Formatter};
use std::io::{self, Write};
use std::str::FromStr;
use std::thread;

use sqlx::postgres::PgConnectOptions;
use sqlx::{AssertSqlSafe, Connection, PgConnection};
use url::Url;

const URL_VARIABLE: &str = "FERRIX_TEST_DATABASE_URL";
/// The database from `compose.yaml`.
const DEFAULT_URL: &str = "postgres://ferrix:ferrix@127.0.0.1:5432/ferrix";

/// A database of its own for one test, removed when the value is dropped, also by a panic.
pub struct TestDatabase {
    server: PgConnectOptions,
    name: String,
    url: String,
}

impl TestDatabase {
    /// Creates a database without any tables.
    pub async fn empty() -> Result<Self, TestDatabaseError> {
        let server_url = match env::var(URL_VARIABLE) {
            Ok(url) => url,
            Err(VarError::NotPresent) => DEFAULT_URL.to_owned(),
            Err(error) => return Err(TestDatabaseError::Setting(error)),
        };
        Self::empty_on(&server_url).await
    }

    /// Creates a database with the current schema.
    pub async fn migrated() -> Result<Self, TestDatabaseError> {
        let database = Self::empty().await?;
        let pool = crate::connect(&database.url).await?;
        let migrated = crate::migrate(&pool).await;
        pool.close().await;
        migrated.map_err(sqlx::Error::from)?;
        Ok(database)
    }

    /// Creates a database without any tables on the PostgreSQL that `server_url` points to.
    pub async fn empty_on(server_url: &str) -> Result<Self, TestDatabaseError> {
        let server =
            PgConnectOptions::from_str(server_url).map_err(TestDatabaseError::Unavailable)?;
        let mut url = Url::parse(server_url).map_err(|error| {
            TestDatabaseError::Unavailable(sqlx::Error::Configuration(error.into()))
        })?;
        // A single connection, because a pool keeps trying while nothing listens on the port.
        let mut connection = PgConnection::connect_with(&server)
            .await
            .map_err(TestDatabaseError::Unavailable)?;

        let name: String = sqlx::query_scalar(
            "SELECT 'ferrix_test_' || replace(gen_random_uuid()::text, '-', '')",
        )
        .fetch_one(&mut connection)
        .await?;
        // The last `dbname` wins over earlier ones and over the path.
        url.query_pairs_mut().append_pair("dbname", &name);
        // Nobody can connect to `template0`, so parallel tests never block each other.
        sqlx::raw_sql(AssertSqlSafe(format!(
            "CREATE DATABASE {name} TEMPLATE template0"
        )))
        .execute(&mut connection)
        .await?;

        let database = Self {
            server,
            name,
            url: url.into(),
        };
        connection.close().await?;
        Ok(database)
    }

    /// The address of this database, including the password.
    pub fn url(&self) -> &str {
        &self.url
    }
}

impl Drop for TestDatabase {
    fn drop(&mut self) {
        let server = self.server.clone();
        let statement = format!("DROP DATABASE IF EXISTS {} WITH (FORCE)", self.name);
        // `drop` cannot wait for a future, and the runtime of the test must not be blocked by a
        // second one, so the clean-up gets its own thread.
        let removed = thread::Builder::new()
            .spawn(move || remove(&server, statement))
            .map_err(|error| error.to_string())
            .and_then(|thread| match thread.join() {
                Ok(result) => result.map_err(|error| error.to_string()),
                Err(_) => Err("the clean-up panicked".to_owned()),
            });
        if let Err(error) = removed {
            let _ = writeln!(
                io::stderr(),
                "cannot remove test database {}: {error}",
                self.name
            );
        }
    }
}

fn remove(server: &PgConnectOptions, statement: String) -> Result<(), sqlx::Error> {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?
        .block_on(async {
            let mut connection = PgConnection::connect_with(server).await?;
            sqlx::raw_sql(AssertSqlSafe(statement))
                .execute(&mut connection)
                .await?;
            connection.close().await
        })
}

/// Why a test got no database.
pub enum TestDatabaseError {
    /// The environment variable with the address cannot be read.
    Setting(VarError),
    /// PostgreSQL does not accept the connection.
    Unavailable(sqlx::Error),
    /// The database could not be created or migrated.
    Preparation(sqlx::Error),
}

impl Display for TestDatabaseError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Setting(error) => write!(formatter, "{URL_VARIABLE}: {error}"),
            Self::Unavailable(error) => write!(
                formatter,
                "cannot connect to PostgreSQL: {error}\n\
                 Start it in the root of the repository with:\n\n    \
                 docker compose up --detach --wait\n\n\
                 To use another PostgreSQL, set {URL_VARIABLE}."
            ),
            Self::Preparation(error) => {
                write!(formatter, "cannot prepare a test database: {error}")
            }
        }
    }
}

impl Debug for TestDatabaseError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        Display::fmt(self, formatter)
    }
}

impl Error for TestDatabaseError {}

impl From<sqlx::Error> for TestDatabaseError {
    fn from(error: sqlx::Error) -> Self {
        Self::Preparation(error)
    }
}
