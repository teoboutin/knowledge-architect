# Rejected designs — git

The designs the Component git did not keep, each with the reason it was not kept. Each is cited by the
design heads of `register@git@design` whose argument covers it. An entry stays `live` while its
reason holds, and is marked `void` when it no longer does.

### Every git variable of the caller's environment removed, `GIT_INDEX_FILE` included `##every-git-variable-dropped`

`live`. Git would then always find the repository and its index from the project's directory. It
lost to a measurement with git 2.53.0, a pre-commit hook printing `env | grep '^GIT_'`: under
`commit -a` and `commit <paths>`, `GIT_INDEX_FILE` names a lock file holding the tree the commit
records, while `.git/index` still holds what was staged before, so `check --staged` run from the
hook would judge another tree than the commit's.

### The lock of a worktree written by the tool that uses it, under git's common directory `##worktree-lock-written-by-its-caller`

`live`. A tool such as `worktree-pool` would write a worktree's `locked` file itself, at a path it
derives under git's common directory. It was not kept because the file's name and its directory
are git's administrative layout, which only the library that owns git knows, so the layout would
be known in two crates, and "lock this worktree" is an operation in git's terms, which
`principle@an-operation-in-git-s-terms-is-the-library-s` gives to the library; adopting it removes
`lock_worktree`, `worktree_lock_holder` and `unlock_worktree` from the library's interface.
