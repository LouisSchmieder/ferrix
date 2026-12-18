# Our own job queue, with events delivered as jobs

`ferrix-db` contains a small job queue of our own on PostgreSQL, using `FOR UPDATE SKIP LOCKED`. An event is stored in the same transaction as the change it describes, and becomes one job per subscriber. Retries therefore exist only once, a failing subscriber does not hold up the others, and jobs are created in the transaction of the change that needs them.

A worker reserves a job for a limited time and keeps extending the reservation while it runs. If the process dies, the reservation expires and the job runs again. This also works with several instances ([ADR-0007](0007-single-instance-prepared-for-more.md)).

## Considered Options

- **A library such as apalis or graphile_worker:** less code to maintain, but the schema and the transaction handling would not be ours.
- **An event log that each subscriber reads in order:** keeps the order, but one broken event blocks everything behind it, and it needs a second retry mechanism.
- **Resetting running jobs at start-up:** simpler, but only correct with a single instance.

## Consequences

- A job can run more than once, so every handler must tolerate repetition.
- Order is not guaranteed. Subscribers read the current state instead of relying on the order of events.
- We maintain the queue ourselves.
