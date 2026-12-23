# Settings change while Ferrix runs

Ferrix distinguishes configuration from instance settings. **Configuration**, a file or environment variables, holds only what Ferrix needs to start or to reach the admin pages, such as the database, the addresses it listens on, a TLS certificate, the public URL and the trusted proxies. Changing it needs a restart. Every other value that can be changed for the whole instance is an **instance setting**: stored in PostgreSQL, changed by an instance admin while Ferrix runs, and effective at once. No value exists in both places, so there is never a question which one wins.

Instance settings have recommended ranges instead of fixed limits. A value outside the range is saved with a warning that names the risk. Only a value without meaning, such as a negative duration, is refused. The operator knows their instance better than we do.

## Considered Options

- **Everything in the configuration:** one place, easy to keep under version control, but every change needs access to the machine and a restart.
- **Settings in the database that the configuration can override:** suits automated installations, but an admin would change a value in the UI without effect.
- **The public URL and the trusted proxies as instance settings too:** no restart, but a wrong value makes Ferrix refuse every form or mistake the addresses of all clients, which can lock out everyone, including the admin who wants to correct it.
- **Fixed limits for every setting:** prevents harmful values, but also takes decisions that belong to the operator.

## Consequences

- An admin can choose a value that is unsafe or locks everyone out. `ferrix settings reset <name>` puts a setting back to its default on the command line, without a restart.
- Code reads a setting when it needs it and does not keep it from start-up on.
- Every change of a setting is recorded in the audit log.
- A new value that can be changed for the whole instance is an instance setting unless Ferrix needs it to start or to reach the admin pages. This does not turn fixed technical limits or the settings of a project into instance settings.
