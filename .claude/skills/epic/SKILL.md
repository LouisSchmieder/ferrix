---
name: epic
description: Implement all tickets of a Ferrix epic with parallel implementer agents, one branch and one pull request per ticket.
argument-hint: "#<number>"
disable-model-invocation: true
---

Implement the tickets of epic `#<number>` from the arguments. You are the coordinator: implementer agents build the tickets by `.claude/skills/ticket/SKILL.md`, and you do its steps 2 and 7–9 for each of them. There is no integration branch: every ticket gets its own branch from `main` and its own pull request, and only the maintainer merges.

## Steps

1. **Plan.** Read the epic and its tickets (`gh issue view`). The **frontier** is every open ticket whose blockers are merged; its tickets run at the same time. Find the files that more than one of them will change.

2. **Decisions.** Do step 2 of `/ticket` for every ticket on the frontier, in one round of questions, before starting any of them. If two tickets would have to change the same lines, ask in the same round whether one of them waits. Each new frontier gets its own round.

3. **Implement.** Start one implementer agent per ticket in the background, each in a worktree of its own. Its prompt names the issue, the maintainer's decisions, the tickets beside it and the files they share, which it changes only by adding to them, and that it follows steps 1 and 3–6 of `.claude/skills/ticket/SKILL.md`.

4. **Review.** When an implementer reports, ask the maintainer about the decisions in its report and do step 7 of `/ticket` at the same time. Send findings, answers and the wishes from step 8 that need a change to the ticket's implementer, which fixes them and repeats step 5; review the fix as step 7 says, then do steps 8 and 9. Show each ticket as soon as its review is done, without waiting for the others, and name the ticket with every link. Stop its demo before the implementer changes or rebases the branch, because both use the same `target` directory. A notification that an agent is still waiting, without a report, needs no message to the maintainer.

5. **Merge.** Wait for the maintainer's merges with `gh event listen --resource <pull request URL> --event com.github.pull_request.state.changed.v1`, in the background, one for each open pull request. After a merge, have the implementer of each open pull request that conflicts rebase it onto `main` and mark it a draft again; a fresh reviewer checks only the resolution before it is ready again. The maintainer's OK stays valid unless the resolution changes what they saw; then show that part again. Remove the worktree of the merged ticket. Go back to step 1 for tickets the merge unblocked.

6. **Close.** When every ticket is closed, check the epic's "Done when" items, tick off those that are met, and report what is left. The maintainer closes the epic.
