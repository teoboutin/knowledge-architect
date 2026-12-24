---
kind: defect
---
# `--branch` lists sessions that did no work on the branch, and misses some that did

A review before a merge asks for the sessions of a branch. `--branch` goes by the branch that the
harness wrote on a line, or by the branch's feature worktree. The first is the branch of the checkout at that moment. It does
not say who worked on what. See `design@transcript@branch-sessions-by-git-branch-or-worktree`.

## What happened

- **Listed for nothing.** On 13 November 2026 a session finished in the main checkout after the next one had switched its branch. Six lines of
  1,282 carry the new branch. Three transcript reviewers read that session to rule it out.
- **Missed.** On 3 November a session in another project did all its work from a worktree that was not the
  branch's feature worktree. `list --branch` printed nothing. The reviewer found it with `--containing`.

Both predate the habit of giving each session a worktree of its own. We know of no later case, and the transcripts of these
two are gone.

A third case was built in a test. After the worktree of `feat/x` is removed, `feat+x` can use the same directory. The repair belongs to
`issue@worktree-pool@two-branch-names-share-one-feature-worktree-directory-once-the-first-is-removed`.

## Leads

- Three rules were proposed for the first case, such as counting only lines that the agent's own tools wrote. Each still lists that session. Its
  last calls ran while the checkout had moved.
- For the second, match any worktree that had the branch checked out. Git cannot tell once it is removed.
- `list` could say which of the two signs matched, or how many lines carried the branch.
