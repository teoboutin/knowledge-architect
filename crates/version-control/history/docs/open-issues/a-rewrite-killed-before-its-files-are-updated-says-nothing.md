---
kind: observation
---
# A rewrite killed before it updates the files leaves a tree that reverts the new base

`move-commits --onto` moves the branch and then updates the files. When the process and
its Git child are killed between the two, the branch is at the new tip while the
index and the files are at the old one. Nothing was printed. `git status` then shows the
new base's changes reversed and staged, and `git commit -a` in that state deleted them in
a trial. Running the same command again says "nothing to move: the commits are already in place"
and exits 0, since it looks at the commits alone. That can pass for a finished rewrite.

This repairs it, with the newest ref below refs/klarch-history/ as the backup.

```sh
git read-tree -u -m <backup ref> HEAD
```

The window is short, and we know of nobody who met it. Printing the backup ref
before the move would leave a trace. Consider it when the reports of the rewrites
are next changed.
