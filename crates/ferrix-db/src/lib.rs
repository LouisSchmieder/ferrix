//! Access to PostgreSQL: connections, migrations, background jobs and events.

use std::str::FromStr;
use std::time::Duration;

use sqlx::migrate::{MigrateError, Migrator};
use sqlx::postgres::PgConnectOptions;
use sqlx::{Connection, PgConnection};
use url::Url;

mod database;
pub mod events;
pub mod jobs;
#[cfg(feature = "test-database")]
pub mod test_database;

pub use database::{Database, DatabaseSettings};

static MIGRATOR: Migrator = sqlx::migrate!();

const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const MINIMUM_VERSION: i32 = 18;

/// The connection parameters that sqlx understands. It would log any other one with its value,
/// which may be a password, and ignore it, which is dangerous for a mistyped `sslmode`.
const URL_PARAMETERS: [&str; 18] = [
    "application_name",
    "dbname",
    "host",
    "hostaddr",
    "options",
    "password",
    "port",
    "ssl-ca",
    "ssl-cert",
    "ssl-key",
    "ssl-mode",
    "ssl-root-cert",
    "sslcert",
    "sslkey",
    "sslmode",
    "sslrootcert",
    "statement-cache-capacity",
    "user",
];

/// Why the database cannot be used. No message contains the password.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("the address of the database is not valid: {0}")]
    Address(sqlx::Error),
    // Without the name: after an unescaped `?` or `&`, it is a part of the password.
    #[error(
        "the address of the database contains an unknown parameter; special characters in the \
         password must be percent-encoded, and the known parameters are {}",
        URL_PARAMETERS.join(", ")
    )]
    UnknownParameter,
    #[error("cannot connect to the database: {0}")]
    Connection(sqlx::Error),
    #[error("cannot connect to the database: no answer within {} seconds", CONNECT_TIMEOUT.as_secs())]
    Timeout,
    #[error("PostgreSQL {found} is too old, Ferrix needs version {MINIMUM_VERSION} or newer")]
    UnsupportedVersion { found: i32 },
    #[error(
        "the database contains migration {0}, which this version of Ferrix does not know; \
         it was probably migrated by a newer Ferrix"
    )]
    UnknownMigration(i64),
    #[error("cannot migrate the database: {0}")]
    Migration(MigrateError),
}

/// Connects to the PostgreSQL that `url` points to and checks its version.
pub async fn connect(url: &str) -> Result<Database, Error> {
    connect_with(url, DatabaseSettings::default()).await
}

/// Like [`connect`], with other settings than the default ones.
pub async fn connect_with(url: &str, settings: DatabaseSettings) -> Result<Database, Error> {
    let options = parse(url)?;
    // A single connection first, because a pool hides the reason while it keeps trying.
    let version = tokio::time::timeout(CONNECT_TIMEOUT, server_version(&options))
        .await
        .map_err(|_| Error::Timeout)?
        .map_err(Error::Connection)?;
    check_version(version)?;
    Ok(Database::new(options, settings))
}

/// Brings the schema up to date. A lock in the database keeps other processes from migrating at
/// the same time. A migration has no time limit, because it can rightly take long.
pub async fn migrate(database: &Database) -> Result<(), Error> {
    let mut lease = database.lease().await.map_err(Error::Connection)?;
    let result = MIGRATOR.run(&mut *lease.connection).await;
    lease.finished = true;
    result.map_err(|error| match error {
        MigrateError::VersionMissing(version) => Error::UnknownMigration(version),
        error => Error::Migration(error),
    })
}

fn parse(url: &str) -> Result<PgConnectOptions, Error> {
    let parsed = Url::parse(url)
        .map_err(|error| Error::Address(sqlx::Error::Configuration(error.into())))?;
    for (name, _) in parsed.query_pairs() {
        // `options[name]=value` passes a single setting.
        let known = URL_PARAMETERS.contains(&&*name) || name.starts_with("options[");
        if !known {
            return Err(Error::UnknownParameter);
        }
    }
    PgConnectOptions::from_str(url).map_err(Error::Address)
}

async fn server_version(options: &PgConnectOptions) -> Result<i32, sqlx::Error> {
    let mut connection = PgConnection::connect_with(options).await?;
    let version =
        sqlx::query_scalar!(r#"SELECT current_setting('server_version_num')::int AS "version!""#)
            .fetch_one(&mut connection)
            .await?;
    connection.close().await?;
    Ok(version)
}

/// `version` is PostgreSQL's `server_version_num`, such as 180007 for 18.7.
fn check_version(version: i32) -> Result<(), Error> {
    let found = version / 10_000;
    if found < MINIMUM_VERSION {
        return Err(Error::UnsupportedVersion { found });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::check_version;

    #[test]
    fn versions_before_18_are_refused() {
        let error = check_version(170_010).expect_err("17.10 is too old");

        assert_eq!(
            error.to_string(),
            "PostgreSQL 17 is too old, Ferrix needs version 18 or newer"
        );
        assert!(check_version(180_000).is_ok());
        assert!(check_version(190_001).is_ok());
    }
}
