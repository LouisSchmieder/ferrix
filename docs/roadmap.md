# Roadmap

Milestones are worked through in order. An epic is broken into GitHub issues shortly before it starts. There are no dates; after M1 we know the real pace.

Every epic also has to meet the test levels in [architecture.md](architecture.md#testing) that apply to it. "Done when" lists what is specific to the epic.

| Milestone | Result |
|---|---|
| [M0 Foundation](#m0-foundation) | The riskiest technical assumption is tested |
| [M1 Git hosting](#m1-git-hosting) | The Ferrix repository lives on Ferrix |
| [M2 Merge requests](#m2-merge-requests) | A team can review and merge code |
| [M3 Cockpit](#m3-cockpit) | Pipeline results are visible in the merge request |
| [M4 Ready for others](#m4-ready-for-others) | v1.0 |

## M0 Foundation

### E0.1 Workspace and CI
- **Goal:** A minimal server starts, and every change is checked automatically.
- **Depends on:** nothing
- **Done when:**
  - The server answers on its health endpoint and logs through `tracing`.
  - The required pull request checks and the daily vulnerability check run in GitHub Actions.
  - The repository contains the Apache-2.0 license text and a README.
  - `main` only accepts pull requests with passing checks.

### E0.2 Database foundation
- **Goal:** Migrations, background jobs and events that every later epic builds on.
- **Depends on:** E0.1
- **Done when:**
  - Migrations run at start-up, and each database test gets a fresh database.
  - A job survives a server restart and is retried after a failure.
  - An event is stored in the same transaction as the change it describes.
  - Without PostgreSQL, `cargo test` fails with instructions on how to start it.

### E0.3 Islands spike
- **Goal:** Find out whether Leptos islands can carry the diff view. The code may be thrown away.
- **Depends on:** E0.1
- **Done when:**
  - A highlighted diff with 10,000 changed lines and a comment island per line is shown in the browser.
  - Load time, WASM size and server memory are recorded.
  - ADR-0003 is confirmed or superseded.
  - CI enforces a budget for WASM size and reports idle memory against the soft goal.

### E0.4 Design system
- **Goal:** A modern, consistent look that agents can reuse.
- **Depends on:** E0.3
- **Done when:**
  - Page layout and a small component set exist, in light and dark, usable by keyboard.
  - One page shows all components.
  - All texts come from translation files, and CI fails on missing keys. A generated pseudo-language shows that no text is hard-coded, in pages and in islands.
  - Playwright runs in CI.

## M1 Git hosting

M1 is the largest milestone, because SSH and strong authentication were deliberately moved here.

### E1.1 Accounts and sessions
- **Goal:** People can sign in with a local account.
- **Depends on:** E0.2, E0.4
- **Done when:**
  - The first admin is created on the command line, and further users join through an invitation link.
  - Sessions can be listed and revoked with immediate effect.
  - Login attempts are limited, and sensitive actions appear in the audit log.

### E1.2 Strong authentication
- **Goal:** Local accounts are secure without an external provider.
- **Depends on:** E1.1
- **Done when:**
  - Passkeys work as the only login and as a second factor; TOTP works as a second factor.
  - Recovery codes work once each, and an admin can reset a user on the command line.
  - Sensitive actions require fresh authentication.
  - An admin can require a second factor for the whole instance.

### E1.3 Groups, projects and permissions
- **Goal:** Nested groups with one reliable answer to "may this user do that?".
- **Depends on:** E1.1
- **Done when:**
  - Groups and projects can be created and renamed, and old URLs redirect.
  - Roles and visibility follow ADR-0008 and the rules in architecture.md.
  - The permission table test exists, and an endpoint without an entry fails it.

### E1.4 Git core
- **Goal:** `ferrix-git` creates and reads repositories.
- **Depends on:** E0.1
- **Done when:**
  - Creating repositories and reading branches, commits, trees, blobs and diffs works in SHA-1 and SHA-256.
  - No path, gix type or `git` output is part of the public interface.
  - The server refuses to start with a missing or outdated `git`.

### E1.5 Git over HTTPS
- **Goal:** Clone, fetch and push with a normal Git client.
- **Depends on:** E1.3, E1.4
- **Done when:**
  - Personal access tokens can be created with scope and expiry date, and revoked.
  - The protocol tests pass with a real Git client, including a rejected and an aborted push.
  - The push size limit works.
  - After a simulated crash between push and database entry, the reconciliation job restores a consistent state.

### E1.6 Git over SSH
- **Goal:** The same over SSH.
- **Depends on:** E1.5
- **Done when:**
  - Users manage their public keys in their profile.
  - The same protocol tests pass over SSH.
  - Tests show that shell, forwarding and other commands are refused and that the limits work.
  - SSH can be disabled, and russh is not visible outside its module.

### E1.7 Code browser
- **Goal:** Read code and history in the browser.
- **Depends on:** E0.4, E1.3, E1.4
- **Done when:**
  - Files with highlighting, commits with their diff, branches and history can be browsed.
  - Very large and binary files do not slow down the page.
  - The cache stays within its size limit, and no cached content is served without a permission check.

### E1.8 Ferrix on Ferrix
- **Goal:** We use our own product every day.
- **Depends on:** E1.2, E1.5, E1.6, E1.7
- **Done when:**
  - The Ferrix repository is hosted on an instance in a private network, set up from a preliminary container image.
  - Every push also goes to GitHub, which still hosts issues, pull requests and CI.
  - The database and repositories are backed up daily by a script, and one restore has been tried.

The instance stays in the private network until M4 is complete.

## M2 Merge requests

### E2.1 Merge request basics
- **Goal:** Propose a change and see its diff.
- **Depends on:** E1.5, E1.7
- **Done when:**
  - Merge requests can be opened, edited, closed, listed and filtered.
  - New pushes update the merge request, and earlier states stay viewable after a force push or deleted branch.
  - Large diffs load in parts.

### E2.2 Review
- **Goal:** Discuss and approve changes.
- **Depends on:** E2.1
- **Done when:**
  - Comments on lines and on the whole merge request form discussions that can be resolved.
  - It is decided, documented and tested what happens to a comment when its line changes.
  - Reviewers can be requested and can approve or withdraw their approval.

### E2.3 Protected branches
- **Goal:** Rules for important branches.
- **Depends on:** E1.5, E1.6
- **Done when:**
  - Maintainers configure the rules listed in architecture.md for each branch.
  - Direct pushes that break a rule are rejected over HTTPS and SSH with an understandable message.
  - The rule for commit statuses can be configured, and takes effect with E3.2.

### E2.4 Merging
- **Goal:** Merge safely in the browser.
- **Depends on:** E2.2, E2.3
- **Done when:**
  - Merge commit, squash and fast-forward work and can be restricted per project.
  - The page shows which rules are still unmet and whether there are conflicts.
  - A test shows that a push at the moment of merging cannot slip through unchecked.

### E2.5 Start page
- **Goal:** Nobody overlooks a waiting review.
- **Depends on:** E2.2
- **Done when:** The start page shows "Waiting for my review" and "My merge requests", each with its state.

## M3 Cockpit

### E3.1 Public API
- **Goal:** A documented, stable API for integrations.
- **Depends on:** E2.4
- **Done when:**
  - `/api/v1` covers projects, branches and merge requests, with a generated OpenAPI description.
  - Project tokens with limited scope can be created and revoked.
  - CI detects incompatible changes to the API.

### E3.2 Commit statuses
- **Goal:** External CI reports whether a commit is fine.
- **Depends on:** E3.1
- **Done when:** Statuses can be set through the API, are visible on commits and merge requests, and block a merge when required.

### E3.3 Webhooks
- **Goal:** External systems learn about changes.
- **Depends on:** E3.1
- **Done when:**
  - Pushes, merge request changes, comments and merges trigger signed webhooks.
  - Failed deliveries are retried, and the delivery log is visible.
  - Internal network targets are refused unless an admin allows them.

### E3.4 Report ingestion
- **Goal:** Accept and understand reports.
- **Depends on:** E3.1
- **Done when:**
  - JUnit, Cobertura, LCOV and SARIF files from real tools are parsed correctly.
  - Broken, oversized and malicious files lead to a visible error and no failure of the server.
  - Originals are deleted after the configured time.

### E3.5 Widgets
- **Goal:** See at a glance what a merge request changes.
- **Depends on:** E3.4
- **Done when:**
  - The test widget shows new, fixed and still failing tests.
  - The coverage widget shows the change in total and per changed file.
  - The SARIF widget shows new and resolved findings.
  - Each widget names its baseline, and tests cover all cases of ADR-0010.

### E3.6 Cockpit on our own project
- **Goal:** Prove the idea on ourselves.
- **Depends on:** E3.2, E3.3, E3.5
- **Done when:**
  - The CI of Ferrix sends statuses and reports to our own instance.
  - Reviews and merges of Ferrix take place on Ferrix.
  - A guide describes how to connect an external CI system.

## M4 Ready for others

### E4.1 Observability
- **Goal:** Operators see what is going on.
- **Depends on:** E3.5
- **Done when:**
  - The metrics listed in architecture.md are available and documented, with an example dashboard.
  - Traces can be exported over OTLP and follow a push from the request to the `git` process.

### E4.2 Backup and restore
- **Goal:** No data loss.
- **Depends on:** E3.4
- **Done when:**
  - `ferrix backup` works on a running instance, and the result is consistent.
  - CI restores a backup into an empty instance and compares it.

### E4.3 Installation and releases
- **Goal:** From zero to the first push in a few minutes.
- **Depends on:** E4.1, E4.2
- **Done when:**
  - A version tag builds the image and binaries for x86_64 and arm64.
  - The Compose file starts Ferrix, PostgreSQL and Caddy; TLS without a proxy works as well.
  - CI tests the upgrade from the previous release.
  - Installation, configuration and upgrades are documented.

### E4.4 Hardening
- **Goal:** Safe to expose to the internet.
- **Depends on:** E4.3
- **Done when:**
  - A security review covers authentication, permissions, transport, uploads and webhooks, and serious findings are fixed.
  - A load test with 20 concurrent users has been recorded, the WASM budget holds, and memory use is compared with the soft goal.
  - There is a documented way to report vulnerabilities.

### E4.5 Release v1.0
- **Goal:** Others can rely on Ferrix.
- **Depends on:** E4.4
- **Done when:**
  - The license has been reviewed once more (ADR-0011), and the availability of the name has been checked.
  - Someone outside the project has installed Ferrix using only the documentation.
  - v1.0 is published.

## After v1

In this order, each to be planned in detail when its turn comes:

1. **Email:** notifications and password reset over SMTP
2. **Issues:** title, text, labels, comments, closing through merge requests
3. **Central identities:** OIDC first, then LDAP, SAML and SCIM; custom roles and mapping of provider groups to roles
4. **S3 and Git LFS:** S3-compatible storage for blobs, and LFS on top of it
5. **GitLab-compatible CI:** starts with the research named in ADR-0001; needs item 4
6. **Custom widgets:** projects define their own widgets and rules such as "coverage must not drop"
7. **Forks and public projects:** including protection against abuse
8. **Merge trains:** needs item 5
9. **Several instances:** Git storage service and multi-node operation

Optional, when there is demand: OpenSSH in front of Ferrix, automatic certificates through ACME, moving projects between groups, further UI languages.
