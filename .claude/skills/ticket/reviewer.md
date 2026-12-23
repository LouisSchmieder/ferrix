# Review prompt

Start the reviewer as a fresh agent with this prompt, filled in. For the review of a fix or of a rebase, name the commits, or the conflict resolution, and ask it to review only those.

> Review pull request #<pr> of Ferrix against issue #<number> (`gh issue view <number>`), `docs/architecture.md`, the ADRs in `docs/adr/`, `CODING_STANDARDS.md` and `CLAUDE.md`. Read the diff with `gh pr diff <pr>`; the branch is checked out in <worktree>, which you may build and test in but not edit. Put files of your own under a directory from `mktemp -d`.
>
> Stay read-only: no edits, no comments on the pull request, no changes to issues. Before asking for a new issue, search the open ones with `gh issue list --search`.
>
> Report blocking findings first, then nits, each with file and line, the problem and a proposed fix. Name every non-trivial decision the pull request makes that does not follow from the issue, an ADR, `docs/` or the existing code: design, interaction, wording the user sees, data model, architecture, a new dependency. Say plainly if nothing blocks.
