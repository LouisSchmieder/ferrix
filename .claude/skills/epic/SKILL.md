---
name: epic
description: Implement all tickets of a Ferrix epic with parallel implementer agents, one branch and one pull request per ticket.
disable-model-invocation: true
---

Implement the tickets of epic `#<number>` from the arguments. You are the coordinator: implementer agents build the tickets by `.claude/skills/ticket/SKILL.md`, and you do its steps 2, 7 and 8 for each of them. There is no integration branch: every ticket gets its own branch from `main` and its own pull request, and only the maintainer merges.

## Steps

1. **Plan.** Read the epic and its tickets (`gh issue view`). The **frontier** is every open ticket whose blockers are merged. Tickets on the frontier run at the same time; cut them so that files they share only get additions, and tell each implementer which tickets run beside it.

2. **Decisions.** Do step 2 of `/ticket` for every ticket on the frontier, in one round of questions, before starting any of them. Each new frontier gets its own round.

3. **Implement.** Start one implementer agent per ticket in the background, each in a worktree of its own. Its prompt names the issue, the maintainer's decisions, the tickets beside it, and that it follows steps 1 and 3–6 of `.claude/skills/ticket/SKILL.md` and leaves the pull request a draft.

4. **Review.** When an implementer reports, do steps 7 and 8 of `/ticket`. Ask the maintainer about the decisions the implementer or the reviewer named before marking the pull request ready. A notification that an agent is still waiting, without a report, needs no message to the maintainer.

5. **Merge.** After the maintainer merges a pull request, have the open pull requests that conflict rebased onto `main`, and a reviewer check the conflict resolution with the next review. Remove the worktree of the merged ticket. Go back to step 1 for tickets the merge unblocked.

6. **Close.** When every ticket is closed, check the epic's "Done when" items, tick off those that are met, and report what is left. The maintainer closes the epic.
