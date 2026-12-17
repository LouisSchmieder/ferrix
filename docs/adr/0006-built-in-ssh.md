# Built-in SSH with russh behind a replaceable boundary

Ferrix serves SSH itself through russh. Installation needs no system user and no `sshd` configuration, and keys come straight from the database. russh stays hidden behind one entry point: "this key wants to run this Git command, here are the streams".

The risk is known: russh published around 30 security advisories between May and December 2026, some of them exploitable before authentication. We accept it with tight limits, a minimal feature set and a daily vulnerability check. The limits are in [architecture.md](../architecture.md#push).

## Considered Options

- **OpenSSH with `AuthorizedKeysCommand`:** the best-hardened server, but it complicates installation and tests. It can use the same entry point later through a forced command.
- **HTTPS only:** too little for many developers.

## Consequences

v1 contains only the russh variant. If an urgent vulnerability appears, operators disable SSH and work over HTTPS. A memory problem in russh affects the whole process.
