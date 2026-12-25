---
kind: defect
---
# Two branch names share one feature worktree directory once the first one's worktree is removed

`worktree feature` writes each `/` of a branch as `+` in the name of the directory, and Git accepts `+` in a branch name. So `feat/x` and
`feat+x` both give `features/feat+x`. While the first worktree exists, the second name is refused. After `git worktree remove`,
`worktree feature feat+x` succeeds in the same directory.

Whoever reads that path later can take the work of one branch for that of the other. `klarch transcript list --branch feat+x` also keeps the sessions
that worked in the worktree of `feat/x`, per `design@transcript@branch-sessions-by-git-branch-or-worktree`, and a review before a
merge finds a branch's sessions that way.

A reviewer constructed the case.

## Leads

Both change `design@worktree-pool@feature-worktree-verb`, and nobody has chosen.

- Give every branch a directory name of its own, for example by escaping `+` itself.
- Refuse a branch whose directory name another branch already had.
