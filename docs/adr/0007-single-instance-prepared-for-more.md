# One instance in v1, prepared for several

v1 is built and tested for a single instance, which is enough for its audience. To leave the way open, sessions, jobs, locks and events live in PostgreSQL, memory holds only disposable data, and all repository access goes through `ferrix-git`, which can become a storage service.

## Considered Options

- **Several instances from v1:** needs shared or distributed Git storage, distributed locks and multi-node tests, for load our audience does not create.
- **Vertical scaling only:** would have allowed SQLite, but makes a later change expensive.

## Consequences

Git repositories stay on a local file system. Object storage is for blobs only.
