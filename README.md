# Ferrix

Ferrix is a lightweight, self-hosted Git platform where every pipeline result is visible directly in the merge request. It is written in Rust and made for small teams that host their own code.

> [!WARNING]
> Ferrix is at its very beginning and not usable yet. Everything can still change, and there is no release. It does not accept contributions from outside before v1.0; [CONTRIBUTING.md](CONTRIBUTING.md) says more.

## Status

What exists so far: the server starts, prepares its database, answers a health check and shows a first page with header and breadcrumb, in two themes with light and dark mode; an invitation from the command line creates an instance admin, who cannot sign in yet; a design book shows the first components. Git hosting, signing in and merge requests do not exist yet. The [roadmap](docs/roadmap.md) shows what comes next.

## Build

You need Linux, a C linker such as the one that comes with GCC, and [rustup](https://rustup.rs/), which picks the Rust version from `rust-toolchain.toml`.

```sh
cargo build
```

This builds the server without the WASM, JavaScript and CSS of its pages. [cargo-leptos](https://github.com/leptos-rs/cargo-leptos) builds those. Install it in this version:

```sh
cargo install cargo-leptos@0.3.11 --locked
```

It downloads the matching `wasm-bindgen`, `wasm-opt` and [Tailwind](https://tailwindcss.com/) by itself. A release build contains the assets, so `target/release/ferrix` runs without any further files:

```sh
cargo leptos build --release --precompress
```

Always use this command for a release. Plain `cargo build --release` fails if there are no assets, but otherwise embeds those of the last build without noticing that they are out of date. Islands that changed since then do not work.

## Run

Ferrix needs a PostgreSQL 18 database and creates its tables there by itself. `FERRIX_DATABASE_URL` says where it is and has no default. With Docker and its Compose plugin, this starts a database for development and then Ferrix:

```sh
docker compose up --detach --wait
export FERRIX_DATABASE_URL=postgres://ferrix:ferrix@127.0.0.1:5432/ferrix
cargo leptos build --frontend-only
cargo run
```

The page is then at <http://127.0.0.1:3000/>. `cargo run` reads the assets from `target/site`. After changing an island or the CSS, run `cargo leptos build --frontend-only` again and reload the page. Without assets, the page is shown without styles and its islands do not work.

Connections use TLS if the database offers it, without checking the certificate. For a database on another machine, add `?sslmode=verify-full` to the address. The certificate is then checked against the authorities the system trusts; `&sslrootcert=/path/to/ca.pem` adds one of your own. Other modes than `verify-ca` and `verify-full` do not check it.

Special characters in the password must be percent-encoded, such as `%3F` for `?`.

Ferrix listens on `127.0.0.1:3000`. Set `FERRIX_LISTEN_ADDRESS` to change that:

```sh
FERRIX_LISTEN_ADDRESS=127.0.0.1:8080 cargo run
```

The [public URL](#public-url) does not follow by itself, so set it as well.

### Public URL

`FERRIX_PUBLIC_URL` is the address under which browsers reach Ferrix, by default `http://localhost:3000`. Links such as those of invitations start with it, so set it for the server and for the commands below:

```sh
export FERRIX_PUBLIC_URL=https://ferrix.example.com
```

It has to start with `https://`; only for localhost, `http://` is possible. Otherwise Ferrix does not start. It contains no path, because Ferrix needs a host name of its own. A reverse proxy that handles TLS may pass requests on to Ferrix over plain HTTP.

### First admin

Nobody can register on their own: every user joins through an invitation. Once the server has started, which prepares the database, create one for the first instance admin on the same machine, with the same `FERRIX_DATABASE_URL` and `FERRIX_PUBLIC_URL`:

```sh
ferrix admin invite
```

In a development checkout, this is `cargo run -- admin invite`. The command prints a link. Whoever opens it first can choose username, display name, email address and password and becomes an instance admin. It works at any time, so it is also the way back in if no admin can sign in any more.

The link works once and for 7 days. `--valid-for` changes that, with a duration such as `12h` or `30d`, or `never`. Above 7 days and for `never`, the command warns, because whoever finds the link can become an instance admin.

The link is a secret. Ferrix keeps its token out of its own log, but the access log of a reverse proxy may contain it until the link is used or expires.

### Health

The health endpoint answers with status 200 while the server is running:

```sh
curl -i http://127.0.0.1:3000/-/health
```

## Design book

The design book shows every component with its variants and states, with the same CSS and WASM as the product. The version of `main` is at <https://louisschmieder.github.io/ferrix/>, deployed after every merge.

This builds it into `target/design-book`, with cargo-leptos from above:

```sh
scripts/build-design-book
```

Browsers do not load WASM from `file://` addresses, so serve the directory with any static web server, also below a path:

```sh
python3 -m http.server --directory target/design-book 8000
```

It is then at <http://127.0.0.1:8000/>. Each example also has a page of its own at a fixed address, such as `button/primary/`. Every pull request offers the design book as the artifact `design-book`.

Reusable components live in `crates/ferrix-web/src/components`, their examples in `crates/ferrix-design-book/src/examples.rs`. A test fails if a component has no example. Pages and one-off parts do not belong in `components` and need none.

## Add a text

Every text in the UI comes from `crates/ferrix-web/locales/en.json` through a key. To add one:

1. Add the key and its English text to `en.json`, such as `"merge_button": "Merge"`. Placeholders are written as `{{ name }}`.
2. Use it in the page with the `Locale` of the request: `td!(locale, merge_button)` in a view, `td_string!(locale, merge_button)` where a string is needed.
3. An island gets the text as a prop, translated on the server. It never translates by itself.

A key that the code uses but `en.json` lacks does not compile. Another language must have the same keys as `en.json`, or the build fails.

Development builds also contain the pseudo-language `en-XA`, generated from the English texts: `[Ƒéŕŕîẋ···]`. A text that stays plain English in it is hard-coded. To see it, ask for it in the `Accept-Language` header, for example by starting Chromium with `--accept-lang=en-XA` or with:

```sh
curl -H 'Accept-Language: en-XA' http://127.0.0.1:3000/
```

Release builds do not contain it.

## Test

The tests run with [cargo-nextest](https://nexte.st/), in the version pinned in `.github/actions/install-cargo-nextest/action.yml`, and need PostgreSQL 18. The Compose file starts one that is reachable only from your machine:

```sh
docker compose up --detach --wait
cargo nextest run
```

A test that runs for 30 seconds is ended and reported as failed. `.config/nextest.toml` contains this limit; plain `cargo test` has none. nextest does not run doc tests, so they need a command of their own:

```sh
cargo test --workspace --doc
```

The tests do not need the assets. Only the test that a release build serves its assets does, and it runs only in release mode:

```sh
cargo leptos build --release --precompress
cargo nextest run --release --package ferrix-server
```

Each database test creates its own database and removes it afterwards. A test that is ended leaves its database behind. While no tests are running, this removes all such databases:

```sh
echo "SELECT format('DROP DATABASE %I', datname) FROM pg_database WHERE starts_with(datname, 'ferrix_test_') \gexec" |
  docker compose exec -T postgres psql --username=ferrix
```

To use another PostgreSQL, set `FERRIX_TEST_DATABASE_URL` to a user that may create databases:

```sh
FERRIX_TEST_DATABASE_URL=postgres://user:password@localhost:5432/postgres cargo nextest run
```

Before a commit, this runs the checks that the changes on your branch affect, with the tests of the changed crates and of those that depend on them:

```sh
scripts/check
```

It compares with `origin/main` and needs [jq](https://jqlang.org/). `scripts/check --all` runs every check. CI uses the same rule: `scripts/check --affected` prints the jobs of the pull request workflow that the changes affect, and the others are skipped. Changes to the workflows, the actions, `scripts/check`, the toolchain or `Cargo.lock` run every job, and so does a daily run on `main`, until it has passed for the latest commit. The checks can also be run one by one. Formatting and lints:

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
scripts/check-silenced-lints
```

The last command needs Perl 5.36 or newer. It rejects code under `crates/*/src` that silences a Clippy lint with `allow` or `expect`.

Dependencies are checked with [cargo-deny](https://github.com/EmbarkStudios/cargo-deny), in the version pinned in `.github/actions/install-cargo-deny/action.yml`:

```sh
cargo deny --locked check
```

The GitHub Actions workflows are checked with [actionlint](https://github.com/rhysd/actionlint), in the version pinned in `.github/actions/install-actionlint/action.yml`. Install [ShellCheck](https://www.shellcheck.net/) as well; without it, actionlint skips the shell code in the workflows, which CI does check:

```sh
actionlint
```

`scripts/check-required-checks` compares the jobs of `.github/workflows/pull-request.yml` with the required checks of `main`. It reads them with `gh` and needs [yq](https://github.com/mikefarah/yq) in the version pinned in `.github/actions/install-yq/action.yml`. A required check that no job reports fails it. A job that is not required yet is only a notice, which `scripts/check` does not show, because the ruleset can only change after the merge. Add it to the ruleset right after the merge: on `main`, `--strict` fails until it is there.

CI also limits the size of WASM and JavaScript and reports the memory of an idle server. Both can be measured after a release build, with the PostgreSQL from above. `scripts/check-budgets` contains the limits:

```sh
cargo leptos build --release --precompress
scripts/check-budgets
```

### Browser tests

Ferrix supports the current Chrome, Firefox and Safari ([ADR-0015](docs/adr/0015-current-browsers-only.md)), so CI tests the UI in their engines Chromium, Firefox and WebKit with [Playwright](https://playwright.dev/): [axe](https://github.com/dequelabs/axe-core) checks every example of the design book against WCAG 2.2 AA in each theme, in light and dark, and further tests cover the first paint, the keyboard and the pseudo-language. They need [Node.js](https://nodejs.org/) 24 or newer, which Ferrix itself does not, the design book and a development build of the server with its assets, in this order because both write to `target/site`:

```sh
scripts/build-design-book
cargo leptos build
```

Then, with the PostgreSQL from above and `sqlx-cli` as described under "Database queries":

```sh
cd tests/browser
npm ci --ignore-scripts
npx playwright install --only-shell chromium firefox webkit
npm run typecheck
npm test
```

`npm test` runs every test in all three browsers. To run them in one, install and name only that one:

```sh
npx playwright install --only-shell chromium
npm test -- --project chromium
```

The browsers are `chromium`, `firefox` and `webkit`, in both commands. On Linux, the browsers, WebKit and Firefox in particular, need system libraries that `npx playwright install-deps` installs on Debian and Ubuntu; on other distributions, run the browsers in the [Playwright container](https://playwright.dev/docs/docker) and connect the tests to it with `PW_TEST_CONNECT_WS_ENDPOINT`:

```sh
docker run --detach --rm --name playwright --init --network host --ipc host \
  mcr.microsoft.com/playwright:v1.66.1-noble \
  npx -y playwright@1.66.1 run-server --port 3199 --host 127.0.0.1
PW_TEST_CONNECT_WS_ENDPOINT=ws://127.0.0.1:3199/ npm test
docker stop playwright
```

Both version numbers must match `@playwright/test` in `package.json`, as must the image in `.github/workflows/pull-request.yml`, in which CI runs the browsers. Podman limits the number of processes in a container, which crashes the browsers; add `--pids-limit -1` there.

`scripts/check` does not cover `tests/browser`, so that Node stays optional; only CI runs the type check and the tests.

Every run starts the server and serves the design book below `/ferrix/`, as GitHub Pages does, each on a free port, so runs in several worktrees can go at the same time and each tests its own build. To test a server or a design book that is already running instead, give its address, such as `FERRIX_TEST_SERVER=http://127.0.0.1:3000` or `FERRIX_TEST_DESIGN_BOOK=http://127.0.0.1:8000/ferrix/`. `npm test -- --ui` shows the tests step by step. CI keeps the traces of failed tests as the artifact `browser-test-results-<browser>`; `npx playwright show-trace <file>` opens one.

The server of a run uses a database of the run's own, which the run creates with `cargo sqlx database create` and drops when it ends, also after failed tests or Ctrl+C, so runs with different migrations do not affect each other and the development database stays untouched. It lies on the PostgreSQL that `FERRIX_TEST_DATABASE_URL` points to, as for the Rust tests, by default the one from above, and its name starts with `ferrix_browser_`. Only a run that is killed outright leaves it behind; `DROP DATABASE` removes it.

### Database queries

sqlx checks every query against the schema at compile time. Normal builds use the committed metadata in `.sqlx` and need no database. After changing a query or a migration, update the metadata and commit it. This needs the running PostgreSQL from above and `sqlx-cli` in the same version as sqlx in `Cargo.lock`:

```sh
cargo install sqlx-cli@0.9.1 --locked --no-default-features --features postgres,rustls
export DATABASE_URL=postgres://ferrix:ferrix@127.0.0.1:5432/ferrix_sqlx
cargo sqlx database reset -y --source crates/ferrix-db/migrations
cargo sqlx prepare --workspace -- --all-targets
unset DATABASE_URL
```

`ferrix_sqlx` is a database for this purpose only and is created anew each time. While `DATABASE_URL` is set, builds check the queries against that database instead of the metadata.

CI rejects metadata that does not match the queries and migrations. To check it without changing it, run the `prepare` command with `--check` before the `--`. It only warns about files that no query uses, while CI rejects them too.

## Documentation

- [Vision](docs/vision.md): why Ferrix exists, who it is for and what v1 contains
- [Architecture](docs/architecture.md): how it is built, with the reasons in the [decision records](docs/adr/)
- [Roadmap](docs/roadmap.md): milestones and the direction after v1
- [Glossary](GLOSSARY.md): the terms used in code, documentation and UI
- [Accessibility](ACCESSIBILITY.md): the goals, how they are tested and what is not covered
- [Security](SECURITY.md): how to report a vulnerability

## License

Ferrix is licensed under the [Apache License 2.0](LICENSE).
