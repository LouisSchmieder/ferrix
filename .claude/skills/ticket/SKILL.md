---
name: ticket
description: Implement one GitHub issue of Ferrix, from the maintainer's decisions to a reviewed pull request.
argument-hint: "#<number>"
disable-model-invocation: true
---

Implement issue `#<number>` from the arguments. The steps below run without asking, except where they say to ask. `/epic` runs steps 1 and 3–6 in an implementer agent per ticket, which cannot reach the maintainer: there, every "ask" below becomes an entry in the report of step 6.

## Steps

1. **Read.** `gh issue view <number>`, its epic if it has one, and whatever "Read first" in `CLAUDE.md` names for the work.

2. **Decisions.** List every non-trivial decision the issue leaves open: design, interaction, wording the user sees, data model, architecture, a new dependency. A decision is trivial when it follows from the issue, an ADR, `docs/` or the existing code. Ask the maintainer about all of them at once, each with a recommendation, before the first change. Done when every open decision has the maintainer's answer, or you have said in one line that there are none.

3. **Branch.** `git fetch origin`, then create `<type>/<number>-<short-name>` from `origin/main`, such as `feat/30-health-endpoint`.

4. **Build.** Test-first with the `mattpocock-skills:tdd` skill, at the seams of the matching level under "Testing" in `docs/architecture.md`; they count as agreed. Ask only if no level fits; in `/epic`, stop before the pull request and report it. Levels that run in CI only are verified in step 5. A non-trivial decision that comes up on the way is the maintainer's as well: ask it at once (in `/epic`, build the recommended option). Temporary files go to `mktemp`, never to a fixed name: other agents may share the scratchpad.

5. **Pull request.** `scripts/check` passes, then commit, push and open a draft pull request with `Closes #<number>`. If the issue names anything to do or check after the merge, under any heading, write `Refs #<number>` instead and close the issue once that is done. Start with `Risk area: <name>` if you touched one. `scripts/wait-for-ci` waits for the checks; fix failures until they pass. Tick off the "Done when" items that are met (Workflow step 3). A fix after a review repeats `scripts/check`, the push, `scripts/wait-for-ci` and the ticking.

6. **Report** the problems you found outside the issue. For each, search the open issues with `gh issue list --search` first and name a matching issue instead of asking for a new one. In `/epic`, the report goes to the coordinator and also names the pull request, commit, CI, the "Done when" items met and every non-trivial decision you made yourself; used alone, the problems go into the final message to the maintainer. The implementer never reviews its own work.

7. **Review.** A fresh agent reviews the pull request with the prompt in [reviewer.md](reviewer.md). Pass on each finding to whoever fixes it together with the reviewer's proposed fix. An idea of your own goes to the next review as a question, not to the fix as an instruction. A fix, including one that follows from the maintainer's answer to a decision, gets a review of that fix if it changes production behaviour (Workflow step 5).

8. **Show.** When the last review has nothing blocking and the maintainer has decided every open decision, show the maintainer the change, built from the head of the pull request, and wait for the OK. Keep it to what fits on one screen:
   - What is different now, in two or three sentences, without code.
   - **UI:** a link to a running server or, for components, to the design book ("Run" and "Design book" in `README.md`), and up to seven steps: what to click and what should happen. Open every link and take every step yourself first. Build both in the ticket's worktree. The server uses a database of its own, never the development database, with the sample data and sign-in the steps need: `docker compose exec -T postgres createdb --username=ferrix ferrix_demo_<number>`, then `FERRIX_DATABASE_URL` with that name and `FERRIX_LISTEN_ADDRESS=127.0.0.1:0`; its log names the port. For the design book, `python3 -u -m http.server --bind 127.0.0.1 --directory target/design-book 0` prints the port.
   - **No UI:** a command the maintainer can run, with its real output, and the output before the change if there was one. For documentation, links to the changed sections on the branch.

   A wish that changes something goes through steps 5 and 7 again, and then show only what is new. After the OK, or when the work ends without one, stop the server and drop its database with `dropdb` in the same way.

9. **Ready.** Mark the pull request ready when the maintainer has given the OK of step 8, nothing they saw has changed since, they have decided every decision from steps 4 and 6 and every decision the reviewer named, the last review has nothing blocking, and CI passes on its head.
