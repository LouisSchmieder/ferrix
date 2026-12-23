# Every check of a pull request is required

Every job of the pull request workflow is a required check on `main`: besides the lints (format, Clippy, the dependencies, the sqlx metadata and the workflows), the tests and the WASM build, also the budgets, the design book and the browser tests in each of Chromium, Firefox and WebKit.

The browser tests check what the design system promises: WCAG 2.2 AA with axe, keyboard use, theme and mode from the first paint, and no hard-coded texts. The budgets keep the WASM and the memory within their limits. A check that is not required only advises, and a pull request that breaks one of these could be merged by mistake.

A job runs only if the changes can affect its result; otherwise it is skipped and counts as passed. The rule is the one of `scripts/check`, so that CI and developers do not follow two lists. Changes to the workflows, the actions, `scripts/check`, the toolchain or `Cargo.lock` run every job. If the rule itself fails, every job runs.

## Considered Options

- **Keep the slower jobs as advice, as before:** pull requests could be merged sooner, but the maintainer would have to check by hand that they passed, and auto-merge or a merge queue would ignore them.
- **Require only the budgets and the design book:** they rarely fail for reasons outside the change. The browser tests are the checks that matter most for the UI, so leaving them out would keep the gap this decision closes.
- **Run every job for every change, as before:** nothing can be skipped by mistake, but a change to documentation cost as many runner minutes as one to the server, about 38.

## Consequences

- A mistake in the rule lets a pull request merge without a check it needed. The workflow therefore runs every job on `main` once a day if something was merged since the last full run.
- A pull request waits for the slowest job, currently the browser tests in Firefox at about 10 minutes.
- A job that fails because of the runner, such as a slow download, blocks the merge until it is re-run. It is never a reason to merge without it.
- A new job in the pull request workflow becomes a required check in the ruleset of `main` right after the merge that adds it; required before, every other pull request would wait for it. `scripts/check-required-checks` reminds of it. A job with a matrix cannot be skipped, because GitHub then reports a single check without the names of the matrix, so the browsers have a job each. A renamed job needs the ruleset changed as well, or pull requests wait for a check that never reports.
