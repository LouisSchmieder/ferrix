//! Temporary, to show in CI that a test that hangs fails and is named. Reverted before the merge.

#![allow(clippy::expect_used)]

use ferrix_db::test_database::TestDatabase;

#[tokio::test]
async fn this_test_never_ends() {
    let _database = TestDatabase::empty().await.expect("database");
    std::future::pending::<()>().await;
}
