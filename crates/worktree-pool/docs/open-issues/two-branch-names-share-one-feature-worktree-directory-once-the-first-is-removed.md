---
kind: defect
---
# Two branch names share one feature worktree directory once the first one's worktree is removed

## Summary

`worktree feature` writes each `/` of a branch as `+` in its worktree's directory name, and git
accepts `+` in a branch name, so `feat/x` and `feat+x` map to one directory. While the first
worktree exists, the exclusive create refuses the second name. Once the first worktree is removed,
`worktree feature feat+x` makes its worktree in the same directory. Every later reader of that path
can then take one branch's work for the other's.

## Details

### What

- `dir_name` in `path@worktree-pool@src/feature.rs` replaces `/` with `+`. Its comment: "`a/b` and
  `a+b` share one directory, whose exclusive create refuses the second".
- Reproduced by the adversarial review of the branch that made a session move into its feature
  worktree by `cd`, in a copy of the mock project `core`: `klarch worktree feature feat/x` made
  `features/feat+x`; after `git worktree remove`, `klarch worktree feature feat+x` exited 0 and
  made the same directory. `git check-ref-format --branch feat+x` prints `feat+x` and exits 0.
- `design@worktree-pool@feature-worktree-verb` states the location, and says nothing of two
  branches whose names map to one directory over time.

### Why it matters

`klarch transcript list --branch` keeps a session whose `cwd` lies in the branch's feature worktree,
per `design@transcript@branch-sessions-by-git-branch-or-worktree`. With a shared directory, `--branch feat+x` keeps
the sessions that worked in the worktree of `feat/x`, as
`issue@transcript@list-branch-lists-a-session-that-did-no-work-on-the-branch` records. The
transcript review finds a branch's sessions by that listing.

### What would close it

A design discussion under `skill@knowledge-architect-design` on
`design@worktree-pool@feature-worktree-verb`: a directory name that no two valid branch names
share, such as an escape of `+` itself, or a refusal of a branch name whose directory name another
branch already had; then built, with a test that makes `feat/x`, removes it, and asks for `feat+x`.
