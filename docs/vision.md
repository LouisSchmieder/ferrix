# Vision

Ferrix is a lightweight, self-hosted Git platform where every pipeline result is visible directly in the merge request.

"Ferrix" is a working title.

## Why it exists

GitLab shows tests, coverage and code quality inside the merge request, but it is heavy to run. Lightweight forges such as Forgejo are easy to run, but leave pipeline results mostly to comments and external pages. Ferrix aims for the space between: the merge request as a **cockpit**, in a server a small team can run without effort.

Being light and fast is a constraint we hold ourselves to. The cockpit is the reason to choose Ferrix.

## Who it is for

Teams of about 2 to 20 developers who host their own code, like GitLab's merge request view, and do not want to operate GitLab.

The first user is the Ferrix project itself. From milestone M1 on, the Ferrix repository lives on a Ferrix instance.

## Where it is heading

Long term, Ferrix becomes a project platform: issues, GitLab-compatible CI, security reports, custom widgets and merge trains. These arrive one at a time after v1, in the order given in the [roadmap](roadmap.md).

## Scope of v1

A small team can review and merge code with Ferrix every day.

- **Git hosting:** create, clone, fetch and push over HTTPS and SSH; browse code, commits, branches and diffs
- **Accounts:** local accounts with passkeys and TOTP, fully usable without an external identity provider
- **Organisation:** nested groups, projects, three roles, private and internal visibility
- **Merge requests:** diffs, line comments, optional approvals, protected branches; merge commit, squash and fast-forward
- **Integrations:** commit statuses, a report API and webhooks for external CI systems
- **Widgets:** tests, coverage and SARIF findings, compared with the target branch
- **Operations:** container image and binaries, backup and restore, Prometheus metrics, optional OpenTelemetry traces

## Constraints

- One Ferrix binary. At runtime it needs `git` and PostgreSQL; the container setup ships both.
- Soft goal: about 256 MB of memory for the idle Ferrix process, PostgreSQL excluded. It guides decisions and does not block changes.
- Linux on x86_64 and arm64.
- The user interface ships in English and is translatable from the start.
- v1 runs as a single instance, but nothing in it may block running several later.

## Non-goals for v1

Planned for later, see the [roadmap](roadmap.md):

- Running pipelines
- Issues, email notifications
- Languages other than English
- OIDC, LDAP, SAML, SCIM and custom roles
- S3 storage and Git LFS
- Forks and public projects; merge requests connect branches of one project
- Merge trains, custom widgets, several instances

Not planned:

- Our own security scanners. Ferrix displays the reports of existing ones.
- Wiki, package registry, container registry, pages
- Boards, epics, time tracking
- Federation, multi-tenant SaaS
- Compatibility with the GitLab REST API
- Server-side rebase and a conflict editor in the browser
- Git repositories on object storage

## License

Apache-2.0, see [ADR-0011](adr/0011-apache-2-license.md).

