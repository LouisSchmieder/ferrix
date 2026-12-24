//! Runs the real `ferrix` binary and talks to it over HTTP.

#![allow(clippy::expect_used, clippy::indexing_slicing, clippy::panic)]

use std::cell::RefCell;
use std::io::{BufRead, BufReader};
use std::net::TcpListener;
use std::process::{Child, Command, Output, Stdio};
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
        .env_remove("FERRIX_DATABASE_URL")
        .env_remove("FERRIX_PUBLIC_URL");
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

    // The start page contains no field with a copy button; the component has a test of its own.
    let texts = english_texts()
        .into_iter()
        .filter(|(key, _)| !key.starts_with("invitation.") && !key.starts_with("copy_field."));
    assert_translated(texts, &english, &pseudo);
}

/// Checks that `english` shows each of the texts, and `pseudo`, the same in the pseudo-language, none.
#[cfg(debug_assertions)]
fn assert_translated(
    texts: impl IntoIterator<Item = (String, String)>,
    english: &str,
    pseudo: &str,
) {
    for (key, text) in texts {
        // As text, as an attribute and in the props of an island.
        let shown = [
            format!(">{text}<"),
            format!("=\"{text}\""),
            format!("&quot;{text}&quot;"),
        ];
        // Proves that the search finds the text where the page shows it.
        assert!(
            shown.iter().any(|shown| english.contains(shown)),
            "{key} is not on the page: {english}"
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

const PASSWORD: &str = "correct horse battery";

/// Runs `ferrix admin invite` with `arguments`.
fn invite(database_url: &str, arguments: &[&str]) -> Output {
    ferrix()
        .env("FERRIX_DATABASE_URL", database_url)
        .args(["admin", "invite"])
        .args(arguments)
        .output()
        .expect("ferrix should run")
}

/// The path of a new invitation, `/-/invitation/` and its token.
fn invitation(database: &TestDatabase) -> String {
    let output = invite(database.url(), &[]);
    let link = String::from_utf8(output.stdout).expect("UTF-8");
    link.trim()
        .strip_prefix("http://localhost:3000")
        .unwrap_or_else(|| panic!("no link: {link}{:?}", output.stderr))
        .to_owned()
}

/// The form as a browser sends it.
fn form() -> [(&'static str, &'static str); 5] {
    [
        ("username", "ada"),
        ("display_name", "Ada Lovelace"),
        ("email", "ada@example.com"),
        ("password", PASSWORD),
        ("password_repeated", PASSWORD),
    ]
}

/// The form with other values for the named fields.
fn form_with(changes: &[(&'static str, &'static str)]) -> [(&'static str, &'static str); 5] {
    form().map(|(name, value)| {
        let change = changes.iter().find(|(changed, _)| *changed == name);
        (name, change.map_or(value, |(_, value)| value))
    })
}

impl Server {
    fn post(
        &self,
        path: &str,
        language: &str,
        fields: &[(&str, &str)],
    ) -> reqwest::blocking::Response {
        reqwest::blocking::Client::new()
            .post(format!("http://{}{path}", self.address))
            .header("accept-language", language)
            .form(fields)
            .send()
            .expect("the server should answer")
    }
}

fn count(database: &TestDatabase, statement: &'static str) -> i64 {
    block_on(async {
        let mut connection = PgConnection::connect(database.url()).await?;
        sqlx::query_scalar(statement)
            .fetch_one(&mut connection)
            .await
    })
    .expect("a number")
}

#[test]
fn an_invitation_from_the_command_line_creates_an_instance_admin_once() {
    let database = database(TestDatabase::empty());
    let server = Server::start(&database);
    let path = invitation(&database);

    let page = server.get(&path);
    assert_eq!(page.status(), 200);
    let page = page.text().expect("a page");
    assert!(page.contains(">Create your account</h1>"), "{page}");
    assert!(page.contains("<form method=\"post\""), "{page}");
    // Password managers then offer a new password.
    assert_eq!(
        page.matches("autocomplete=\"new-password\"").count(),
        2,
        "{page}"
    );

    let accepted = server.post(&path, "en", &form());
    assert_eq!(accepted.status(), 200);
    let accepted = accepted.text().expect("a page");
    assert!(
        accepted.contains(">Your account is ready</h1>"),
        "{accepted}"
    );
    assert!(
        accepted.contains(">Your username is ada.</p>"),
        "{accepted}"
    );
    let admins = "SELECT count(*) FROM users WHERE username = 'ada' AND is_instance_admin";
    assert_eq!(count(&database, admins), 1);

    assert_eq!(server.get(&path).status(), 404);
    let second = form_with(&[("username", "grace"), ("email", "grace@example.com")]);
    assert_eq!(server.post(&path, "en", &second).status(), 404);
    assert_eq!(count(&database, "SELECT count(*) FROM users"), 1);
}

#[test]
fn without_a_valid_link_every_answer_is_the_same_and_nobody_joins() {
    let database = database(TestDatabase::empty());
    let server = Server::start(&database);
    let used = invitation(&database);
    assert_eq!(server.post(&used, "en", &form()).status(), 200);
    let revoked = invitation(&database);
    execute(
        &database,
        "UPDATE invitations SET revoked_at = now() WHERE used_at IS NULL",
    );
    let expired = invitation(&database);
    execute(
        &database,
        "UPDATE invitations SET expires_at = now() - interval '1 minute'
         WHERE used_at IS NULL AND revoked_at IS NULL",
    );

    let unknown = server.get("/-/invitation/unknown");
    assert_eq!(unknown.status(), 404);
    // Only the content, because the scripts around it have a different nonce in each answer.
    let content = |answer: reqwest::blocking::Response| {
        let page = answer.text().expect("a page");
        let (_, main) = page.split_once("<main").expect("the content");
        let (main, _) = main.split_once("</main>").expect("the end of the content");
        main.to_owned()
    };
    let expected = content(unknown);
    assert!(
        expected.contains(">This invitation is not valid</h1>"),
        "{expected}"
    );
    assert!(!expected.contains("<form"), "{expected}");

    let grace = form_with(&[("username", "grace"), ("email", "grace@example.com")]);
    let large = "a".repeat(16 * 1024);
    for path in [
        &*used,
        &*revoked,
        &*expired,
        "/-/invitation/unknown",
        "/-/invitation/%FF",
    ] {
        // Also with values that a valid link would reject.
        for answer in [
            server.get(path),
            server.post(path, "en", &grace),
            server.post(path, "en", &form()),
            server.post(path, "en", &[]),
            // Would name the taken values, or say that the form is too large.
            server.post(path, "en", &form_with(&[("password_repeated", "other")])),
            server.post(path, "en", &[("display_name", &large)]),
        ] {
            assert_eq!(answer.status(), 404, "{path}");
            assert_eq!(content(answer), expected, "{path}");
        }
    }
    assert_eq!(count(&database, "SELECT count(*) FROM users"), 1);
}

#[test]
fn a_rejected_form_keeps_everything_but_the_passwords_and_can_be_corrected() {
    let database = database(TestDatabase::empty());
    let server = Server::start(&database);
    let path = invitation(&database);

    let rejected = server.post(
        &path,
        "en",
        &form_with(&[
            ("username", "not valid"),
            ("password_repeated", "another long password"),
        ]),
    );

    assert_eq!(rejected.status(), 422);
    let page = rejected.text().expect("a page");
    assert!(page.contains("Your account was not created"), "{page}");
    assert!(page.contains("value=\"not valid\""), "{page}");
    assert!(page.contains("value=\"Ada Lovelace\""), "{page}");
    assert!(page.contains("value=\"ada@example.com\""), "{page}");
    // Both problems at once, each at its field.
    assert!(page.contains("id=\"username-error\""), "{page}");
    assert!(page.contains("id=\"password-repeated-error\""), "{page}");
    assert!(!page.contains(PASSWORD), "{page}");
    assert!(!page.contains("another long password"), "{page}");
    assert_eq!(count(&database, "SELECT count(*) FROM users"), 0);

    assert_eq!(server.post(&path, "en", &form()).status(), 200);
    assert_eq!(count(&database, "SELECT count(*) FROM users"), 1);
}

#[test]
fn a_form_that_is_too_large_is_refused() {
    let database = database(TestDatabase::empty());
    let server = Server::start(&database);
    let path = invitation(&database);
    let large = "a".repeat(16 * 1024);

    let refused = server.post(&path, "en", &[("display_name", &large)]);

    assert_eq!(refused.status(), 413);
    let page = refused.text().expect("a page");
    assert!(
        page.contains(">Ferrix cannot read this form</h1>"),
        "{page}"
    );
}

#[test]
fn the_token_of_an_invitation_stays_out_of_the_log_the_page_and_the_referer() {
    let database = database(TestDatabase::empty());
    let server = Server::start(&database);
    let path = invitation(&database);
    let (_, token) = path.rsplit_once('/').expect("a token");

    let responses = [
        server.get(&path),
        server.post(&path, "en", &form_with(&[("username", "")])),
        server.get(&format!("{path}/")),
        server.get(&format!("/{path}?a=b")),
        server.post(&path, "en", &form()),
        server.get(&path),
    ];

    let answers = responses.len();
    for (index, response) in responses.into_iter().enumerate() {
        // The two addresses that only resemble the link belong to no route.
        if !matches!(index, 2 | 3) {
            assert_eq!(response.headers()["referrer-policy"], "no-referrer");
            assert_eq!(response.headers()["cache-control"], "no-store");
        }
        let page = response.text().expect("a page");
        assert!(!page.contains(token), "{page}");
    }
    for _ in 0..answers {
        let entry = server.wait_for_log("finished processing request");
        assert_eq!(entry["span"]["uri"], "/-/invitation/{token}");
    }
    for entry in server.skipped.borrow().iter() {
        assert!(!entry.to_string().contains(token), "{entry}");
    }
}

#[test]
fn an_outage_of_the_database_is_logged_and_shown_without_the_form() {
    let database = database(TestDatabase::empty());
    let server = Server::start(&database);
    let path = invitation(&database);
    execute(&database, "ALTER TABLE invitations RENAME TO moved");

    let answer = server.get(&path);

    assert_eq!(answer.status(), 503);
    let page = answer.text().expect("a page");
    assert!(
        page.contains(">Ferrix cannot answer at the moment</h1>"),
        "{page}"
    );
    assert!(!page.contains("<form"), "{page}");
    let entry = server.wait_for_log("cannot answer a request for an invitation");
    assert_eq!(entry["level"], "ERROR");
}

#[cfg(debug_assertions)]
#[test]
fn the_pages_of_an_invitation_show_no_english_text_in_the_pseudo_language() {
    let database = database(TestDatabase::empty());
    let server = Server::start(&database);
    let first = invitation(&database);
    assert_eq!(server.post(&first, "en", &form()).status(), 200);
    let long_name = "a".repeat(101);
    let long_password = "a".repeat(129);
    let too_large = "a".repeat(16 * 1024);

    let pages_in = |language: &str| {
        let path = invitation(&database);
        let post =
            |fields: &[(&str, &str)]| server.post(&path, language, fields).text().expect("a page");
        let mut pages = vec![
            post(&[]),
            post(&form()),
            post(&form_with(&[
                ("username", "-"),
                ("display_name", "a\u{1}b"),
                ("email", "ada"),
                ("password", "short"),
            ])),
            post(&form_with(&[("password", "passwordpassword")])),
            post(&form_with(&[
                ("username", "ada.lovelace"),
                ("password", "ada.lovelace123"),
            ])),
            post(&[("display_name", &long_name), ("password", &long_password)]),
            post(&[]),
        ];
        pages.push(post(&[("display_name", &too_large)]));
        // Someone else for each language, because the invitation creates a user.
        let (username, email) = match language {
            "en" => ("grace", "grace@example.com"),
            _ => ("edsger", "edsger@example.com"),
        };
        pages.push(post(&form_with(&[
            ("username", username),
            ("email", email),
        ])));
        pages.push(post(&form()));
        pages.join("\n")
    };
    let mut english = pages_in("en");
    let mut pseudo = pages_in("en-XA");
    execute(&database, "ALTER TABLE invitations RENAME TO moved");
    english += &server.post(&first, "en", &[]).text().expect("a page");
    pseudo += &server.post(&first, "en-XA", &[]).text().expect("a page");

    let texts = english_texts()
        .into_iter()
        .filter(|(key, _)| key.starts_with("invitation."))
        // Shown only while many people join at the same moment, and tested in `ferrix-web`.
        .filter(|(key, _)| key != "invitation.busy_text")
        .map(|(key, text)| (key, text.replace("{{ username }}", "grace")));
    assert_translated(texts, &english, &pseudo);
}

#[test]
fn the_link_starts_with_the_public_url_and_works_for_7_days() {
    let database = database(TestDatabase::migrated());

    let output = ferrix()
        .env("FERRIX_DATABASE_URL", database.url())
        .env("FERRIX_PUBLIC_URL", "https://ferrix.example.com/")
        .args(["admin", "invite"])
        .output()
        .expect("ferrix should run");

    let link = String::from_utf8(output.stdout).expect("UTF-8");
    let token = link
        .strip_prefix("https://ferrix.example.com/-/invitation/")
        .unwrap_or_else(|| panic!("{link}"));
    assert_eq!(token.trim_end().len(), 64);
    let week = "SELECT count(*) FROM invitations
        WHERE grants_admin AND expires_at = created_at + interval '7 days'";
    assert_eq!(count(&database, week), 1);
}

#[test]
fn an_invitation_for_more_than_7_days_or_without_an_end_comes_with_a_warning() {
    let database = database(TestDatabase::migrated());

    for (valid_for, warned) in [
        ("90m", false),
        ("12h", false),
        ("7d", false),
        ("1w", false),
        ("8d", true),
        ("never", true),
    ] {
        let output = invite(database.url(), &["--valid-for", valid_for]);

        assert!(output.status.success(), "{valid_for}: {output:?}");
        let messages = String::from_utf8(output.stderr).expect("UTF-8");
        assert_eq!(
            messages.contains("Warning"),
            warned,
            "{valid_for}: {messages}"
        );
        let link = String::from_utf8(output.stdout).expect("UTF-8");
        assert_eq!(link.lines().count(), 1, "{link}");
    }
    let unlimited = "SELECT count(*) FROM invitations WHERE expires_at IS NULL";
    assert_eq!(count(&database, unlimited), 1);
}

#[test]
fn an_invitation_needs_a_duration_with_a_meaning() {
    let database = database(TestDatabase::migrated());

    for valid_for in [
        "0s",
        "soon",
        "-1d",
        "",
        "7",
        "d",
        "7ä",
        "1000w1",
        "99999999999999999999d",
        "400000d",
    ] {
        let output = invite(database.url(), &[&format!("--valid-for={valid_for}")]);

        assert!(!output.status.success(), "{valid_for}");
        assert_eq!(output.stdout, b"", "{valid_for}");
    }
    assert_eq!(count(&database, "SELECT count(*) FROM invitations"), 0);
}

#[test]
fn an_invitation_needs_a_database_that_the_server_has_prepared() {
    let database = database(TestDatabase::empty());

    let output = invite(database.url(), &[]);

    assert!(!output.status.success());
    assert_eq!(output.stdout, b"");
    let messages = String::from_utf8(output.stderr).expect("UTF-8");
    assert!(messages.contains("start the server once"), "{messages}");
}

#[test]
fn a_public_url_with_http_for_another_host_stops_the_start_and_the_command() {
    let database = database(TestDatabase::migrated());
    let insecure = "http://ferrix.example.com";

    let message = failed_start(
        ferrix()
            .env("FERRIX_DATABASE_URL", database.url())
            .env("FERRIX_PUBLIC_URL", insecure),
    );
    assert!(
        message.contains("FERRIX_PUBLIC_URL must start with https://"),
        "{message}"
    );

    let output = ferrix()
        .env("FERRIX_DATABASE_URL", database.url())
        .env("FERRIX_PUBLIC_URL", insecure)
        .args(["admin", "invite"])
        .output()
        .expect("ferrix should run");
    assert!(!output.status.success());
    let messages = String::from_utf8(output.stderr).expect("UTF-8");
    assert!(
        messages.contains("FERRIX_PUBLIC_URL must start with https://"),
        "{messages}"
    );
    assert_eq!(count(&database, "SELECT count(*) FROM invitations"), 0);
}

#[test]
fn a_public_url_with_a_password_stops_the_start_without_revealing_it() {
    // `failed_start` checks that `secret` does not appear.
    let message = failed_start(
        ferrix()
            .env("FERRIX_DATABASE_URL", "postgres://ferrix@127.0.0.1/ferrix")
            .env("FERRIX_PUBLIC_URL", "https://ferrix:secret@example.com"),
    );

    assert!(message.contains("FERRIX_PUBLIC_URL"), "{message}");
}
