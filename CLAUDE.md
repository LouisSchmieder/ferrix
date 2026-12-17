# Ferrix

Self-hosted Git platform in Rust, with the merge request as a cockpit for pipeline results.

The project language is English: code, comments, docs, issues, branches, commits and pull requests.

## Before every commit

All three must pass:

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

`cargo test` needs `git` and a running PostgreSQL. If the database is missing, start it; report tests you could not run.

## Read first

- `docs/architecture.md`: before adding a dependency, crate, table, endpoint or Git operation
- `docs/adr/`: before questioning or changing a technical decision
- `docs/roadmap.md`: before planning work or creating issues
- `docs/vision.md`: when a request may be out of scope; name the conflict before building it
- `GLOSSARY.md`: before naming a type, table, endpoint or UI element

## UI texts

Every text in the UI goes through a translation key. See "Translations" in `docs/architecture.md`.

## Workflow

1. One issue, one branch, one pull request. `main` changes only through pull requests.
2. Stay within the issue. Report other problems you find instead of fixing them along the way.
3. An architecture change comes with a new or superseding ADR in the same pull request.
4. A second agent with fresh context reviews against the issue and `docs/architecture.md`.
5. Only the maintainer merges.

## Risk areas

The maintainer reads every line of changes to:

- Authentication, sessions, tokens
- Permissions and visibility
- Git writes: push, merge, refs, hooks, maintenance
- Git transport over HTTP and SSH
- Database migrations
- CI and release configuration

Start the pull request description with `Risk area: <name>` when you touch one. During M0 and M1 the maintainer reads every pull request in full.
