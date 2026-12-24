# Architecture

Terms follow the [glossary](../GLOSSARY.md). The reasons behind the main decisions are in the [ADRs](adr/).

## Overview

```
 browser        CI / scripts         git client
    |                 |             HTTPS |  | SSH
    v                 v                   v  v
 ferrix-web       ferrix-api        ferrix-transport      entry points
    \                 |                   /
     +----------------+------------------+
                      v
   merge-requests, reports, webhooks, projects, accounts  domain
                      |
          +-----------+-----------+
          v                       v
      ferrix-db               ferrix-git                  foundation
          |                       |
     PostgreSQL          git binary and gix
                                  |
                             local disk
```

All of this is one process, built as the single binary `ferrix`. The [design book](#design-book) is a separate website and not part of it.

## Stack

| Concern | Choice | Decision |
|---|---|---|
| HTTP | axum on Tokio | |
| UI | Leptos, server-rendered with islands; Tailwind and a small component set of our own | [ADR-0003](adr/0003-leptos-islands.md) |
| Browsers | The current Chrome, Firefox and Safari, and Edge as Chromium; no older versions | [ADR-0015](adr/0015-current-browsers-only.md) |
| Icons | Shapes copied from [Lucide](https://lucide.dev/), only those in use, without a dependency; [version and license](../crates/ferrix-web/icons/README.md) | |
| Design book | A static website of our own, rendered with Leptos | [ADR-0013](adr/0013-own-design-book.md) |
| Translations | `leptos_i18n`, on the server only; islands get translated texts as props | [ADR-0014](adr/0014-translate-on-the-server.md) |
| Syntax highlighting | `arborium` (Tree-sitter), on the server only, with a fixed list of languages | [Comparison](https://github.com/LouisSchmieder/ferrix/issues/3#issuecomment-7854459799) |
| Database | PostgreSQL only, through sqlx | [ADR-0002](adr/0002-postgresql-with-sqlx.md) |
| Jobs and events | Our own queue on PostgreSQL | [ADR-0012](adr/0012-own-job-queue-and-events.md) |
| Git | `git` binary for protocol and writes, gix for reads | [ADR-0005](adr/0005-git-binary-and-gix.md) |
| SSH | russh, built in | [ADR-0006](adr/0006-built-in-ssh.md) |
| Error types | `thiserror` | |
| Dates and times | `time` | |
| Settings | Instance settings in the database, changed while Ferrix runs; configuration only for what Ferrix needs to start or to reach the admin pages | [ADR-0017](adr/0017-settings-change-while-ferrix-runs.md) |
| Telemetry | `tracing`, Prometheus, optional OTLP export | |

## Crates

A crate is created when its first epic starts.

| Layer | Crate | Responsibility |
|---|---|---|
| 4 Binaries | `ferrix-server` | Configuration, start-up, command line, wiring |
| | `ferrix-design-book` | Exports the design book as static files; not part of the binary `ferrix` |
| 3 Entry points | `ferrix-web` | Leptos pages, islands and components |
| | `ferrix-api` | Public JSON API under `/api/v1` |
| | `ferrix-transport` | Git over HTTP and SSH |
| 2 Domain | `ferrix-merge-requests` | Merge requests, reviews, merge rules, merging |
| | `ferrix-reports` | Commit statuses, report parsing, comparison |
| | `ferrix-webhooks` | Delivery to external systems |
| | `ferrix-projects` | Groups, projects, members, permissions, protected branches |
| | `ferrix-accounts` | Users, invitations, identities, sessions, tokens, SSH keys, blocks, audit log |
| 1 Foundation | `ferrix-git` | The only access to repositories |
| | `ferrix-db` | Connections, migrations, job queue, events |
| | `ferrix-types` | IDs and shared types; also compiles to WASM |

Rules ([ADR-0004](adr/0004-crate-per-domain.md)):

1. Dependencies point downwards. Within the foundation, only `ferrix-types` may be used by the others.
2. Within the domain the order is `accounts` ← `projects` ← `reports` ← `merge-requests`. `webhooks` may use `projects`. Reports know commits and never merge requests.
3. Every table belongs to one crate. Other crates call that crate's functions.
4. Anything that has to flow the other way travels as an event stored in the database.
5. Entry points translate and authenticate. Rules live in the domain, so web, API and Git transport behave the same. In particular, Leptos server functions call domain functions and contain no logic of their own.
6. In the WASM build, `ferrix-web` depends on `ferrix-types` and on no other Ferrix crate.
7. `ferrix-design-book` depends on `ferrix-web`. No other crate depends on `ferrix-design-book`.

## Pages and assets

- Supported are the current versions of Chrome, Firefox and Safari, and Edge as Chromium ([ADR-0015](adr/0015-current-browsers-only.md)). A browser feature that all three support may be used without a fallback or polyfill, such as popover, anchor positioning, `<dialog>` and invoker commands.
- The narrowest supported width is 360px, that of the narrowest phones in common use. At that width no page scrolls sideways, and a wide part such as a table or a tab bar scrolls within itself. A tab bar fades out at each edge beyond which tabs are hidden, in CSS alone, and a small inline script after it scrolls the current tab into view through the bar's own scroll position; a later Content Security Policy has to allow this script too. `tests/browser/tests/narrow-screen.spec.ts` checks that no page scrolls sideways, for every page of the design book and for the pages of the product listed there.
- `Select` is a native `<select>` with our design. Chrome and Safari also show the open list in it (`appearance: base-select`). Firefox cannot style the list yet and shows its own, which works the same; the design follows there without a change once Firefox supports it. The `<button>` inside only ends a long choice in an ellipsis; it is `inert`, because it is no control of its own.
- Buttons and fields are 36px high, and 40px on touch screens. There, the text in fields has 16px, because iOS zooms into the page when a field with a smaller text gets the focus.
- `ferrix-web` is built twice: with the feature `hydrate` as WASM for the browser, with `ssr` for the server. `cargo-leptos` builds the WASM, JavaScript and CSS, the latter with Tailwind; Clippy and tests use plain `cargo`.
- Release builds contain the assets, compressed with Brotli and gzip and uncompressed for other clients. The file names contain a hash of the content, so browsers keep them for a year. A release build without assets fails.
- Other builds read the assets from `target/site` and work without them.
- WASM and JavaScript together must stay within a budget, measured with Brotli. `scripts/check-budgets` defines it, and CI fails above it.
- Assets are served below `/-/assets/`. Everything that belongs to the instance lives below `/-/`, apart from the paths of groups and projects.

## Themes and mode

- A theme always has a light and a dark variant. The mode (light, dark or system) is independent of the theme and selects the variant.
- v1 has two built-in themes: the standard one and one with high contrast. Users and admins cannot define their own.
- Theme and mode are kept in `localStorage`, so the choice applies to one browser.
- A small inline script in the `<head>` applies them before the first paint. A later Content Security Policy has to allow this script.
- Without JavaScript, the standard theme and the mode "system" apply.
- Components use the design tokens in `crates/ferrix-web/style/main.css` through Tailwind classes such as `bg-panel`, never fixed colours, so that another theme is only another set of tokens. That file removes Tailwind's own palette.
- The standard theme is made of neutral greys, with a black main button in light and a white one in dark. Colour is left to status, and the rust of the token `brand` to the logo. Links have the colour of the text, so they need their underline.
- In the standard theme, text reaches a contrast of 4.5:1, and shapes that someone has to recognise, such as the edge of a field or the focus, 3:1. In the theme with high contrast it is 7:1 and 5:1, the latter for every border, and there are no shadows. The edge of a control is measured against the surface around it. A test checks every combination of colours listed in `crates/ferrix-design-book/src/foundations.rs`; a new combination goes into that list.
- Transitions are CSS and use the durations of the tokens: `duration-fast` for pressing, `duration-normal` for hover and colours, `duration-slow` for menus, dialogs and switches. With `prefers-reduced-motion` they are all 0, so a fixed duration such as `duration-150` is wrong.

## Design book

The design book shows every component with its variants and states ([ADR-0013](adr/0013-own-design-book.md)).

- It starts with the foundations, the design tokens of `main.css`: colours, contrast, type, spacing, radii, shadows, focus and motion. A test fails if a token is not shown.
- Reusable components live in the module `components` of `ferrix-web`. They contain no texts and get them as arguments. Pages and one-off parts do not belong there.
- `ferrix-design-book` contains the examples, the navigation and the export to static files. It renders the pages like the server, islands included, and the theme and mode switcher of the product changes them.
- It loads the same CSS and WASM as the product. Its own frame has a stylesheet of its own, so the CSS of the product contains no classes for it.
- Every example has a page of its own at a fixed address, `<component>/<example>/`, for screenshot comparisons.
- Every address in it is relative, so the website works below any path, such as `/ferrix/` on GitHub Pages.
- Its own texts, such as the names of examples, are English and not translated: it is a tool for developers, not part of the user interface.
- It has no server, so islands that call server functions do not work in it.
- It is deployed to GitHub Pages, separate from any instance.

## Git access

`ferrix-git` exposes operations in the language of the product, such as "diff two commits" or "merge these branches". Its interface is shaped so that it can become a separate storage service:

- Repositories are addressed by project ID. Paths and open handles stay inside.
- Functions are async, large data is streamed, and types are serialisable.
- No type from gix and no text output from `git` crosses the boundary.
- It is a concrete implementation. A trait comes with the second implementation.

The server checks at start-up that a recent enough `git` is available.

### Storage

- Repositories live on the local file system under their project ID, so renaming a project moves nothing on disk.
- Git is the truth for branches and commits, PostgreSQL for everything else. Branch data in the database is derived; a job reconciles it after a crash between a push and its database entry.
- Projects use SHA-1 (default) or SHA-256, chosen at creation and fixed afterwards. No code assumes a length for commit IDs.
- Each merge request keeps internal refs to its states, so diffs and comments survive force pushes and deleted branches.

### Caching

Results derived from commits and objects, such as diffs and highlighted files, are cached under their object IDs and can never go stale. Branch names are always resolved fresh. The cache lives in memory, has a fixed size limit and may be lost at any time. Permissions are checked before the cache is read.

### Push

1. `ferrix-transport` authenticates the client and checks permissions.
2. It starts `git receive-pack` and passes the streams through.
3. A `pre-receive` hook asks the running Ferrix process whether each ref update is allowed. On rejection, Git discards the new objects.
4. After acceptance an event is stored. Merge requests and webhooks react to it.

Fetch works the same way with `git upload-pack` and needs no hook. HTTP uses the smart protocol, version 2 included.

SSH accepts public keys only and runs nothing but `git-upload-pack` and `git-receive-pack`. Shells, forwarding, compression and certificates are off. Connections, login time and attempts are limited. SSH can be disabled.

## Database, jobs and events

- PostgreSQL 18 is the minimum version. Compose and CI use the same major version.
- All migrations live in `ferrix-db`, in one sequence. Each table still belongs to one crate.
- If the database cannot be reached at start-up, the server exits with a clear error.
- Connections to the database support TLS through rustls and trust the certificate authorities of the system.
- `ferrix-db` hands out its own `Database` instead of the pool of sqlx. Queries and transactions run in a closure with a time limit, 5 seconds by default, that covers taking the connection, using it and committing. A connection that goes silent, also while it is returned, is closed and frees its place in the pool. Only migrations have no limit. When no connection comes from the pool in time, a single connection outside the pool, at most one at a time, logs the cause, such as a refused connection, or that the database accepts connections, which points to a pool without a free connection.
- An event is stored in the transaction of the change it describes and becomes one job per subscriber ([ADR-0012](adr/0012-own-job-queue-and-events.md)). `ferrix-server` connects events to subscribers; the sender does not know them.
- A job can run more than once and in any order. Handlers must tolerate both.
- A failing job is retried with growing delays, 10 attempts by default; a kind of job can set its own number. After the last attempt it is marked as failed and logged as an error.
- Completed jobs are deleted at once, failed jobs and events after 30 days.

## Merge requests

Every enabled merge rule is checked again at the moment of merging, against the current state of both branches. The target ref is only moved if it still points where the check saw it.

Rules per protected branch:

- No direct push
- Minimum number of approvals, default 0; whether the author's own approval counts is a setting, default no
- New commits invalidate approvals; can be turned off
- Named commit statuses must be successful
- All discussions are resolved

Methods are merge commit, squash and fast-forward; maintainers choose which are allowed. Conflicts are resolved locally by the developer.

### Diff view

The rules follow from the measurements in E0.3 ([ADR-0003](adr/0003-leptos-islands.md#confirmation)).

- The lines are plain HTML inside a single island for the whole diff. It handles clicks through event delegation and opens the comment box at the line. There is no island per line.
- Blocks of up to 50 lines get `content-visibility: auto`. Without it, large diffs miss the limits.
- Loading a diff in parts is not a precondition for E2.1: over 10,000 changed lines in one response stay within the limits once the diff is cached. Larger diffs were not measured.
- A diff that is not cached yet is sent without colours, which are added when they are ready. Highlighting a large diff takes about a second, computing it 10 to 30 milliseconds. How long the browser takes to add the colours has not been measured yet.

### Syntax highlighting

- The highlighter sits behind one narrow function on the server, so that it can be replaced.
- Files above a maximum size are shown without colours, and only a limited number of files is highlighted at the same time. Requests for the same file share one run. Without these limits, ten simultaneous requests for the uncached diff of a 3 MB file used 1.5 GB of memory, most of which the process kept. A run of `arborium` also cannot be stopped once it has started.
- Languages are enabled one by one, never with `all-languages`, which includes a grammar under the GPL. Before adding one, check the license of its grammar upstream, because the license its crate declares can differ.
- The grammar crates contain no license texts, so a release has to include the notices of the grammars.

## Reports and widgets

External CI systems send commit statuses and reports through the public API. Supported formats are JUnit for tests, Cobertura and LCOV for coverage, and SARIF for lint and security findings.

- A report is identified by commit, type and name. A new upload replaces the old one.
- Reports are parsed in a background job. Parsed data is kept; the original is deleted after a configurable time, 90 days by default.
- A broken report is shown as an error in the widget.
- Reports never block a merge. Commit statuses do.
- The baseline is the merge base, with a fallback ([ADR-0010](adr/0010-report-baseline.md)). The widget always says what it compared with.

Originals are stored behind a narrow blob interface, on local disk in v1.

## Users and permissions

- Roles are fixed bundles of permissions. Code asks for a permission, never for a role, so custom roles can be added later.
- Roles add up along the group tree and cannot be lowered further down ([ADR-0008](adr/0008-nested-groups.md)). One function in `ferrix-projects` computes the effective role for every entry point.
- A group or project is never more visible than the group above it.
- Groups nest up to 20 levels, a technical limit against abuse.
- Renaming keeps redirects from old URLs. Moving between groups is not part of v1.
- URLs separate path and page with `/-/`: `acme/backend/billing/-/merge_requests/12`.

| Client | Credential |
|---|---|
| Browser | Passkey, or password with optional TOTP or passkey as second factor; sessions stored in PostgreSQL |
| Git over HTTPS | Personal access token |
| Git over SSH | Public key from the user's profile |
| CI and integrations | Project token |

- Passwords are hashed with Argon2id, with 19 MiB and 2 iterations each. One process hashes at most 4 at the same time, a constant in `ferrix-accounts`; others wait for 5 seconds before Ferrix answers that it is busy.
- A password has 15 to 128 characters, is not in the list of common passwords that the binary contains, and has at least 8 characters besides the username. The [source of the list](../crates/ferrix-accounts/data/README.md) and its license are next to it.
- Personal access tokens and project tokens are stored hashed, shown once, limited in scope and have an expiry date.
- Sensitive actions require fresh authentication and are recorded in the [audit log](#audit-log). [Sign-in attempts are limited](#sign-in-and-sessions).
- Admins can require a second factor for the whole instance.
- Passkeys are bound to the domain and need HTTPS.

### Users and invitations

- There is no open registration. Every user joins through an invitation link, which works once. Its token is stored hashed and shown once.
- Instance admins create invitations in the UI. `ferrix admin invite` creates one with admin rights on the command line, for the first admin and as emergency access.
- The link is `/-/invitation/<token>`. The log contains the path without the token, and the page sends no `Referer`. An unknown, used, revoked or expired link gets the same answer.
- An invitation is valid for 7 days by default. Any duration is possible, also without an end; above 7 days or without an end, Ferrix warns.
- Nothing outside the admin pages points to invitations, and without a valid link nobody sees the form.
- The username is fixed and is the only name to sign in with. Usernames and email addresses are unique regardless of case.
- A user can have several email addresses, one of them primary. They are not confirmed. The table of users holds no credentials ([ADR-0009](adr/0009-strong-local-accounts-first.md)).
- Users are deactivated, never deleted, because commits, comments and the audit log refer to them. Deactivating ends all sessions. The last active instance admin can be neither deactivated nor lose the admin rights.

### Sign-in and sessions

- Every route requires authentication unless it is listed as public: sign-in, invitation, assets and health. Pages require a session; the API and Git over HTTPS use the tokens above.
- A session ends after 7 days without use and at the latest after 30 days, both by default. Ending one takes effect with the next request.
- The session cookie is `HttpOnly` and `SameSite=Lax`, and with an `https` public URL also `Secure` with the prefix `__Host-`.
- Pages change data with ordinary forms, which work without JavaScript. One central check of `Origin` and `Sec-Fetch-Site` refuses requests from other sites.
- Too many failed sign-ins block the client address for a while, for one username or for all, longer with each repetition. A block affects sign-in attempts only, never existing sessions. A limit per username over all addresses ends with its time window and does not grow, so that strangers cannot lock someone out for long.
- The answer to a failed sign-in does not reveal whether the username exists.

### Audit log

- The audit log is a table of `ferrix-accounts`, the lowest domain crate, so that the others can write to it. An entry is stored in the transaction of the change it describes. Events cannot replace it, because they are deleted after 30 days.
- An entry holds time, acting user or command line, action, target and client address, and never a secret.
- It cannot be switched off. Entries are deleted after 365 days by default. Failed sign-ins are not recorded one by one, only the block they lead to, so that an attacker cannot flood it.
- Only instance admins can read it.

## Settings

- Configuration holds only what Ferrix needs to start or to reach the admin pages, such as the database, addresses, a TLS certificate, the public URL and the trusted proxies. Every other value that can be changed for the whole instance is an instance setting in the database and takes effect without a restart ([ADR-0017](adr/0017-settings-change-while-ferrix-runs.md)).
- Instance settings have a default and a recommended range. A value outside the range is saved with a warning; only a value without meaning is refused.
- `ferrix settings reset <name>` puts a setting back to its default while Ferrix runs.
- Among the instance settings are the password rules, the duration of sessions, the limits for failed sign-ins and the retention of the audit log. Templates for the password rules, such as NIST SP 800-63B-4, only fill in the form.

## Translations

English is the only language in v1, but adding one must not require code changes outside the translation files:

- Every text in the UI comes from a translation file through a key, including plurals and placeholders. Sentences are never assembled from parts.
- Dates, numbers and relative times are formatted for the active locale.
- Domain crates and the API return stable error codes; `ferrix-web` turns them into text.
- Islands receive only the texts they need, so translations do not inflate the WASM. They get them as props and contain no translation library ([ADR-0014](adr/0014-translate-on-the-server.md)): one texts struct per island, such as `PipelineTexts`, built in one place on the server.
- User content, logs, the command line, API field names and the design book's own texts are not translated.

The translation files are in `crates/ferrix-web/locales`, one per language, and `en.json` defines the keys. `build.rs` turns them into the module `i18n` for the server:

- Each file is a language, without a list in the code. A key that the code uses but `en.json` lacks does not compile, and the build fails if another file lacks a key of `en.json` or has one more.
- Builds with the profile `dev` or `test` add the pseudo-language `en-XA`, generated from `en.json`: it accents every letter, brackets each text and makes it about 40 % longer, so hard-coded, assembled and cut-off texts stand out. Release builds never contain it. It is selected with the header `Accept-Language: en-XA`.
- Pages pick the language from `Accept-Language`, by its weights, and fall back to English.
- Only `en.json` is committed, so English is the only language in release builds.

## Untrusted input

Repository contents, uploaded reports and webhook targets come from users. Uploads and pushes have size limits, XML is parsed without external entities, and user content is never output as unescaped HTML. Webhook delivery refuses internal network targets unless an admin allows them.

## Scaling

v1 runs as one instance. Sessions, jobs, locks and events live in PostgreSQL and memory holds only disposable data. Together with the `ferrix-git` boundary, that leaves the way open to several instances ([ADR-0007](adr/0007-single-instance-prepared-for-more.md)).

## Testing

Tests run against real components instead of mocks.

| Level | Covers | How |
|---|---|---|
| Unit | Effective roles, parsers, comparison, merge rules | Pure functions, real sample reports |
| Database | Queries and migrations | Real PostgreSQL, a fresh database per test |
| Git | `ferrix-git` | Real repositories in SHA-1 and SHA-256 |
| Protocol | Clone, fetch, push, force push, rejected push, large repository, aborted transfer | Real `git` client against a running server, over HTTPS and SSH |
| Permissions | Every role against every action on every entry point | One table; an endpoint without an entry fails the test |
| Design book | Every component has an example, every design token is shown, the colours reach their contrast | Tests that fail otherwise; whether all variants and states are shown is left to review |
| Browser | Components with axe against WCAG 2.2 AA in each theme, light and dark; theme and mode from the first paint; keyboard use; no hard-coded texts, in the pseudo-language | Playwright in Chromium, Firefox and WebKit at the design book and a development build of the server, CI only |
| | Sign in, open, comment on and merge a merge request | Playwright in Chromium, Firefox and WebKit against a running server, CI only |
| Budgets | WASM and JavaScript size (fails the check), idle memory (reported only) | `scripts/check-budgets` on a release build, CI only |

The browser tests are written in TypeScript in `tests/browser`, with a lockfile of their own; Node is needed only for them. They take the examples from the overview of the design book, so a new example is checked without changing a test. They do not compare screenshots. Every test runs in all three engines; a check that only one engine allows, such as reading the accessibility tree of Chromium, runs there alone, with the reason in the test.

`cargo nextest run` runs everything except the levels Browser and Budgets and the doc tests, which `cargo test --workspace --doc` runs. It needs `git` and PostgreSQL, the latter started through Docker Compose. A missing database is a failure with instructions, never a skipped test. The target is under two minutes for a full run.

A test that runs for 30 seconds is ended and fails under its name. The limit is in `.config/nextest.toml` and applies to every `cargo nextest run`, locally and in CI. Doc tests have none.

## Continuous integration

GitHub Actions, with the same commands as on a developer's machine:

- **Pull request, required** ([ADR-0016](adr/0016-every-pull-request-check-is-required.md)). Only the jobs that the changes can affect run, by the rule in `scripts/check`, which is also used locally; a skipped job counts as passed. Changes to the workflows, the actions, `scripts/check`, the toolchain or `Cargo.lock` run every job:
  - in one job, because each job is billed as at least a minute: format, clippy, no silenced Clippy lints, sqlx metadata up to date, `cargo deny`, `actionlint`, and that the ruleset of `main` requires no check that no job reports
  - in jobs of their own: `cargo nextest run` with the doc tests; the WASM build; budgets, together with the tests of `ferrix-server` in release mode, which cover the embedded assets; the design book, offered as an artifact, together with the server for the browser tests; browser tests against both, in one job each for Chromium, Firefox and WebKit, with the browsers from Playwright's container image
- **Daily, until it has passed for the latest commit:** every job of the pull request workflow on `main`, which finds what a mistake in the rule let through
- **Daily:** check for newly published vulnerabilities, fill the cache with the compiled `sqlx-cli`
- **After a merge that changes dependencies, and daily:** store the compiled dependencies that pull requests and the deployment of the design book reuse. Pull requests only read these caches, and Cargo compiles whatever a cache does not contain.
- **After every merge to `main`:** deploy the design book to GitHub Pages
- **After every merge to `main`, and daily:** fail until every job of the pull request workflow is a required check of `main`
- **Version tag:** build the release

In the [first measurement](https://github.com/LouisSchmieder/ferrix/issues/3#issuecomment-7855561221), before most features existed, an idle Ferrix took 8 MB of memory. The soft goal of 256 MB therefore stays, and every pull request shows the current value.

## Deployment

- The recommended way is the container image with the provided Compose file, which includes PostgreSQL. Binaries are available for other setups.
- Ferrix serves plain HTTP behind a reverse proxy, or TLS itself with a given certificate and key. The Compose file includes Caddy as an example.
- Configuration is a TOML file; every value can be overridden by an environment variable. What belongs in it is described under [Settings](#settings).
- The public URL has to be `https`, except for localhost. A reverse proxy that handles TLS may talk plain HTTP to Ferrix.
- `X-Forwarded-For` counts only if the connection comes from a trusted proxy. By default there is none.
- Migrations run at start-up. There is no downgrade; the way back is a backup.
- `ferrix backup` and `ferrix restore` cover database, repositories and blobs.
- Logs are structured, and there is a health endpoint. Prometheus metrics cover HTTP, Git operations, jobs, reports, webhooks, cache and database. Their labels contain no user or project names, and the endpoint is not public by default.

## Open points

| Question | Settled in |
|---|---|
| How are comments carried over when the commented line changes? | E2.2 |
| Which crate owns the table of instance settings? | [#138](https://github.com/LouisSchmieder/ferrix/issues/138) |
