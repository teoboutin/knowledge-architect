---
kind: defect
---
# A prune of the pool can forget a worktree whose directory is away for the moment

`prune`, and a take that retries, run `git worktree prune`. It drops the record of every
worktree whose directory is missing, not only of slots, and at once. `git gc` does the
same only after three months by default. A worktree on a disk that is not mounted loses its record, and the
directory is no longer a repository when it comes back. In a trial with git 2.53.0
a commit held only by that worktree's detached HEAD was gone after a collection. A branch
would have kept it.

## What to consider

`git worktree remove` already drops the record of a slot it removes. Find out what the
prune is still needed for. Removing the one record that is in the way would leave
the others alone.
