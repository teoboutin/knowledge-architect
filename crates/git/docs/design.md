# Design — git

How the `git` crate wraps git, and why. Each level-three heading is one
decision with its standing argument.

## Asking git

### Every git invocation of the library is an `Invocation`, run by `Invocation::run`, the one owner of the process `##git-is-asked-through-invocation`

`Invocation`, its `run`, `git` and `REPOSITORY_VARIABLES` sit in one module,
`path@git@src/invocation.rs`, with the decoders and the path spellings the operations share. Every
operation of the library builds an `Invocation` and reads its answer, so `Invocation::run` is the
one place that spawns git and sets its environment, and the environment it sets reaches every
invocation: the pin of `design@git@per-user-ignore-file-pinned` and the removal of
`design@git@repository-variables-dropped`. No module but `invocation` names `std::process`, which
`grep -rnE 'Command::new|process::' crates/git/src/` shows: it matches that module alone. Why git
is wrapped by a crate of its own is `design@knowledge-architect@git-crate`. That the checker's
library asks git through this crate alone is the checker's decision,
`design@knowledge-architect@checker-asks-git-through-the-crate`.

The nearest rival, an operation that spawns git itself, reads an environment `Invocation::run`
does not set, so a pin or a removal that every invocation needs misses that operation.

### The library's operations sit in modules by domain beside the module of `Invocation` `##operations-in-modules-by-domain`

The questions about a repository, the listings and the ignore questions, the reads of history, the
snapshot of a tree and the worktree operations each sit in a module of their own beside
`path@git@src/invocation.rs`, and each asks git through `Invocation`, per
`design@git@git-is-asked-through-invocation`.

The nearest rival keeps every operation in the one module that owns `Invocation`, so that the set
of things the library asks git is read in one file. It loses because no such read exists: one
module holding the operations of four domains grew past what a session reads whole in one pass,
the size signal of `design@agent-skills@module-split-guidelines`, while a module per domain is
read whole, and the property the rival guards, one owner of the process and of its environment,
holds of `Invocation::run` wherever the operations sit. The earlier works that kept one module
replaced one call per site, where a move mixed with those edits hides them; this split moved the
items alone, in commits that added no operation, before the worktree operations were written.

**Relies on:**

- `design@git@git-is-asked-through-invocation`

### Every git invocation runs with the per-user ignore file pointed at the null device `##per-user-ignore-file-pinned`

**The per-user ignore file is pinned away.** `core.excludesFile` lives in a developer's home and
is no part of any project, so every invocation runs with it pointed at the null device: a line
there would otherwise take an untracked live document out of every check on one clone and not on
another. What still decides the walk beside the tree's own ignore files is git's per-clone exclude
file, which git offers no way to pin, and that is what
`tripwire@model@walked-count-differs-between-machines` is left guarding, until the check of
`issue@model@the-walk-does-not-report-what-the-per-clone-exclude-file-removes` reports the files it
alone removes from the walk.

### Git answers about the repository the project's directory lies in, whatever the caller's environment names `##repository-variables-dropped`

Every invocation removes from its environment the variables that point git at another
repository's files, `GIT_DIR`, `GIT_WORK_TREE`, `GIT_COMMON_DIR`, `GIT_OBJECT_DIRECTORY` and
`GIT_ALTERNATE_OBJECT_DIRECTORIES`, the members of `git rev-parse --local-env-vars` that select a
repository, its work tree or its object store. It keeps the list's other members, the
configuration among them, and `GIT_INDEX_FILE`, per `design@git@index-file-variable-kept`. So git
finds the repository from the project's directory, as `design@model@git-supplies-the-walk` reads it,
and a run judges the project's own tree, which `goal@documentation-stays-consistent` needs of a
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
`goal@serves-one-kind-of-project` asks that a target project be a git
repository, which this head reads as a `.git` at or above the project's directory, where git's own
search finds it. Such a project is outside a worktree to the checker here, an error per
`design@git@failed-git-is-an-error`, and so is a pre-commit hook's run in it.

**Relies on:**

- `design@model@git-supplies-the-walk`

### `GIT_INDEX_FILE` is the index every command reads, so a pre-commit hook judges the tree its commit records, and an operation that belongs to no commit refuses it `##index-file-variable-kept`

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
`index --staged` then `check --staged` over an entry staged without its index. Git 2.36, the floor
of `design@git@git-floor-for-commit-trees`, was not measured.

Dropping the variable with the others, `rejected@git@every-git-variable-dropped`, lost to that
measurement. Refusing to run with it set leaves a pre-commit hook unable to run the checker at all,
since git gives the hook the variable every time, and that hook is where git runs a command on the
tree `design@check@staged-tree-source` has `check --staged` judge, before the commit exists. That a
project can run the checker from that hook is argued by no head, which
`issue@check@no-head-argues-that-the-checker-runs-from-a-pre-commit-hook` holds.
An operation that belongs to no commit refuses to run while the variable is set, before it runs
anything: no commit's tree is judged by it, so keeping the variable serves nothing there, and the
index it names is another's. `init` refuses it, in `path@create@src/command.rs`: with the variable
set git would list and stage the project it writes through an index no commit of that project
records. So does each worktree operation of `path@git@src/worktree.rs`: under a commit hook the
variable names the index of the commit being made, against which a `checkout` and a `clean` in
another worktree would run.

For the worktree operations, refusing over dropping the variable for them, as the repository
variables are dropped, which no goal ranks: the session ranked a loud refusal of a run under a
hook, or with the variable set on purpose, above a run that silently ignores a variable its caller
set. The other rival is an option of each operation that reads an index, set by its caller, with
the library keeping the variable for the checker: it would let a caller name an index for a
worktree operation, which no caller needs: the one caller of the worktree operations,
`worktree-pool`, runs each in a slot, which belongs to no commit.

**Relies on:**

- `design@check@staged-tree-source`

### A listed path is read as git's bytes, never decoded `##a-path-is-bytes`

**A path is bytes, not text.** The `-z` output is split on NUL and turned into paths byte for
byte. A name holding a byte no UTF-8 decoding accepts is legal here, and decoding it lossily
produces a path nothing on disk answers to — so the file leaves every check, and where nothing
reports the failed read the run stays green, against `goal@documentation-stays-consistent`: a tree
that passes the checker conforms, in the texts the checker reads, to every rule it holds. That is
the failure `design@model@git-supplies-the-walk` exists against.

Outside Unix the code diverges: `as_path` of `path@git@src/invocation.rs` decodes a listed name, and
`issue@git@paths-are-decoded-outside-the-listings` holds the defect.

### On Windows a path is named to git with `/` `##paths-to-git-with-slashes`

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

### Reading a commit's tree needs git 2.36 `##git-floor-for-commit-trees`

**Reading a commit's tree needs git 2.36.** `cat-file --batch -z` takes its requests
NUL-terminated, and a tracked filename may hold a newline: under the newline-terminated input
such a name is two requests, git answers both, and every later answer is paired with the wrong
path while the map still comes back full. An older git refuses the flag loudly, which is an error
with git's own reason.

### A git invocation a verdict depends on that fails is an error carrying git's reason, never an empty answer `##failed-git-is-an-error`

**No `git`, or no worktree, is an error carrying the reason**, per
`principle@failed-git-or-cargo-is-an-error`: never an empty walk. **Every invocation a verdict
depends on fails that way**: the listing, the tracked-and-ignored listing and the `check-ignore`
batch, each carrying git's own stderr, whatever the reason. The checker's commands give that error
the code 2, a command that could not run, per `principle@exit-code-ladder`. The two invocations that
degrade instead are `last_changed`, which fills a listing's convenience column and moves no verdict:
where git answers nothing the column shows `-`; and `main_worktree_path`, which adds a root to what
`transcript` lists.

**Relies on:**

- `principle@failed-git-or-cargo-is-an-error`

## What the library offers

### The library depends on no crate that brings the model's parse into a tool's build, and reads no project document through that parse `##the-library-brings-no-parse-of-the-model-into-a-tool-s-build`

`path@git@Cargo.toml` declares no dependency on a crate of knowledge-architect, and no function of
the library reads a project's documents, the manifest among them. The nearest rival, a library that
reads the manifest to find a project's root, puts the model's parse into the build of every tool
that needs git: the cost of the checker's dependencies in that build, which
`design@knowledge-architect@git-crate` argues the crate apart to avoid. No test holds the absence of
the dependency: the two tests of `path@testing@tests/dependency_rules.rs` judge the tools over the
record and the crate `testing`, and neither reads this crate. Whether the library also knows nothing
of the workflow is argued by no head, which
`issue@git@whom-the-git-library-serves-and-why-no-tool-wraps-git-have-no-argued-head` holds.

**Relies on:**

- `design@knowledge-architect@git-crate`

### Locking a worktree is a function of the library, though no git command writes its lock `##lease-file-owner`

`lock_worktree`, `worktree_lock_holder` and `unlock_worktree` of `path@git@src/worktree.rs` lock a
linked worktree by an exclusive create of its `locked` file, read the text it holds, and remove it,
in the directory `git rev-parse --git-dir` names in that worktree, so the library never derives the
id git gave the worktree's record. git reads that file as the worktree's lock, as
`git worktree lock --reason` writes it, so `git worktree remove` refuses the worktree unless
`--force` is given twice, and `git worktree prune` keeps its record even where its directory is
gone. "Lock this worktree" is an operation stated in git's terms, so it
is one function of the library however many git commands it takes, zero included, per
`principle@an-operation-in-git-s-terms-is-the-library-s`. The create is exclusive, since
`git worktree lock` checks and then writes, so two callers can both pass its check: a second
`git worktree lock` on a locked worktree fails with exit 128, as running it twice on one linked
worktree shows, and that refusal says nothing of two that run at once.

The nearest rival, the caller writing the file under the common directory itself, puts the
knowledge of git's administrative layout outside the library that owns git:
`rejected@git@worktree-lock-written-by-its-caller`.

**Relies on:**

- `principle@an-operation-in-git-s-terms-is-the-library-s`
