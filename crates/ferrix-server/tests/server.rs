//! Runs the real `ferrix` binary and talks to it over HTTP.

#![allow(clippy::expect_used, clippy::indexing_slicing, clippy::panic)]

use std::cell::RefCell;
use std::io::{BufRead, BufReader};
use std::net::TcpListener;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::thread;
use std::time::{Duration, Instant};

use ferrix_db::jobs::{self, Job};
use ferrix_db::test_database::{TestDatabase, TestDatabaseError};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::{Connection, PgConnection};
use tokio::runtime::Runtime;

const TIMEOUT: Duration = Duration::from_secs(10);

struct Server {
    process: Child,
    logs: Receiver<Value>,
    /// Entries that were read while waiting for another one.
    skipped: RefCell<Vec<Value>>,
    address: String,
}

impl Server {
    /// Starts `ferrix` on a free port, which it reports in its start-up log.
    fn start(database: &TestDatabase) -> Self {
        let mut process = ferrix()
            .env("FERRIX_DATABASE_URL", database.url())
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
            skipped: RefCell::default(),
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
        let mut skipped = self.skipped.borrow_mut();
        if let Some(index) = skipped
            .iter()
            .position(|entry| entry["fields"]["message"] == message)
        {
            return skipped.remove(index);
        }
        loop {
            let entry = self
                .logs
                .recv_timeout(TIMEOUT)
                .unwrap_or_else(|error| panic!("no log entry {message:?}: {error}"));
            if entry["fields"]["message"] == message {
                return entry;
            }
            skipped.push(entry);
        }
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}

fn ferrix() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_ferrix"));
    command
        .env("FERRIX_LISTEN_ADDRESS", "127.0.0.1:0")
        .env_remove("FERRIX_DATABASE_URL");
    command
}

fn block_on<F: Future>(future: F) -> F::Output {
    Runtime::new()
        .expect("the runtime should start")
        .block_on(future)
}

fn database(
    created: impl Future<Output = Result<TestDatabase, TestDatabaseError>>,
) -> TestDatabase {
    block_on(created).expect("a test database")
}

fn execute(database: &TestDatabase, statement: &'static str) {
    block_on(async {
        let mut connection = PgConnection::connect(database.url()).await?;
        sqlx::query(statement).execute(&mut connection).await
    })
    .expect("the statement should succeed");
}

/// Runs a `ferrix` that must not start. Returns its only error, after checking that the
/// password `secret` appears nowhere in the output.
fn failed_start(command: &mut Command) -> String {
    let mut process = command
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("ferrix should run");
    let deadline = Instant::now() + TIMEOUT;
    while process.try_wait().expect("a process status").is_none() {
        if Instant::now() > deadline {
            let _ = process.kill();
            let _ = process.wait();
            panic!("ferrix should have exited");
        }
        thread::sleep(Duration::from_millis(10));
    }

    let output = process.wait_with_output().expect("the output of ferrix");
    let stdout = String::from_utf8(output.stdout).expect("UTF-8");
    let stderr = String::from_utf8(output.stderr).expect("UTF-8");
    assert!(!output.status.success());
    assert!(
        !format!("{stdout}{stderr}").contains("secret"),
        "{stdout}{stderr}"
    );
    assert_eq!(stderr, "");

    let entries: Vec<Value> = stdout
        .lines()
        .map(|line| serde_json::from_str(line).expect("every log line should be JSON"))
        .collect();
    let errors: Vec<&Value> = entries
        .iter()
        .filter(|entry| entry["level"] == "ERROR")
        .collect();
    let [entry] = errors.as_slice() else {
        panic!("expected exactly one error: {stdout}");
    };
    entry["fields"]["message"]
        .as_str()
        .expect("a message")
        .to_owned()
}

#[test]
fn an_empty_database_is_migrated_before_the_server_listens() {
    let database = database(TestDatabase::empty());

    let server = Server::start(&database);

    let migrated: bool = block_on(async {
        let mut connection = PgConnection::connect(database.url()).await?;
        sqlx::query_scalar("SELECT to_regclass('_sqlx_migrations') IS NOT NULL")
            .fetch_one(&mut connection)
            .await
    })
    .expect("the database should be readable");
    assert!(migrated);
    assert_eq!(server.get("/-/health").status(), 200);
}

#[test]
fn a_second_start_on_the_same_database_works() {
    let database = database(TestDatabase::empty());
    drop(Server::start(&database));

    let server = Server::start(&database);

    assert_eq!(server.get("/-/health").status(), 200);
}

#[test]
fn a_missing_database_setting_stops_the_start() {
    let message = failed_start(&mut ferrix());

    assert!(message.contains("FERRIX_DATABASE_URL"), "{message}");
}

#[test]
fn an_unreachable_database_stops_the_start() {
    // Binding finds a free port; releasing it leaves nothing listening there.
    let port = TcpListener::bind("127.0.0.1:0")
        .and_then(|listener| listener.local_addr())
        .expect("a free port")
        .port();

    let message = failed_start(ferrix().env(
        "FERRIX_DATABASE_URL",
        format!("postgres://ferrix:secret@127.0.0.1:{port}/ferrix"),
    ));

    assert!(
        message.contains("cannot connect to the database"),
        "{message}"
    );
    assert!(message.contains("refused"), "{message}");
}

#[test]
fn an_unknown_connection_parameter_stops_the_start_without_revealing_the_password() {
    // `failed_start` checks that `secret` does not appear. In all but the first address, it is a
    // part of the password that follows a character that should have been escaped.
    for address in [
        "postgres://ferrix@127.0.0.1/ferrix?sslpassword=secret",
        "postgres://ferrix:12?secret@127.0.0.1:5432/ferrix",
        "postgres://ferrix:p@ss?secret@127.0.0.1:5432/ferrix",
        "postgres://ferrix@127.0.0.1/ferrix?password=a&secret",
    ] {
        let message = failed_start(ferrix().env("FERRIX_DATABASE_URL", address));

        assert!(message.contains("unknown parameter"), "{message}");
        assert!(message.contains("percent-encoded"), "{message}");
    }
}

#[test]
fn a_database_from_a_newer_ferrix_stops_the_start() {
    let database = database(TestDatabase::migrated());
    execute(
        &database,
        "INSERT INTO _sqlx_migrations (version, description, success, checksum, execution_time)
         VALUES (99991231235959, 'from the future', true, '', 0)",
    );

    let message = failed_start(ferrix().env("FERRIX_DATABASE_URL", database.url()));

    assert!(message.contains("99991231235959"), "{message}");
    assert!(message.contains("newer"), "{message}");
}

#[test]
fn a_failed_migration_stops_the_start_and_is_named() {
    let database = database(TestDatabase::empty());
    // Collides with the first migration.
    execute(&database, "CREATE TABLE jobs (id int)");

    let message = failed_start(ferrix().env("FERRIX_DATABASE_URL", database.url()));

    assert!(message.contains("migration 1:"), "{message}");
    assert!(message.contains("already exists"), "{message}");
}

#[test]
fn a_changed_migration_stops_the_start() {
    let database = database(TestDatabase::migrated());
    execute(
        &database,
        "UPDATE _sqlx_migrations SET checksum = 'other' WHERE version = 1",
    );

    let message = failed_start(ferrix().env("FERRIX_DATABASE_URL", database.url()));

    assert!(message.contains("migration 1 "), "{message}");
    assert!(message.contains("modified"), "{message}");
}

#[derive(Serialize, Deserialize)]
struct Unknown;

impl Job for Unknown {
    const KIND: &'static str = "unknown";
}

#[test]
fn waiting_jobs_without_a_handler_are_logged_at_the_start() {
    let database = database(TestDatabase::migrated());
    block_on(async {
        let mut connection = PgConnection::connect(database.url()).await?;
        let mut transaction = connection.begin().await?;
        jobs::create(&mut transaction, &Unknown).await?;
        transaction.commit().await
    })
    .expect("a job");

    let server = Server::start(&database);

    let entry = server.wait_for_log("jobs are waiting, but there is no handler for their kind");
    assert_eq!(entry["level"], "WARN");
    assert_eq!(entry["fields"]["kind"], "unknown");
    assert_eq!(entry["fields"]["count"], 1);
}

#[test]
fn health_endpoint_returns_200() {
    let database = database(TestDatabase::empty());
    let server = Server::start(&database);

    assert_eq!(server.get("/-/health").status(), 200);
}

#[test]
fn requests_are_logged() {
    let database = database(TestDatabase::empty());
    let server = Server::start(&database);

    server.get("/-/health");

    let entry = server.wait_for_log("finished processing request");
    assert_eq!(entry["fields"]["status"], 200);
    assert_eq!(entry["span"]["method"], "GET");
    assert_eq!(entry["span"]["uri"], "/-/health");
}

/// The paths of the WASM, JavaScript and CSS that the start page refers to.
fn asset_paths(page: &str) -> Vec<String> {
    page.split('"')
        .filter(|part| part.starts_with("/-/assets/"))
        .map(str::to_owned)
        .collect()
}

#[test]
fn the_start_page_shows_the_product_name_and_loads_an_island() {
    let database = database(TestDatabase::empty());
    let server = Server::start(&database);

    let response = server.get("/");

    assert_eq!(response.status(), 200);
    assert_eq!(
        response.headers()["content-type"],
        "text/html; charset=utf-8"
    );
    let page = response.text().expect("a page");
    assert!(page.contains(">Ferrix</h1>"), "{page}");
    assert!(page.contains("<title>Ferrix</title>"), "{page}");
    assert!(page.contains("<leptos-island"), "{page}");
    // The script that starts the islands, which Leptos only sends if asked to.
    assert!(page.contains("hydrateIslands"), "{page}");
    let assets = asset_paths(&page);
    for extension in ["js", "wasm", "css"] {
        // The names that cargo-leptos gives the files; release builds add a hash.
        #[cfg(debug_assertions)]
        assert!(
            assets.contains(&format!("/-/assets/ferrix.{extension}")),
            "{page}"
        );
        #[cfg(not(debug_assertions))]
        assert!(
            assets.iter().any(|path| path.ends_with(extension)),
            "{page}"
        );
    }
}

#[test]
fn the_start_page_has_header_breadcrumb_and_the_switcher_of_theme_and_mode() {
    let database = database(TestDatabase::empty());
    let server = Server::start(&database);

    let page = server.get("/").text().expect("a page");

    assert!(page.contains("<header"), "{page}");
    assert!(page.contains("<nav aria-label=\"Breadcrumb\">"), "{page}");
    assert!(
        page.contains("<a href=\"/\" aria-current=\"page\""),
        "{page}"
    );
    let (_, island) = page
        .split_once("data-component=\"AppearanceSwitcher_")
        .expect("the switcher of theme and mode");
    // Hidden until the island runs, because without JavaScript it would do nothing.
    let (_, switcher) = island
        .split_once("<div")
        .expect("the element of the switcher");
    assert!(switcher.starts_with(" hidden"), "{page}");
    let (_, inside) = switcher
        .split_once('>')
        .expect("the content of the switcher");
    assert!(inside.starts_with("<label"), "{page}");
}

#[test]
fn the_stored_theme_and_mode_are_applied_before_the_stylesheet_loads() {
    let database = database(TestDatabase::empty());
    let server = Server::start(&database);

    let page = server.get("/").text().expect("a page");

    let script = page
        .find("<script>(function(){var root=document.documentElement;")
        .expect("the script that applies theme and mode");
    let stylesheet = page.find("rel=\"stylesheet\"").expect("the stylesheet");
    assert!(script < stylesheet, "{page}");
    assert!(
        page.contains("localStorage.getItem(\"ferrix-theme\")"),
        "{page}"
    );
    // Without JavaScript, nothing selects a theme or a mode.
    assert!(page.contains("<html lang=\"en\">"), "{page}");
}

/// Every text of `en.json`, with its key.
fn english_texts() -> Vec<(String, String)> {
    fn collect(prefix: &str, value: &Value, texts: &mut Vec<(String, String)>) {
        match value {
            Value::String(text) => texts.push((prefix.to_owned(), text.clone())),
            Value::Object(entries) => {
                for (key, value) in entries {
                    collect(&format!("{prefix}.{key}"), value, texts);
                }
            }
            _ => panic!("unexpected value at {prefix}"),
        }
    }
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../ferrix-web/locales/en.json");
    let english: Value =
        serde_json::from_str(&std::fs::read_to_string(path).expect("en.json")).expect("JSON");
    let mut texts = Vec::new();
    for (key, value) in english.as_object().expect("an object") {
        collect(key, value, &mut texts);
    }
    texts
}

/// Also covers attributes and the texts that islands get as props.
#[cfg(debug_assertions)]
#[test]
fn the_start_page_shows_no_english_text_in_the_pseudo_language() {
    let database = database(TestDatabase::empty());
    let server = Server::start(&database);

    let english = start_page_in(&server, "en");
    let pseudo = start_page_in(&server, "en-XA");

    for (key, text) in english_texts() {
        // As text, as an attribute and in the props of an island.
        let shown = [
            format!(">{text}<"),
            format!("=\"{text}\""),
            format!("&quot;{text}&quot;"),
        ];
        // Proves that the search finds the text where the page shows it.
        assert!(
            shown.iter().any(|shown| english.contains(shown)),
            "{key} is not on the start page: {english}"
        );
        assert!(
            !shown.iter().any(|shown| pseudo.contains(shown)),
            "{key} is hard-coded: {pseudo}"
        );
    }
}

/// The start page as the server renders it for the header `Accept-Language`.
fn start_page_in(server: &Server, accept_language: &str) -> String {
    reqwest::blocking::Client::new()
        .get(format!("http://{}/", server.address))
        .header("accept-language", accept_language)
        .send()
        .expect("the server should answer")
        .text()
        .expect("a page")
}

#[test]
fn the_pseudo_language_exists_only_in_development_builds() {
    let database = database(TestDatabase::empty());
    let server = Server::start(&database);

    // An unknown language first, and English before the pseudo-language but with less weight.
    let page = start_page_in(&server, "de, en;q=0.1, en-XA;q=0.5");

    if cfg!(debug_assertions) {
        assert!(page.contains("<html lang=\"en-XA\">"), "{page}");
        assert!(page.contains(">[Ƒéŕŕîẋ···]</h1>"), "{page}");
    } else {
        assert!(page.contains("<html lang=\"en\">"), "{page}");
        assert!(page.contains(">Ferrix</h1>"), "{page}");
    }
}

#[test]
fn an_unknown_language_gets_english() {
    let database = database(TestDatabase::empty());
    let server = Server::start(&database);

    let page = start_page_in(&server, "de-DE, de;q=0.9");

    assert!(page.contains("<html lang=\"en\">"), "{page}");
    assert!(page.contains(">Ferrix</h1>"), "{page}");
}

/// Holds with and without built assets, because the file never exists.
#[cfg(debug_assertions)]
#[test]
fn a_development_build_does_not_let_browsers_keep_assets() {
    let database = database(TestDatabase::empty());
    let server = Server::start(&database);

    let response = server.get("/-/assets/missing.js");

    assert_eq!(response.status(), 404);
    assert_eq!(response.headers()["cache-control"], "no-cache");
}

/// Release builds contain the assets, so this needs `cargo nextest run --release`.
#[cfg(not(debug_assertions))]
#[test]
fn a_release_build_serves_every_asset_of_the_start_page_compressed() {
    let database = database(TestDatabase::empty());
    let server = Server::start(&database);
    let assets = asset_paths(&server.get("/").text().expect("a page"));
    assert!(!assets.is_empty());

    for path in assets {
        let (_, extension) = path.rsplit_once('.').expect("an extension");
        let content_type = match extension {
            "css" => "text/css; charset=utf-8",
            "js" => "text/javascript; charset=utf-8",
            "wasm" => "application/wasm",
            _ => panic!("unexpected asset {path}"),
        };
        for (encoding, suffix) in [("br", ".br"), ("gzip", ".gz"), ("identity", "")] {
            let response = reqwest::blocking::Client::new()
                .get(format!("http://{}{path}", server.address))
                .header("accept-encoding", encoding)
                .send()
                .expect("the server should answer");

            assert_eq!(response.status(), 200, "{path}");
            let headers = response.headers();
            let sent = headers
                .get("content-encoding")
                .map_or("identity", |value| value.to_str().expect("text"));
            assert_eq!(sent, encoding, "{path}");
            assert_eq!(headers["content-type"], content_type);
            assert_eq!(
                headers["cache-control"],
                "public, max-age=31536000, immutable"
            );
            let built = std::fs::read(format!(
                "{}/../../target/site/pkg/ferrix.{extension}{suffix}",
                env!("CARGO_MANIFEST_DIR")
            ))
            .expect("the built asset");
            assert!(
                response.bytes().expect("an asset") == built,
                "{path} as {encoding}"
            );
        }
    }
}
