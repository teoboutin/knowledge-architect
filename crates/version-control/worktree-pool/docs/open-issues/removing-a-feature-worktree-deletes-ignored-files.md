---
kind: defect
---
# Removing a feature worktree silently deletes ignored files

We tell people to retire a feature worktree with `git worktree remove`, and
`design@worktree-pool@feature-worktree-verb` says that Git refuses where uncommitted
content remains. That holds for modified and untracked files. Git removes ignored files
without a word, and edits hidden by `assume-unchanged` or `skip-worktree`. Tried with
git 2.53.0.

An ignored file is mostly build output. It can also be local settings or notes
someone meant to keep.

## What to consider

The step in Contribute could ask to look at `git status --ignored` first. A verb of
the pool that lists what would go is the larger answer. See whether anyone
has lost something this way before building it.
