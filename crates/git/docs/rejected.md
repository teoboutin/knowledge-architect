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

### An option of each operation that reads an index, naming the index its caller chooses `##index-named-by-the-caller`

`live`. Each operation that reads an index would take an option naming one, set by its caller, the checker passing the
index `GIT_INDEX_FILE` names, so the library itself would keep no variable. It was the named fallback of the write side,
to be taken only if building trees without an index cost more than one function, which the build showed it does not. It
is kept for a later command that needs an index of its own: such a command would reopen it. The argument it stands on,
which no head records, is that `git` has no reason to assume every call runs inside a pre-commit hook, which
`issue@check@no-head-argues-that-the-checker-runs-from-a-pre-commit-hook` holds. It would change an interface others
consume, the signatures of the operations that read an index.

### A scripted `git rebase -i` replays the commits `##scripted-rebase-replays-the-commits`

`live`. A rebase runs the project's `pre-rebase` and `post-rewrite` hooks, which githooks(5) lists
as called by `git rebase`; it reads its todo through a sequence editor, which git-config(1) says
"is meant to be interpreted by the shell"; and a run killed between two steps leaves a stopped
rebase in the repository. A merge per commit runs none of these. The rebase's one advantage, a run
that resumes after a stop, gains nothing over the triocfd tool it replaces: its driver aborts the
rebase on every exit path but a killed run, and its guarded commands do not resume after a stop,
as `path@git@docs/grounding/triocfd.md` reads its source.

### `git replay` replays the commits `##git-replay-replays-the-commits`

`live`. It appeared in git 2.44, per the release notes read in `path@git@docs/grounding/git.md`,
and `git replay -h` on git 2.53.0 opens its usage line with "(EXPERIMENTAL!)": a published tool
would rest on an interface git does not hold stable, and would need a floor above 2.40.
