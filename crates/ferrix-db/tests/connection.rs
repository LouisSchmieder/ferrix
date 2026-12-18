//! Connecting to PostgreSQL.

#![allow(clippy::expect_used)]

use std::net::TcpListener;

use tokio::time::Instant;

// With paused time, the clock jumps ahead as soon as nothing is left to do but wait.
#[tokio::test(start_paused = true)]
async fn the_connection_attempt_ends_after_10_seconds() {
    // Accepts connections but never answers.
    let silent = TcpListener::bind("127.0.0.1:0").expect("a free port");
    let address = silent.local_addr().expect("the address");
    let start = Instant::now();

    let error = ferrix_db::connect(&format!("postgres://ferrix:secret@{address}/ferrix"))
        .await
        .expect_err("nobody answers");

    assert_eq!(start.elapsed().as_secs(), 10);
    assert_eq!(
        error.to_string(),
        "cannot connect to the database: no answer within 10 seconds"
    );
}
