# Asking git

## Every git invocation of the library is an `Invocation`, run by `Invocation::run`, the one owner of the process `subject:git-is-asked-through-invocation`

`Invocation`, its `run`, `git` and `REPOSITORY_VARIABLES` sit in one module,
`path@git@src/invocation.rs`, with the decoders and the path spellings the operations share. Every
operation of the library builds an `Invocation` and reads its answer, so `Invocation::run` is the
one place that spawns git and sets its environment, and the environment it sets reaches every
invocation: the pin of `design@git@per-user-ignore-file-pinned` and the removal of
`design@git@repository-variables-dropped`. No module but `invocation` names `std::process`, which
`grep -rnE 'Command::new|process::' crates/version-control/git/src/` shows: it matches that module alone. Why git
is wrapped by a crate of its own is `design@knowledge-architect@git-crate`. That the checker's
library asks git through this crate alone is the checker's decision,
`design@knowledge-architect@checker-asks-git-through-the-crate`.

The nearest rival, an operation that spawns git itself, reads an environment `Invocation::run`
does not set, so a pin or a removal that every invocation needs misses that operation.

## The library's operations sit in modules by domain beside the module of `Invocation` `subject:operations-in-modules-by-domain`

The questions about a repository, the listings and the ignore questions, the reads of history, the
snapshot of a tree, the worktree operations, the objects, the refs and the rewrites each sit in a
module of their own beside `path@git@src/invocation.rs`, and each asks git through `Invocation`,
per `design@git@git-is-asked-through-invocation`. The objects, the refs and the rewrites are three
domains, since each is read against a reference of its own: the raw format of a commit object and
of a tree, the compare-and-swap of `update-ref` and the reflog, and the replay of a range composed
of both. One module for all three would hold three references, the first signal of
development guidance; one module for the whole write side, its reads
included, would put the reads of history and the questions about a repository outside the modules
of their domains.

The nearest rival keeps every operation in the one module that owns `Invocation`, so that the set
of things the library asks git is read in one file. It loses because no such read exists: one
module holding the operations of every domain is a file a session cannot read whole in one pass,
the size signal of development guidance, as a read of the modules of
`path@git@src/` joined into one file, cut short by size, shows again, while a module per domain is
read whole, and the property the rival guards, one owner of the process and of its environment,
holds of `Invocation::run` wherever the operations sit.

- `relies-on` `design@git@git-is-asked-through-invocation`

## Every git invocation runs with the per-user ignore file pointed at the null device `subject:per-user-ignore-file-pinned`

**The per-user ignore file is pinned away.** `core.excludesFile` lives in a developer's home and
is no part of any project, so every invocation runs with it pointed at the null device: a line
there would otherwise take an untracked live document out of every check on one clone and not on
another. What still decides the walk beside the tree's own ignore files is git's per-clone exclude
file, which git offers no way to pin, so two machines running one commit can still walk a
different set of files, both runs green. That case shows where the walked-file count CI prints for
a commit, the `walk: n file(s)` line of `design@check@summary-prints-the-walked-file-count`,
differs from a local run's for the same commit, a defect to open naming both counts and both git
versions, until the check of
`issue@model@the-walk-does-not-report-what-the-per-clone-exclude-file-removes` reports the files it
alone removes from the walk.

## Git answers about the repository the project's directory lies in, whatever the caller's environment names `subject:repository-variables-dropped`

Every invocation removes from its environment the variables that point git at another
repository's files, `GIT_DIR`, `GIT_WORK_TREE`, `GIT_COMMON_DIR`, `GIT_OBJECT_DIRECTORY` and
`GIT_ALTERNATE_OBJECT_DIRECTORIES`, the members of `git rev-parse --local-env-vars` that select a
repository, its work tree or its object store. It keeps the list's other members, the
configuration among them, and `GIT_INDEX_FILE`, per `design@git@index-file-variable-kept`. So git
finds the repository from the project's directory, as `design@model@git-supplies-the-walk` reads it,
and a run judges the project's own tree, which `principle@incomplete-verification` needs of a
verdict: with `GIT_DIR` naming another repository, the walk would be that repository's index.

Refusing to run with one of them set leaves the pre-commit hook of a linked worktree unable to
run the checker: git gives that hook a `GIT_DIR` naming the worktree's own git directory, measured
with git 2.53.0 by a pre-commit hook printing `env | grep '^GIT_'`, which the search from the
project's directory finds again. Honouring a repository
variable while refusing one whose git directory differs from the one the project's directory finds
gives this head's result wherever it runs, and refuses the runs where this head reads the project's
own repository.

Honouring the variables where the search from the project's directory finds no repository loses on
two grounds. It lets a stray `GIT_DIR` in a shell outside every repository point the walk at
another repository. And the one project it keeps checkable is a project whose repository git finds
only through these variables, with no `.git` at or above its directory.
For this walk we require Git to discover the repository from the
project directory itself. This keeps repository discovery independent of
the caller's repository selection. Index overrides have separate rules.
A repository reachable only through environment overrides therefore
gets the error described in `design@git@failed-git-is-an-error`.

- `relies-on` `design@model@git-supplies-the-walk`

## `GIT_INDEX_FILE` is the index every command reads, so a pre-commit hook judges the tree its commit records, and an operation that belongs to no commit refuses it `subject:index-file-variable-kept`

Every git invocation keeps `GIT_INDEX_FILE`, and every command runs with it but the operations that belong to no commit, below: it is the index `git commit` records, so
`check --staged`, which judges the tree the next commit records per
`design@check@staged-tree-source`, reads the index it names, and every other command uses the same
index, so a `check` run where the variable is set lists what `git ls-files` lists there. A
pre-commit hook gets it, measured with git 2.53.0 by a hook printing `env | grep '^GIT_'`:
`.git/index`, relative, for a commit of what is staged; the absolute path of `.git/index.lock` for
`commit -a`, and of a `.git/next-index-<pid>.lock` for `commit <paths>`, each holding the tree the
commit records while `.git/index` still holds what was staged before; in a linked worktree, the
absolute path of that worktree's index or its lock, beside a `GIT_DIR` naming the worktree's git
directory, which `design@git@repository-variables-dropped` removes and the search from the
project's directory finds again. A relative value resolves against the top of the work tree, not
git's working directory, measured with `GIT_INDEX_FILE=.git/index git ls-files` from a
subdirectory, so a project in a subdirectory of its repository reads the same index. A plain
commit that concludes a resolved merge gets `.git/index`, as a commit of what is staged does. And
`index --staged`, run from the hook of `commit -a`, stages into the lock file the variable names,
and the commit records what it staged, measured with git 2.53.0 by a hook running
`index --staged` then `check --staged` over an entry staged without its index. Git 2.38, the floor
of `design@git@git-floor-for-commit-trees`, was not measured.

Dropping the variable with the others, so that git would always find the index from the
project's directory, lost to that measurement: under `commit -a` and `commit <paths>`, `.git/index`
still holds what was staged before, so `check --staged` run from the hook would judge another tree
than the commit's. Refusing to run with it set leaves a pre-commit hook unable to run the checker at all,
since git gives the hook the variable every time, and that hook is where git runs a command on the
tree `design@check@staged-tree-source` has `check --staged` judge, before the commit exists. That a
project can run the checker from that hook is argued by no head, which
`issue@check@no-head-argues-that-the-checker-runs-from-a-pre-commit-hook` holds.
An operation that belongs to no commit refuses to run while the variable is set, before it runs
anything: no commit's tree is judged by it, so keeping the variable serves nothing there, and the
index it names is another's. `init` refuses it, in `path@create@src/command.rs`: with the variable
set git would list and stage the project it writes through an index no commit of that project
records. So does each worktree operation of `path@git@src/worktree.rs` and of
`path@git@src/worktree/slot.rs`: under a commit hook the
variable names the index of the commit being made, against which a `checkout` and a `clean` in
another worktree would run. So does `update_worktree`, which brings the index and the working tree
to a rewrite's new tip: under the variable it would bring another index to the new tip while the
repository's own stays at the old one, per `design@git@worktree-brought-to-the-new-tip-after-the-branch-moves`.
So do `worktree_clean` of `path@git@src/repository.rs`, the clean-tree check before a rewrite,
and `untracked_entries` and `hidden_index_entries` beside it, since none belongs to a commit. So does every command of `klarch history`, at the history crate's
entry, per `design@history@every-command-refuses-the-index-file-variable-at-the-entry`.

For the worktree operations, refusing over dropping the variable for them, as the repository
variables are dropped, which no goal ranks: the session ranked a loud refusal of a run under a
hook, or with the variable set on purpose, above a run that silently ignores a variable its caller
set. The other rival is an option of each operation that reads an index, set by its caller, with
the library keeping the variable for the checker: it would let a caller name an index for a
worktree operation, which no caller needs: the one caller of the worktree operations,
`worktree-pool`, runs each in a slot, which belongs to no commit. It would also change the
signatures of the operations that read an index, an interface others consume. A later command that
needs an index of its own reopens it, on an argument no head records, that `git` has no reason to
assume every call runs inside a pre-commit hook, which
`issue@check@no-head-argues-that-the-checker-runs-from-a-pre-commit-hook` holds.

- `relies-on` `design@check@staged-tree-source`

## A listed path is read as git's bytes, never decoded `subject:a-path-is-bytes`

**A path is bytes, not text.** The `-z` output is split on NUL and turned into paths byte for
byte. A name holding a byte no UTF-8 decoding accepts is legal here, and decoding it lossily
produces a path nothing on disk answers to — so the file leaves every check, and where nothing
reports the failed read the run stays green. A reader relying on
`design@check@meaning-of-a-pass` could reasonably believe the check
covered the listed file. See `design@model@git-supplies-the-walk`.

Outside Unix the code diverges: `as_path` of `path@git@src/invocation.rs` decodes a listed name, and
`issue@git@paths-are-decoded-outside-the-listings` holds the defect.

- `relies-on` `design@model@git-supplies-the-walk`

## On Windows a path is named to git with `/` `subject:paths-to-git-with-slashes`

`named_to_git` of `path@git@src/invocation.rs`, private to the crate, spells a path with `/` on Windows, and
gives its text as it is elsewhere. Each function that names a path to git by its text calls it,
`path_bytes`, `object_name` and `ignore_query`, and so do the messages of the crate that print a
project-relative path. On Unix `path_bytes` gives the path's bytes, as
`design@git@a-path-is-bytes` reads them.

Git separates the segments of a path with `/` on every system, and a path that Rust joins holds `\` on
Windows. There `git update-index --index-info` refuses a path holding `\`: `verify_path` of git's
read-cache.c returns `PATH_INVALID` for one in a build for Windows, read at git 2.53.0 and not run. The
nearest rival, the repair of what does not compile there alone, sends that path as it is joined, so
`index --staged`, per `design@check@index-staged-write`, stages nothing there.

The cost, on Windows: a listed name that holds `\` as a character, which a commit made on Linux can hold,
is named to git as another file's, `notes\b.md` as `notes/b.md`, held in
`issue@git@paths-are-decoded-outside-the-listings`.

A pathspec given as an argument keeps the system's spelling, as that of `git_tracks` in
`path@check@src/commands/mod.rs` and of `refuse_ignored` in `path@create@src/command.rs`: git for
Windows normalises `\` there, as read in its source.

- `relies-on` `design@check@index-staged-write`

## Reading a commit's tree needs git 2.38 `subject:git-floor-for-commit-trees`

**Reading a commit's tree needs git 2.38.** `cat-file --batch -z` takes its requests
NUL-terminated, which git's release notes of 2.38.0 give as new in that version: "Operating modes
like "--batch" of "git cat-file" command learned to take NUL-terminated input, instead of
one-item-per-line" (`RelNotes/2.38.0.adoc`, lines 48 and 49, under `/usr/share/doc/git/` in the
Debian package), and a tracked filename may hold a newline: under the newline-terminated input
such a name is two requests, git answers both, and every later answer is paired with the wrong
path while the map still comes back full. An older git refuses the flag loudly, which is an error
with git's own reason.

## A git invocation a verdict depends on that fails is an error carrying git's reason, never an empty answer `subject:failed-git-is-an-error`

**No `git`, or no worktree, is an error carrying the reason**, per
`design@check@failed-git-or-cargo-is-an-error`: never an empty walk. **Every invocation a verdict
depends on fails that way**: the listing, the tracked-and-ignored listing and the `check-ignore`
batch, each carrying git's own stderr, whatever the reason. The checker's commands give that error
the code 2, a command that could not run, per `design@cli@exit-code-ladder`. The three invocations
that degrade instead are `last_changed`, which fills a listing's convenience column and moves no
verdict: where git answers nothing the column shows `-`; `main_worktree_path`, which adds a root to
what `transcript` lists; and the common directory and the branch-name check behind worktree-pool's
`feature_path`, which add to what `transcript --branch` keeps the sessions that worked in the
branch's feature worktree: where git answers nothing the branch is matched on `gitBranch` alone. An exit code by which git answers a question is no failure: `merge_base` answers
`Ok(None)` where `git merge-base` exits 1 with no common commit, `current_branch` answers `Ok(None)`
on a detached HEAD, and `top_level` answers `Ok(None)` outside a work tree, a bare repository
included, by asking `inside_work_tree` first, since `rev-parse --show-toplevel` exits 128 in a bare
repository and outside any repository alike; every other exit stays an error carrying git's reason.
Measured with git 2.53.0, the Debian package: `git rev-parse --show-toplevel` exits 128 in a bare
repository, "fatal: this operation must be run in a work tree", and outside any repository, "fatal:
not a git repository (or any of the parent directories): .git"; `git rev-parse
--is-inside-work-tree` prints `false` in a bare repository, exit 0, and outside any repository exits
128 with the second message. The script, run in a new empty directory:

```sh
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@e GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@e
fresh() { git init -q -b main "$1" && cd "$1" && git config commit.gpgsign false; }
git init -q --bare bare.git; mkdir out
(cd bare.git; git rev-parse --show-toplevel; echo $?; git rev-parse --is-inside-work-tree)
(cd out; export GIT_CEILING_DIRECTORIES=$PWD/..
 git rev-parse --show-toplevel; echo $?; git rev-parse --is-inside-work-tree; echo $?)
```

- `relies-on` `design@check@failed-git-or-cargo-is-an-error`
