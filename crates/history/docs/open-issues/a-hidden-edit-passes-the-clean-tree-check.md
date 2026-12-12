---
kind: defect
---
# An edit to a file marked `assume-unchanged` or `skip-worktree` passes the clean-tree check, and `--apply` fails after the move

## Summary

`move-commits` and `squash-scattered` refuse a working tree that is not clean, read by `git`'s
`worktree_clean`, per `design@history@a-tree-changing-rewrite-needs-a-clean-tree-and-brings-it-to-the-new-tip`. `git status`
does not show an edit to a tracked file whose index entry carries the `assume-unchanged` or the
`skip-worktree` bit, so the plan run passes and exits 0. Where the rewrite changes that file,
`--apply` moves the branch, then `update_worktree` refuses, and the run exits 1 with the backup ref
and the undo printed. No content is lost, but the plan's exit 0 promised an `--apply` that
succeeds, which `design@history@report-before-apply` forbids.

## Details

### What

Measured with git 2.53.0, the Debian package, in a new repository with `GIT_CONFIG_GLOBAL` and
`GIT_CONFIG_SYSTEM` set to `/dev/null`: commit A writes `f`, commit B changes `f`; at A, `f` is
edited and marked with either bit. Then
`git --no-optional-locks status --porcelain -z --untracked-files=all --ignore-submodules=untracked`,
the command `worktree_clean` runs, prints nothing, and `git read-tree -u -m A B`, the command
`update_worktree` runs, exits 128 with "Entry 'f' not uptodate. Cannot merge.", the edit kept. Where
B does not change the marked file, `read-tree` exits 0 and the edit stays: the defect needs the
rewrite to change the file.

The triocfd tool's guards read the two bits with `git ls-files -v`, its guard G4, which the port
does not carry. `git` holds the function that lists the tracked files carrying either bit,
`hidden_index_entries` in `path@git@src/repository.rs`, which the gates' clean gate calls beside
`worktree_clean`; a fix has the rewrite call it too, and refuse each path it lists as it refuses a
dirty path.

### Why it matters

A plan run that exits 0 and an `--apply` that then fails after the branch has moved leave the
agent to run the printed undo, a recovery the plan was meant to make needless, under
`goal@tasks-a-tool-does-better-are-the-tool-s`.

### What would close it

The two bits read before the replay by `hidden_index_entries`, each marked path refused in the plan as
a dirty path is, with a test that marks a file the rewrite changes and asserts the plan's exit 1;
or a decision under `skill@knowledge-architect-design` that keeps the outcome, recorded in the
head on the merge replay.
