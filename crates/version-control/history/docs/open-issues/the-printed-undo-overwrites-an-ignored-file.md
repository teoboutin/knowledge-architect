---
kind: defect
---
# The undo a tree-changing rewrite prints overwrites an ignored file at a path the old head tracks

`move-commits` and `squash-scattered` print an undo after `--apply`, per `design@history@old-head-kept`. Its `git read-tree -u -m <new> <old>`
overwrites an untracked file that an ignore rule covers, if the old head tracks that path and the new tip does not. It exits 0, and no
commit, index or file holds the lost bytes.

To reproduce it, move a branch onto a base that has removed a file and ignores it. The move deletes the file. Create it again with other
content and run the printed undo. (Git 2.53.0)

The rewrite itself refuses the same overwrite on the way forward, per
`design@history@a-tree-changing-rewrite-needs-a-clean-tree-and-brings-it-to-the-new-tip`. The undo has no guard.
`design@version-control@work-worth-protecting` lists this among the ways work can still be lost, and
`design@knowledge-architect@a-tool-s-writes-lose-nothing-the-project-wrote` says that an ignored file must not be.

## Leads

- Print a check for the agent to run before the undo.
- Have a command of ours run the undo, with the refusal of the way forward.
