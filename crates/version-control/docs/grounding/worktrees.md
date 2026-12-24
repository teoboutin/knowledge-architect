# What linked worktrees keep, copy and leave behind

We ran these on Linux with Git 2.43.0 and 2.53.0. material/worktree-facts.sh runs
them again. The letters in brackets are its labels.

## What does a forced checkout leave of an unfinished operation? `subject:unfinished-operations`

`git checkout --force --detach <commit>` puts the files and the index back. It
does not always end what was going on.

### It ends a merge, and leaves a rebase

| Under way | After the checkout |
| --- | --- |
| A merge, or a cherry-pick or revert of one commit | Gone |
| A rebase | Still under way |
| A cherry-pick of several commits | The rest of the series is still waiting |
| A bisect | Still under way |

With an `index.lock` left by a killed process, the checkout fails. (S1, S3)

A `git merge --autostash` that stops on a conflict keeps the edit beside the
worktree. The checkout then adds it to the stash, which all worktrees share. (S5)

### `git worktree remove --force` works in all of them

A stale `index.lock` does not stop it either. (S2, S3)

## What does a new worktree inherit? `subject:what-a-new-worktree-copies`

### Settings made for one worktree are copied

`git config --worktree` keeps a setting for one worktree. `git worktree add`
copies the settings of the worktree it runs in, and a sparse checkout with
them. So in a sparse clone every new worktree is sparse. (C1, C2)

### It accepts an empty directory

`git worktree add` uses an existing empty directory. Checking that a path is
free does not keep two processes from choosing the same one. (A4)

### A failed `add -b` can leave its branch

Git creates the branch first. If the path then turns out to hold a file, or ends in
`/@`, the command fails and the branch stays. (A5, A6)

### A name opening with a dash can rename your branch

`git worktree add -b -M -- <path> <commit>` hands `-M` to `git branch`. The command
fails, and the current branch has been renamed to the commit's id.
(material/rewriting-facts.sh, W1)

## What happens to the record of a worktree whose directory is gone? `subject:worktree-records`

### Only the named worktree need be touched

| Command on a path whose directory was deleted | Result |
| --- | --- |
| `git worktree add` | Refused |
| `git worktree add --force` | Accepted, unless the worktree is locked |
| `git worktree remove` | Drops the record |

`git worktree prune` drops the record of every absent worktree instead, per
`grounding@version-control@when-an-unreferenced-commit-goes`. (A1 to A3)

### A removal that fails can still forget

When a directory inside cannot be deleted, `git worktree remove --force` exits
255. The record is gone and the files stay, with nothing pointing to them. (D1)

### A record can outlive its worktree

`git clean -ffdx` deletes a worktree nested inside the one it cleans, and leaves
its record. (N1)

## Is `git worktree lock` a lock between two processes? `subject:worktree-lock`

### It protects the worktree, and does not choose a winner

Git writes the reason into a file named `locked` in the worktree's Git
directory. `git worktree remove` then refuses unless `--force` is given twice,
and `git worktree prune` keeps the record.

A second `git worktree lock` is refused. That says nothing of two that run at
once. We take the command to look for the file first and write it afterwards, so that both
could succeed, but we did not reproduce that. Creating the file exclusively
gives one winner in any case.
