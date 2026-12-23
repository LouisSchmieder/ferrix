# Every check of a pull request is required

Every job of the pull request workflow is a required check on `main`: besides format, Clippy, the tests, the WASM build, the dependencies, the sqlx metadata and the workflows, also the budgets, the design book and the browser tests in each of Chromium, Firefox and WebKit.

The browser tests check what the design system promises: WCAG 2.2 AA with axe, keyboard use, theme and mode from the first paint, and no hard-coded texts. The budgets keep the WASM and the memory within their limits. A check that is not required only advises, and a pull request that breaks one of these could be merged by mistake.

## Considered Options

- **Keep the slower jobs as advice, as before:** pull requests could be merged sooner, but the maintainer would have to check by hand that they passed, and auto-merge or a merge queue would ignore them.
- **Require only the budgets and the design book:** they rarely fail for reasons outside the change. The browser tests are the checks that matter most for the UI, so leaving them out would keep the gap this decision closes.

## Consequences

- A pull request waits for the slowest job, currently the browser tests in Firefox at about 10 minutes.
- A job that fails because of the runner, such as a slow download of a browser's dependencies, blocks the merge until it is re-run. It is never a reason to merge without it.
- A new job in the pull request workflow becomes a required check in the ruleset of `main` right after the merge that adds it; required before, every other pull request would wait for it. `scripts/check-required-checks` reminds of it. A renamed job, including the browser names of the matrix, needs the ruleset changed as well, or pull requests wait for a check that never reports.
