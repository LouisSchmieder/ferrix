---
name: ticket
description: Implement one GitHub issue of Ferrix, from the maintainer's decisions to a reviewed pull request.
disable-model-invocation: true
---

Implement issue `#<number>` from the arguments. The steps below run without asking, except where they say to ask. `/epic` runs steps 1 and 3–6 in an implementer agent per ticket and does the rest itself.

## Steps

1. **Read.** `gh issue view <number>`, its epic if it has one, and whatever "Read first" in `CLAUDE.md` names for the work. State the issue's title.

2. **Decisions.** List every non-trivial decision the issue leaves open: design, interaction, wording the user sees, data model, architecture, a new dependency. A decision is trivial when it follows from the issue, an ADR, `docs/` or the existing code. Ask the maintainer about all of them at once, each with a recommendation, before the first change. Done when every open decision has the maintainer's answer, or you have said in one line that there are none.

3. **Branch.** Create `<type>/<number>-<short-name>` from an up-to-date `main`, such as `feat/30-health-endpoint`.

4. **Build.** Test-first with the `tdd` skill, at the seams of the matching level under "Testing" in `docs/architecture.md`; they count as agreed. Ask only if no level fits. A non-trivial decision that comes up on the way is the maintainer's as well: ask it (in `/epic`: name it in the report instead and build the recommended option). Temporary files go to `mktemp`, never to a fixed name: other agents may share the scratchpad.

5. **Pull request.** `scripts/check` passes, then commit, push and open the pull request with `Closes #<number>`. If the issue names anything to do or check after the merge, under any heading, write `Refs #<number>` instead and close the issue once that is done. Start with `Risk area: <name>` if you touched one. `scripts/wait-for-ci` waits for the checks; fix failures until they pass. Tick off the "Done when" items that are met (Workflow step 3).

6. **Report** (in `/epic`, to the coordinator): pull request, commit, CI, the "Done when" items met, every non-trivial decision you made yourself, and problems outside the issue. The work is not reviewed yet: the implementer never reviews its own work.

7. **Review.** A fresh agent reviews the pull request with the prompt in [reviewer.md](reviewer.md). Pass on each finding to whoever fixes it together with the reviewer's proposed fix. An idea of your own goes to the next review as a question, not to the fix as an instruction. A fix that changes production behaviour gets a review of that fix (Workflow step 5).

8. **Ready.** Mark the pull request ready when the last review has nothing blocking, CI passes on its head, and the maintainer has decided every decision from steps 4 and 6 and every decision the reviewer named.

Before asking for a new issue about a problem outside this one, search the open issues with `gh issue list --search`.
