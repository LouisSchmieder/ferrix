# Ferrix

Self-hosted Git platform in Rust, with the merge request as a cockpit for pipeline results.

The project language is English: code, comments, docs, issues, branches, commits and pull requests.

## Before every commit

`scripts/check` must pass. It runs the checks that the changes on the branch affect; CI runs all of them, as does `scripts/check --all`.

It needs `git`, `jq` and a running PostgreSQL, and for changes to `.github/workflows/` also `gh`, logged in, and `yq` in the version pinned in `.github/actions/install-yq/action.yml`. If the database is missing, start it with `docker compose up --detach --wait`; report checks you could not run.

To run the server against that database, set `FERRIX_DATABASE_URL=postgres://ferrix:ferrix@127.0.0.1:5432/ferrix`. The tests do not use this variable.

After changing an SQL query, also in a test, or a migration, update the sqlx metadata as described under "Database queries" in `README.md` and commit `.sqlx`.

## Read first

- `docs/architecture.md`: before adding a dependency, crate, table, endpoint or Git operation
- `docs/adr/`: before questioning or changing a technical decision
- The epic, with `gh issue view <number>`: before working on one of its tickets. IDs such as E1.5 are in the issue titles.
- `docs/roadmap.md`: before planning work or creating issues
- `docs/vision.md`: when a request may be out of scope; name the conflict before building it
- `GLOSSARY.md`: before naming a type, table, endpoint or UI element

## No panics

Production code has no panic paths. Return an error instead, also for cases that "cannot happen".

- The workspace lints in `Cargo.toml` make Clippy reject `unwrap`, `expect`, `panic!`, `todo!`, `unreachable!`, and indexing or slicing that can fail. Every crate inherits them with `[lints] workspace = true`.
- Clippy does not see every panic. Also avoid `assert!`, division by a value that may be zero, and library functions that document a "Panics" section.
- Never silence a Clippy lint with `allow` or `expect` in production code; `scripts/check-silenced-lints` rejects it anywhere under `crates/*/src`. The one exception is the module that `leptos_i18n_build` generates, with the lints listed in [ADR-0014](docs/adr/0014-translate-on-the-server.md); extending that list needs a new ADR. Tests may panic; helpers in `tests/` need an `#![allow]` at the top of the file.

## UI texts

Every text in the UI goes through a translation key. See "Translations" in `docs/architecture.md`.

## Workflow

1. One issue, one branch, one pull request. `main` changes only through pull requests.
2. Stay within the issue. Report other problems you find instead of fixing them along the way.
3. Tick off "Done when" items once they are met. Propose changes to their wording in a comment; the maintainer edits them.
4. An architecture change comes with a new or superseding ADR in the same pull request.
5. A second agent with fresh context reviews against the issue, `docs/architecture.md` and `CODING_STANDARDS.md`. A fix that changes production behaviour after the review gets a second review of that fix before the pull request is reported as ready.
6. Only the maintainer merges.

### Implementing a ticket

`/implement #<number>` is the whole instruction. It covers these steps without asking:

1. Before the first change, create the branch `<type>/<number>-<short-name>` from an up-to-date `main`, such as `feat/30-health-endpoint`.
2. Test at the seams given by the matching level under "Testing" in `docs/architecture.md`. They count as agreed. Ask only if no level fits.
3. After the commit, push the branch and open a pull request with `Closes #<number>` in the description. If the issue names anything to do or check after the merge, under any heading, write `Refs #<number>` instead and close the issue once that is done. `scripts/wait-for-ci` waits for the checks of the pushed commit.

`/implement-spec #<epic>` follows the same steps for each ticket: one branch and one pull request per ticket, without an integration branch. A ticket blocked by another starts from `main` after the maintainer has merged the blocking one.

## Risk areas

The maintainer reads every line of changes to:

- Authentication, sessions, tokens
- Permissions and visibility
- Git writes: push, merge, refs, hooks, maintenance
- Git transport over HTTP and SSH
- Database migrations
- CI and release configuration

Start the pull request description with `Risk area: <name>` when you touch one. During M0 and M1 the maintainer reads every pull request in full.
