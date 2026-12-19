---
kind: defect
---
# The undo a tree-changing rewrite prints overwrites an ignored file at a path the old head tracks

## Summary

After `--apply` of `move-commits` or `squash-scattered`, and where its working-tree update fails,
the rewrite prints an undo, per
`design@history@a-replay-is-undone-by-a-compare-and-swap-and-a-tree-update`: the compare-and-swap
of the branch back to the old head, then `git read-tree -u -m <new> <old>`. That update overwrites
an untracked file an ignore rule covers, at a path the old head tracks and the new tip does not,
with exit 0. The forward update is guarded against the same overwrite by the refusal of
`design@history@a-tree-changing-rewrite-needs-a-clean-tree-and-brings-it-to-the-new-tip`; the undo
carries no guard.

## Details

### What

The overwrite of an ignored file by `git read-tree -u -m` was measured with git 2.53.0 for the
forward update, by the refusal's test `an_ignored_file_the_new_tip_would_overwrite_is_refused` of
`path@history@tests/replay.rs`; the undo runs the same command with its two trees swapped, so the
same holds of it, an inference not measured on the undo itself. The case needs an ignored file
created at such a path between the move and the undo: the update after the move deleted the
tracked file the old head holds there.

A fix could print, before the two commands, a check an agent runs, or have a command of the history
crate run the undo with the refusal the forward update makes.

### Why it matters

The overwritten bytes are held by no commit, the working tree or the index, so the undo loses them,
which `design@knowledge-architect@no-operation-loses-content` forbids, and
`design@knowledge-architect@a-tool-s-writes-lose-nothing-the-project-wrote` gives an ignored file a writer must not
lose.

### What would close it

The undo refusing, or telling the agent to refuse, an untracked entry at a path the old head tracks
and the new tip does not, tested by a mutation of that refusal; or a measurement showing the case
cannot arise.
