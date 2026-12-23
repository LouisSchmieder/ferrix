# Coding standards

Rules for reviewing a pull request. They need judgement; what a tool can check belongs in `scripts/check` and CI.

## Tests

- **A defect turns a test red.** For each behaviour the pull request adds, break the code on purpose in a copy of the repository: remove a condition, shift a limit, stop after the first batch. At least one test must fail. Report each defect that stays green.
- **Time comparisons leave slack in both directions.** The test, the server and PostgreSQL read their clocks at different moments, so a delay of 320 s can be measured as 320.0002 s.
- **An unexplained slow or failed run is a finding**, even if it does not happen again. Report the test and the time it took.

## Outages

- **Every database and network access has a time limit**, including taking a connection from the pool and returning it. Check what happens if the other side goes silent instead of refusing the connection.
- **An outage appears in the log** while it lasts, with its cause.

## Secrets

- **Logs and errors describe input instead of quoting it** if it can contain a secret. This includes malformed input, where part of a password can end up in another field, and messages of libraries such as serde, which quote values.

## Security

- **A pull request in a risk area is checked against both OWASP lists**: the [OWASP Top 10 (2025)](https://owasp.org/Top10/2025/) and the [OWASP API Security Top 10 (2023)](https://owasp.org/API-Security/editions/2023/en/0x11-t10/). `CLAUDE.md` lists the risk areas. The review names the entries that apply to the change and what it found for each. The whole application is checked in E4.4.
