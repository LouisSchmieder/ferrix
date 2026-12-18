//! Runs the real `ferrix` binary and talks to it over HTTP.

#![allow(clippy::expect_used, clippy::indexing_slicing, clippy::panic)]

use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::thread;
use std::time::Duration;

use serde_json::Value;

const TIMEOUT: Duration = Duration::from_secs(10);

struct Server {
    process: Child,
    logs: Receiver<Value>,
    address: String,
}

impl Server {
    /// Starts `ferrix` on a free port, which it reports in its start-up log.
    fn start() -> Self {
        let mut process = Command::new(env!("CARGO_BIN_EXE_ferrix"))
            .env("FERRIX_LISTEN_ADDRESS", "127.0.0.1:0")
            .stdout(Stdio::piped())
            .spawn()
            .expect("ferrix should start");

        let stdout = process.stdout.take().expect("stdout is piped");
        let (sender, logs) = channel();
        // Keeps draining stdout so that the server never blocks on a full pipe.
        thread::spawn(move || {
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                let entry = serde_json::from_str(&line).expect("every log line should be JSON");
                let _ = sender.send(entry);
            }
        });

        let mut server = Self {
            process,
            logs,
            address: String::new(),
        };
        let started = server.wait_for_log("listening");
        server.address = started["fields"]["address"]
            .as_str()
            .expect("the start-up log should contain the address")
            .to_owned();
        server
    }

    fn get(&self, path: &str) -> reqwest::blocking::Response {
        reqwest::blocking::get(format!("http://{}{path}", self.address))
            .expect("the server should answer")
    }

    fn wait_for_log(&self, message: &str) -> Value {
        loop {
            let entry = self
                .logs
                .recv_timeout(TIMEOUT)
                .unwrap_or_else(|error| panic!("no log entry {message:?}: {error}"));
            if entry["fields"]["message"] == message {
                return entry;
            }
        }
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}

#[test]
fn health_endpoint_returns_200() {
    let server = Server::start();

    assert_eq!(server.get("/-/health").status(), 200);
}

#[test]
fn requests_are_logged() {
    let server = Server::start();

    server.get("/-/health");

    let entry = server.wait_for_log("finished processing request");
    assert_eq!(entry["fields"]["status"], 200);
    assert_eq!(entry["span"]["method"], "GET");
    assert_eq!(entry["span"]["uri"], "/-/health");
}
