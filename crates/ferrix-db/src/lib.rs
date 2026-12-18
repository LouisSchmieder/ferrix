//! Access to PostgreSQL: connections and migrations.

use sqlx::PgPool;
use sqlx::migrate::{MigrateError, Migrator};

#[cfg(feature = "test-database")]
pub mod test_database;

static MIGRATOR: Migrator = sqlx::migrate!();

/// Connects to the database that `url` points to.
pub async fn connect(url: &str) -> Result<PgPool, sqlx::Error> {
    PgPool::connect(url).await
}

/// Brings the schema up to date.
pub async fn migrate(pool: &PgPool) -> Result<(), MigrateError> {
    MIGRATOR.run(pool).await
}
