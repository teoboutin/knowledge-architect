# Worktrees

## Which worktree operations are here, and which are the pool's? `subject:slot-operations`

The pool and the feature worktrees both need worktrees made, checked and
removed. The library knows how Git does it. The pool decides which worktree is
whose, and what may be deleted.

### Two sets, because one kind can be thrown away

| Module | For | How careful |
| --- | --- | --- |
| `path@git@src/worktree.rs` | Any worktree | `remove_worktree` passes no `--force`, so Git refuses to remove one that holds changes |
| `path@git@src/worktree/slot.rs` | A detached worktree that its caller knows to be disposable | Resets, cleans and removes with whatever is in it |

A single set with a flag would let any caller of a general operation throw work away by
passing the wrong value.

### What Git makes necessary in the second

- Reset the index before the checkout. A forced checkout leaves an edited file
  marked `skip-worktree` alone, per
  `grounding@version-control@what-git-overwrites-silently`.
- Delete the traces of a rebase, a series of picks and a bisect, which outlive a
  forced checkout, per `grounding@version-control@unfinished-operations`.
- Clean with `-x` for ignored files and a second `-f` for repositories inside.
  The build is spared by one pattern, tied to the top of the worktree. Without that it
  would spare every directory of that name.
- Remove with a single `--force`. A second one would remove a worktree that
  someone has just locked.

### The lock is written here too

Locking a worktree is in Git's terms, although we write its `locked` file
ourselves. `git worktree lock` gives no winner when two processes try at once, per
`grounding@version-control@worktree-lock`. The pool uses it as a lease, per
`design@worktree-pool@slot-lease`.

- `relies-on` `grounding@version-control@unfinished-operations`
- `relies-on` `grounding@version-control@worktree-lock`
