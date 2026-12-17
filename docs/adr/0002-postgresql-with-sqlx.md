# PostgreSQL only, with sqlx

Ferrix supports PostgreSQL and no other database. It provides job queues, locks and notifications across several instances without an additional service such as Redis. We use sqlx because it checks plain SQL against the schema at compile time, which gives agents immediate feedback.

## Considered Options

- **SQLite:** the simplest installation, but one writer at a time and no path to several instances.
- **Both:** every query and migration would have to work and be tested in two dialects, a permanent tax on every feature.
- **Diesel, SeaORM:** a query language of its own, or SQL hidden behind an ORM.

## Consequences

"Single binary" means one Ferrix binary plus PostgreSQL. sqlx query metadata is committed, and CI checks that it is current.
