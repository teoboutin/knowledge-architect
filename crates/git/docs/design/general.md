# Design — git

How the `git` crate wraps git, and why. Each level-three heading is one
decision with its standing argument.

## Asking git `group:asking-git`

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

**Relies on:**

- `design@git@git-is-asked-through-invocation`

### Every git invocation runs with the per-user ignore file pointed at the null device `##per-user-ignore-file-pinned`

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

### Git answers about the repository the project's directory lies in, whatever the caller's environment names `##repository-variables-dropped`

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
`assumption@git-development` asks that a target project be a git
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

**Relies on:**

- `design@check@staged-tree-source`

### A listed path is read as git's bytes, never decoded `##a-path-is-bytes`

**A path is bytes, not text.** The `-z` output is split on NUL and turned into paths byte for
byte. A name holding a byte no UTF-8 decoding accepts is legal here, and decoding it lossily
produces a path nothing on disk answers to — so the file leaves every check, and where nothing
reports the failed read the run stays green, against `principle@incomplete-verification`: a tree
that passes the checker conforms, in the texts the checker reads, to every rule it holds. That is
the failure `design@model@git-supplies-the-walk` exists against.

Outside Unix the code diverges: `as_path` of `path@git@src/invocation.rs` decodes a listed name, and
`issue@git@paths-are-decoded-outside-the-listings` holds the defect.

**Relies on:**

- `design@model@git-supplies-the-walk`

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

**Relies on:**

- `design@check@index-staged-write`

### Reading a commit's tree needs git 2.38 `##git-floor-for-commit-trees`

**Reading a commit's tree needs git 2.38.** `cat-file --batch -z` takes its requests
NUL-terminated, which git's release notes of 2.38.0 give as new in that version: "Operating modes
like "--batch" of "git cat-file" command learned to take NUL-terminated input, instead of
one-item-per-line" (`RelNotes/2.38.0.adoc`, lines 48 and 49, under `/usr/share/doc/git/` in the
Debian package), and a tracked filename may hold a newline: under the newline-terminated input
such a name is two requests, git answers both, and every later answer is paired with the wrong
path while the map still comes back full. An older git refuses the flag loudly, which is an error
with git's own reason.

### A git invocation a verdict depends on that fails is an error carrying git's reason, never an empty answer `##failed-git-is-an-error`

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

**Relies on:**

- `design@check@failed-git-or-cargo-is-an-error`

## What the library offers `group:what-the-library-offers`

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
`design@knowledge-architect@an-operation-in-git-s-terms-is-the-library-s`. The create is exclusive, since
`git worktree lock` checks and then writes, so two callers can both pass its check: a second
`git worktree lock` on a locked worktree fails with exit 128, as running it twice on one linked
worktree shows, and that refusal says nothing of two that run at once.

The nearest rival, the caller writing the file under the common directory itself, puts the
knowledge of git's administrative layout outside the library that owns git.

**Relies on:**

- `design@knowledge-architect@an-operation-in-git-s-terms-is-the-library-s`

### A disposable detached worktree is checked, reset, cleaned and removed by operations of its own, apart from the general worktree operations `##slot-operations`

`path@git@src/worktree/slot.rs` holds the operations on a worktree its caller has verified to be
disposable and detached. Each is stated in git's terms, so each is a function of the library, per
`design@knowledge-architect@an-operation-in-git-s-terms-is-the-library-s`; the decision that a worktree is
disposable, and the checks of ownership and lease behind it, are the caller's.

| Function | What it does to the worktree |
| --- | --- |
| `slot_admin` | Returns the private Git directory after refusing a redirected or attached checkout, per-worktree configuration, an unfinished merge, rebase, cherry-pick, revert or bisect, a Git lock and a sparse checkout |
| `reset_detached_slot` | Resets the index where it hides entries, then checks the commit out detached with force, so the index and the tracked files match the commit |
| `clean_slot` | `git clean -ffdx` over the whole worktree, sparing one anchored and escaped pattern, the project's `target/`, then refuses if anything else is left |
| `remove_slot` | `git worktree remove` with `--force` given once |

Each choice serves one fact of git, measured or documented:

- A forced checkout leaves a modified entry marked `skip-worktree` in place, as a probe in a
  temporary repository showed, so the index's hidden entries are reset before it.
- `-x` reaches ignored files and the second `-f` nested repositories. The exclusion is an ignore
  pattern, so it is anchored with `/` and its glob characters escaped: otherwise it would spare
  every directory of that name, or paths its prefix matches as a glob. The dry run after the clean
  holds the result rather than the pattern's reading.
- The clean removes the four variables that change how git reads a pathspec, as `clean_untracked`
  does, since its pathspec `:/` means the whole worktree only under git's default magic.
- git removes a locked worktree only under a second `--force`. One `--force` deletes the
  worktree's edits and keeps the lease of `design@git@lease-file-owner` binding, so a caller that
  leases the worktree after the remover's check still wins.
- `slot_admin` refuses an index or HEAD lock, and no step forces past a lock. Each operation
  refuses `GIT_INDEX_FILE`, per `design@git@index-file-variable-kept`.

The general operations of `path@git@src/worktree.rs` keep their conservative contracts for other
callers: `clean_untracked` deletes no ignored file, and `remove_worktree` passes no `--force`. A
feature worktree holds durable work, so no caller applies a slot operation to it. The nearest
rival widens the general operations instead, which would give every caller of a worktree
operation the slot's disposal.

**Relies on:**

- `design@knowledge-architect@an-operation-in-git-s-terms-is-the-library-s`
- `design@git@lease-file-owner`
- `design@git@index-file-variable-kept`

## The write side `group:the-write-side`

### A commit is rewritten from its raw object, every byte kept but what the rewrite changes `##commits-rewritten-from-the-raw-object`

`read_commit_object` of `path@git@src/objects.rs` reads a commit's stored object, and `CommitObject::rewritten` gives the
object with its `tree` and `parent` lines replaced and, for a reword, its message: every other header is copied as its own
bytes, the `encoding` header and an unknown header among them, and the message of a commit not reworded is kept byte for
byte. `write_commit_object` writes the object by `git hash-object -t commit -w`, and `replay` and `fold` write each new
commit so, from the replayed commit's object, with its tree, its parent and, for a fold's target, its message replaced.
A commit whose tree, parents and message
do not change comes back as itself, and keeps its id and its signature. The nearest rival, `git commit-tree`, takes a
tree, parents and a message, per its documentation, and writes the other headers from the environment and the
configuration, so a rewrite through it would drop or change the headers the old commit held. A commit's message is read
from the raw object, never through `%B`, which appends a newline and transcodes from the `encoding` header. Measured with
git 2.53.0, the Debian package: a message `base` prints `base\n\n` through `%B`, and a message `caf\xe9` under
`encoding ISO-8859-1` prints `caf\xc3\xa9\n\n`, where `git cat-file commit` gives the stored bytes. The script, run in a
new empty directory:

```sh
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@e GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@e
fresh() { git init -q -b main "$1" && cd "$1" && git config commit.gpgsign false; }
fresh d; echo x >x; git add x; git commit -qm base
T=$(git rev-parse HEAD^{tree}); P=$(git rev-parse HEAD)
git log -1 --format=%B $P | od -c                                       # b a s e \n \n
E=$(printf 'tree %s\nauthor t <t@e> 1 +0000\ncommitter t <t@e> 1 +0000\nencoding ISO-8859-1\n\ncaf\xe9\n' \
  $T | git hash-object -t commit -w --stdin)
git log -1 --format=%B $E | od -c                                       # c a f 303 251 \n \n
```

### A rewritten commit drops its signature headers `##a-rewritten-commit-drops-its-signature`

`CommitObject::rewritten` drops the headers `gpgsig` and `gpgsig-sha256`, matched on the whole name, for every commit
`reword`, `replay` and `fold` write. A signature
covers the object's bytes, so one kept over changed bytes fails verification on every rewritten signed commit, the
nearest rival's cost; a commit that is not rewritten keeps its signature, per
`design@git@commits-rewritten-from-the-raw-object`.

### A rewrite names each commit whose signature it dropped `##a-rewrite-names-each-commit-whose-signature-it-dropped`

Each rewrite of `git` answers, beside the new head, each old commit whose signature it dropped, per
`design@git@a-rewritten-commit-drops-its-signature`, `Rewritten`, which the history crate prints: `reword` answers it, and `Replay::finish` answers it
for `replay` and `fold`. The rival this rule defeats is not yet argued:
`issue@git@the-report-of-dropped-signatures-names-no-rival`.

**Relies on:**

- `design@git@a-rewritten-commit-drops-its-signature`

### A commit message holding a NUL byte is refused by the library before any object is written, whatever git's version `##a-message-holding-a-nul-is-refused-before-any-write`

`check_message` of `path@git@src/rewrite.rs`, a pure function, refuses a message holding a NUL byte, naming its offset;
`reword_refusals` calls it for every new message, and both `reword`, before any write, and the history crate's plan run
call `reword_refusals`, so the plan, which writes nothing, refuses the message too. On git 2.53.0, the Debian package,
`git hash-object -t commit -w` refuses such a message, exit 128, "error: object fails fsck: nulInCommit: NUL byte in the
commit object body", then "fatal: refusing to create malformed object", and with `--literally` writes it; the release
notes of 2.40.0, read in `grounding@git@object-validation`, say `hash-object` checks an object with the code of `git fsck`
from that version, so a git between the floor of 2.38 and 2.40 is taken to write it, an inference not measured. The
rival, leaving the refusal to git, writes such a commit below 2.40 and refuses it only during the write at or above it.
The script, run in a new empty directory:

```sh
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@e GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@e
fresh() { git init -q -b main "$1" && cd "$1" && git config commit.gpgsign false; }
fresh e; echo x >x; git add x; git commit -qm base; T=$(git rev-parse HEAD^{tree})
printf 'tree %s\nauthor t <t@e> 1 +0000\ncommitter t <t@e> 1 +0000\n\nbefore\0after\n' $T \
  | git hash-object -t commit -w --stdin; echo $?                       # 128
```

### A tree is written level by level by `mktree`, never through an index `##trees-written-without-an-index`

`read_tree_entries` reads a tree's own entries by one `cat-file --batch`, `make_tree` writes one level by `mktree -z`, and
`write_tree` writes again each level a list of changes reaches over a base tree, keeping every other subtree by its id.
No function of the write side reads or writes an index, so `design@git@index-file-variable-kept` holds for them as it
stands. The nearest rival, an invocation that names a temporary index of its own and runs `read-tree` and `write-tree`,
as the triocfd tool does, strains that head, since a caller's `GIT_INDEX_FILE` and the temporary index would both claim
the index the invocation reads; it saves the code that writes nested levels in one function. An option of each
index-reading operation naming the index its caller chooses was the fallback, to be taken only if
building trees without an index cost more than one function, which the build showed it does not;
why it is not kept is argued in `design@git@index-file-variable-kept`.

**Relies on:**

- `design@git@index-file-variable-kept`

### A ref write never overwrites what another writer put there, but in the race of a create over a symbolic ref on a git older than 2.53.0 `##ref-writes-never-overwrite-another-writer`

`move_ref` of `path@git@src/refs.rs` moves a ref by compare-and-swap, `update-ref <ref> <new> <old>`, and answers a lost
swap as a loss, never forcing it; `create_ref` creates a ref with an empty old value, which fails where the ref exists,
but for a dangling symbolic ref made during the call on git 2.40.0 and 2.43.0, as measured, and
on any git before 2.53.0 not measured, which
`issue@git@a-create-over-a-symbolic-ref-made-after-its-check-overwrites-it-on-an-older-git` holds open;
`create_unique_ref` takes the first free name of `<name>`, `<name>-2`, `<name>-3` and so on by repeated creates of that
kind, so two rewrites in one second need not fail; and `delete_ref` deletes a ref at the value its caller read. Every name
opens with `refs/`, refused before git runs otherwise. The nearest rival, an unconditional write, overwrites a ref another
writer moved meanwhile, a commit lost with no other ref holding it, which
`design@knowledge-architect@no-operation-loses-content` names; a check of the name before a plain write leaves the race
open between the two.

**Relies on:**

- `design@knowledge-architect@no-operation-loses-content`

### A ref write acts on the ref it names, never on a symbolic ref's target `##a-ref-write-never-reaches-a-symbolic-ref-s-target`

Every write of `path@git@src/refs.rs`, `move_ref`, `create_ref` and `delete_ref`, passes `--no-deref`. Measured with git
2.53.0, the Debian package: without it, `update-ref -d` of a symbolic ref deletes its target and leaves the symbolic ref
dangling, and a create through a dangling symbolic ref, `update-ref refs/heads/d <id> ""` with `refs/heads/d` pointing to
a missing `refs/heads/nothere`, exits 0 and creates the target; with it, the delete removes the symbolic ref alone and
the create is refused, exit 128, "cannot lock ref 'refs/heads/d2': dangling symref already exists", nothing created.
git 2.40.0 and 2.43.0, each built from its release source, exit 0 on that last create and replace the dangling
symbolic ref with a ref at `<id>`, which would overwrite what another writer put there, against
`design@git@ref-writes-never-overwrite-another-writer`; so `create_ref` also refuses a name that `git symbolic-ref -q`
reads as a symbolic ref, before the create, one check at the site that performs the write. On those gits, a symbolic
ref made by another writer between the check and the create is still replaced, a race
`issue@git@a-create-over-a-symbolic-ref-made-after-its-check-overwrites-it-on-an-older-git` holds open; the ref
replaced holds no commit, so no commit is lost. So
a symbolic ref under a prefix a caller lists can never make a write reach another ref, and `list_refs` gives each ref's
object type and a symbolic ref's target, so the caller can tell such a ref apart. A caller that moves the branch HEAD
names reads it by `current_branch`, which follows a chain of symbolic refs to its end and answers a branch under
`refs/heads/` alone, so `--no-deref` moves that branch: `git symbolic-ref HEAD` over HEAD to `refs/heads/link` to
`refs/heads/main` prints `refs/heads/main`, and `--no-recurse` prints `refs/heads/link`; `git symbolic-ref --quiet HEAD`
exits 1 on a detached HEAD, printing nothing, and 128 without `--quiet`. The scripts, each run in a new empty directory:

```sh
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@e GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@e
fresh() { git init -q -b main "$1" && cd "$1" && git config commit.gpgsign false; }
fresh h; git commit -q --allow-empty -m a; C=$(git rev-parse HEAD)
git update-ref refs/heads/t $C; git symbolic-ref refs/heads/s refs/heads/t
git update-ref --no-deref -d refs/heads/s; git show-ref       # main, t
git symbolic-ref refs/heads/s refs/heads/t; git update-ref -d refs/heads/s
git show-ref; git symbolic-ref refs/heads/s                   # main; s still names refs/heads/t
git symbolic-ref refs/heads/d refs/heads/nothere; git update-ref refs/heads/d $C ""
git show-ref                                                  # d, main, nothere
git symbolic-ref refs/heads/d2 refs/heads/nothere2
git update-ref --no-deref refs/heads/d2 $C ""; echo $?        # 128
```

```sh
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@e GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@e
fresh() { git init -q -b main "$1" && cd "$1" && git config commit.gpgsign false; }
fresh n; git commit -q --allow-empty -m a
git symbolic-ref refs/heads/link refs/heads/main; git symbolic-ref HEAD refs/heads/link
git symbolic-ref HEAD                                  # refs/heads/main
git checkout -q --detach main; git symbolic-ref --quiet HEAD; echo $?    # 1
```

### Every writing invocation of the write side turns automatic gc off `##writes-turn-automatic-gc-off`

Every invocation of the write side that writes an object, creates, moves or deletes a ref, or updates the working tree,
runs with `-c gc.auto=0`, `merge-tree --write-tree` and `read-tree -u -m` among them,
built unrun by a private function of its module so that a unit test reads its arguments. A rewriter may write objects
and may not reorganise its caller's repository, the reason the triocfd tool gives. On git 2.53.0, the Debian package,
`hash-object -w`, `mktree`, `update-ref`, `merge-tree --write-tree` and `read-tree -u -m` run no automatic gc, in a
repository with `gc.auto=1` and 2000 loose objects:
`GIT_TRACE=1` shows no `git maintenance run --auto` and no `git gc --auto`, and the objects stay loose, while `git commit`
in the same repository runs `git maintenance run --auto`, which runs `git gc --auto` and packs them. So the option
changes nothing there; it is kept because nothing in git's documentation promises that plumbing never starts it, and
this measurement does not exclude it for another version. `stage_generated`'s `hash-object -w` is no function of the
write side. The script, run in a new empty directory:

```sh
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@e GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@e
fresh() { git init -q -b main "$1" && cd "$1" && git config commit.gpgsign false; }
fresh f; git config gc.auto 1; git config gc.autoDetach false; git config maintenance.autoDetach false
for i in $(seq 1 2000); do echo $i >f$i; done; git add .
echo zz | GIT_TRACE=1 git hash-object -w --stdin 2>&1 | grep -E 'maintenance|gc'    # nothing
T=$(printf '100644 blob %s\tq\n' $(git rev-parse :f1) | GIT_TRACE=1 git mktree 2>err)
grep -E 'maintenance|gc' err                                                       # nothing
GIT_TRACE=1 git update-ref refs/heads/x $(echo m | git commit-tree $T) 2>&1 | grep -E 'maintenance|gc'
git count-objects -v | grep -E '^(count|packs)'                    # count: 2003, packs: 0
U=$(printf '100644 blob %s\tr\n' $(git rev-parse :f2) | git mktree)
A=$(echo a | git commit-tree $T); B=$(echo b | git commit-tree $U -p $A)
GIT_TRACE=1 git merge-tree --write-tree --merge-base=$A $A $B 2>&1 | grep -E 'maintenance|gc'  # nothing
GIT_TRACE=1 GIT_INDEX_FILE=.git/other git read-tree -u -m $A $B 2>&1 | grep -E 'maintenance|gc'  # nothing
GIT_TRACE=1 git commit -qm c 2>&1 | grep -E 'maintenance|gc'       # maintenance run, gc --auto
```

### The objects a rewrite judges are read as stored, whatever replace refs say, and its parents and the holders of its commits whatever a grafts file says `##stored-objects-read-whatever-replace-refs-and-grafts-say`

`read_commit_object`, which `replay` and `fold` read each commit with, `read_tree_entries`, `added_blobs` and
`commits_with_parents` ask with `--no-replace-objects`, and
`commits_only_reached_by` also sets `GIT_GRAFT_FILE` to the null device through the invocation's environment. A
`.git/info/grafts` line hides a merge's parent from `rev-list --parents` even with `--no-replace-objects`, so
`commits_with_parents` still lists the parents a grafts file gives, while `read_commit_object` reads the stored ones. A
rewrite reads, writes and replaces the stored objects, so a read through a replacement would describe objects the rewrite
never touches: a merge would read as a linear commit and pass the merge refusal, and a commit a grafts line alone makes
reachable would read as held by another ref. So the parents a rewrite judges are read from the raw object: `reword_refusals`,
which the history crate's plan and `reword` both make over the objects `read_commit_object` read, refuses a commit whose one
stored parent is not the previous commit, the base for the first, and `reword` writes nothing otherwise.

Measured with git 2.53.0, the Debian package: a `git replace --graft` hides a commit's parents from `cat-file commit` and
`rev-list --parents` unless `--no-replace-objects` is passed; a `.git/info/grafts` line hides a merge's second parent from
`rev-list --parents`, with or without `--no-replace-objects`, while `cat-file commit` shows both parents, and each command
that reads the file prints on its standard error a hint that the file is deprecated; `GIT_GRAFT_FILE` naming `/dev/null`
or an empty file makes `rev-list` ignore the file, the merge listed with both parents, the hint still printed. The
script, run in a new empty directory:

```sh
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@e GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@e
fresh() { git init -q -b main "$1" && cd "$1" && git config commit.gpgsign false; }
fresh ab; echo a >a; git add a; git commit -qm base
git checkout -qb side; echo s >s; git add s; git commit -qm side
git checkout -q main; echo m >m; git add m; git commit -qm main; git merge -q --no-edit side
M=$(git rev-parse HEAD); P1=$(git rev-parse HEAD^1)
echo "$M $P1" >.git/info/grafts
git rev-list --parents -n1 $M | wc -w                          # 2: one parent
git --no-replace-objects rev-list --parents -n1 $M | wc -w     # 2: one parent
git cat-file commit $M | grep -c '^parent'                     # 2
GIT_GRAFT_FILE=/dev/null git --no-replace-objects rev-list --parents -n1 $M | wc -w   # 3
rm .git/info/grafts; git replace --graft $M $P1
git cat-file commit $M | grep -c '^parent'                         # 1
git --no-replace-objects cat-file commit $M | grep -c '^parent'    # 2
```

### A read of git's text output names every option its form depends on, never relying on git's default or the caller's configuration `##git-output-read-in-a-form-no-configuration-changes`

`added_blobs` asks `git log` with `-c log.showSignature=false`, `--diff-merges=first-parent`, `--no-relative`,
`--no-renames` and `--no-abbrev`; `commits_with_parents` asks `rev-list` with `--topo-order`; `full_ref_name` asks
`rev-parse --symbolic-full-name` with `--verify`. The nearest rival, git's defaults, reads an answer whose form a user's
configuration or git's own default changes, so a list would lose or misname entries with no error. `commit_message`
reads no text output: it reads the commit's object, as `design@git@commits-rewritten-from-the-raw-object` reads a
message, which no configuration of `git log` reaches.

Measured with git 2.53.0, the Debian package, each by the script below it, run in a new empty directory:

- under `log.showSignature=true`, `git log` prints gpg's lines on its standard output before the record of a commit that
  carries a `gpgsig` header, then the record as the format asks, exit 0, while `git rev-list` prints the commit's id
  alone; measured with a fake signature header written raw, under gpg 2.4.8, whose verification fails, and a real
  signature not measured:

```sh
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@e GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@e
fresh() { git init -q -b main "$1" && cd "$1" && git config commit.gpgsign false; }
fresh d; echo x >x; git add x; git commit -qm base
T=$(git rev-parse HEAD^{tree}); P=$(git rev-parse HEAD)
C=$(printf 'tree %s\nparent %s\nauthor t <t@e> 1700000000 +0000\ncommitter t <t@e> 1700000000 +0000\ngpgsig -----BEGIN PGP SIGNATURE-----\n \n iQEzBAABCAAdFiEEfake\n -----END PGP SIGNATURE-----\n\nsigned\n' \
  $T $P | git hash-object -t commit -w --stdin)
git -c log.showSignature=true log -1 --format='%H %s' $C 2>/dev/null   # gpg's lines, then the record
git -c log.showSignature=true rev-list -n1 $C                           # the id alone
```

- `git log -m` takes its format from `log.diffMerges`: under `combined`, `dense-combined`, `remerge` and `off` it prints
  no record of a blob that a merge brings along its first parent, with or without `--first-parent`, while under the
  default, `first-parent` and `separate` it prints it; `--diff-merges=first-parent` prints it under each of those values:

```sh
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@e GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@e
fresh() { git init -q -b main "$1" && cd "$1" && git config commit.gpgsign false; }
fresh j; echo a >a; git add a; git commit -qm base
git checkout -qb side; echo s >sideblob; git add sideblob; git commit -qm side
git checkout -q main; echo m >m; git add m; git commit -qm main; git merge -q --no-edit side
M=$(git rev-parse HEAD); SB=$(git rev-parse HEAD:sideblob)
for v in first-parent separate combined dense-combined remerge off; do
  echo "$v: $(git -c log.diffMerges=$v log -m --raw --no-abbrev --format=%H -1 $M | grep -c $SB)" \
    "$(git -c log.diffMerges=$v log --diff-merges=first-parent --raw --no-abbrev --format=%H -1 $M \
       | grep -c $SB)"
done
```

- run from a subdirectory under `diff.relative=true`, `git log --raw` names the paths from that subdirectory and drops
  the others, and `--no-relative` names every path from the top:

```sh
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@e GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@e
fresh() { git init -q -b main "$1" && cd "$1" && git config commit.gpgsign false; }
fresh k; git commit -q --allow-empty -m base
mkdir sub; echo a >sub/in; echo b >out; git add .; git commit -qm two; cd sub
git -c diff.relative=true log --raw --format=%s -1                # in
git -c diff.relative=true log --raw --no-relative --format=%s -1  # out, sub/in
```

- `git rev-list --parents --reverse` over a commit dated before its parent, reached by two paths, lists the child before
  its parent without `--topo-order`, and in parent order with it: over `base`, `b` dated 400, `a` dated 101 and `c`
  dated 300 both on `b`, and a merge `m` of `a` and `c`, the list opens with `a`, then `b`, without it, and with `b`
  with it:

```sh
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@e GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@e
fresh() { git init -q -b main "$1" && cd "$1" && git config commit.gpgsign false; }
fresh m; T=$(git mktree </dev/null)
rc() { t=$1; shift; p=; for x in "$@"; do p="${p}parent $x
"; done; printf 'tree %s\n%sauthor A <a@x> %s +0000\ncommitter C <c@x> %s +0000\n\nc %s\n' \
  $T "$p" $t $t $t | git hash-object -t commit -w --stdin; }
base=$(rc 100); b=$(rc 400 $base); a=$(rc 101 $b); c=$(rc 300 $b); m=$(rc 500 $a $c)
git rev-list --parents --reverse $base..$m
git rev-list --parents --reverse --topo-order $base..$m
```

- `git rev-parse --symbolic-full-name --end-of-options <rev>` without `--verify` prints `--end-of-options` itself as a
  first line, for `main`, `HEAD` and `HEAD~1`; with `--verify` it prints the ref's full name alone, `refs/heads/main` for
  `main` and for `HEAD` on main, and nothing for `HEAD~1`, exit 0; on a detached HEAD it prints `HEAD`:

```sh
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@e GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@e
fresh() { git init -q -b main "$1" && cd "$1" && git config commit.gpgsign false; }
fresh l; git commit -q --allow-empty -m a; git commit -q --allow-empty -m b
for r in main HEAD HEAD~1; do
  git rev-parse --symbolic-full-name --end-of-options $r
  git rev-parse --verify --symbolic-full-name --end-of-options $r
done
git checkout -q --detach; git rev-parse --verify --symbolic-full-name --end-of-options HEAD
```

## The merge replay `group:the-merge-replay`

### Replaying commits onto a new parent, and folding fixups into their targets, are one function each of `git`, which answers one commit at a time `##replay-and-fold-answer-one-commit-at-a-time`

`replay` replays a list of commits onto a parent, and `fold` replays a range with each fold's
fixups merged into its target, both in `path@git@src/rewrite.rs`. Each returns a `Replay`, whose
`step` merges the next commit onto the new parent as `merge_tree` does, the base being the commit's
own parent, or takes the commit's tree where the new parent is its own parent, and answers the
commit, the tree of the parent the commit it closes will name, and the merge: the merged tree, or the tree with
git's conflict markers and the paths in conflict. The caller writes the tree it accepts, by
`write`, which may be a tree it changed, and `finish` answers the new head. The functions move no
ref, touch no index and no working tree, and run no hook of the project: the caller moves the
branch, per `design@git@ref-writes-never-overwrite-another-writer`, and brings the working tree
along, per `design@git@worktree-brought-to-the-new-tip-after-the-branch-moves`. `fold` merges the
changes of a target and its fixups in the order the range gives them, at the target's place, so a
change that builds on an older one of the group is merged after it, whichever commit of the group
is the target; the last of them takes the fold's message.

Replaying and folding are operations in git's terms, so each is one function of the library, per
`design@knowledge-architect@an-operation-in-git-s-terms-is-the-library-s`, as rewording is; which commits, in which
order, with which messages, which conflicts are acceptable and what the result must hold are the
caller's. The rival, the history crate composing the replay from `merge_tree` and the object
writer, loses on that principle, which names folding a fixup as one function of the library. The
rival that hands the replay a callback to run on each tree loses on the same ground: which conflict
is acceptable is a check of the result, the caller's, and the step API returns each tree to the
caller with no type of the caller's in `git`, which depends on no crate of the workspace. The
replay is one merge per commit rather than a scripted `git rebase -i`, which runs the project's
`pre-rebase` and `post-rewrite` hooks, which githooks(5) lists as called by `git rebase`, reads its
todo through a sequence editor, which git-config(1) says "is meant to be interpreted by the shell",
and leaves a stopped rebase in the repository when a run is killed between two steps; a merge per
commit does none of these. The rebase's one advantage, a run that resumes after a stop, gains
nothing over the triocfd tool the replay replaces: its driver aborts the rebase on every exit path
but a killed run, and its guarded commands do not resume after a stop, as
`grounding@git@rebase-interruption` reads its source. Nor is it `git replay`, which appeared in
git 2.44, per the release notes read in `grounding@git@merge-availability`, and whose usage line
opens with "(EXPERIMENTAL!)" in `git replay -h` on git 2.53.0: the replay would rest on an
interface git does not hold stable, and would need a floor above 2.40. That the loop gives a scripted rebase's trees, or
stops where it stops, is measured by `cargo test -p knowledge-architect-history --test
matches_rebase`, over the histories that test describes; one case departs by design, a gather the
rebase completes with another tree at HEAD, which the history crate's verification refuses.

**Relies on:**

- `design@knowledge-architect@an-operation-in-git-s-terms-is-the-library-s`

### The merge replay needs git 2.40, which `merge_tree` checks before it runs `##merge-replay-needs-git-2-40`

Every step of the replay that merges runs `git merge-tree --write-tree --merge-base=<parent>
<new parent> <commit>`, and `--merge-base` is new in git 2.40, per the release notes read in
`grounding@git@merge-availability`. So `merge_tree` asks git's version first and refuses below
`MERGE_TREE_FLOOR`, 2.40.0, with a typed error naming the version found and the floor, before it
runs anything; `replay` and `fold` ask it once, before the first step, and refuse the same way,
`ReplayError::GitTooOld`, and each step runs the merge without asking again. The step passes three commits, so 2.40 is enough; the `merge-tree` of git
2.45, which takes bare trees, is not needed. The floor is checked in `git` rather than by each tool
that calls it, per `design@knowledge-architect@git-crate`, which decides the version floor every
question needs once: a second caller of `merge_tree` meets the same refusal. The rest of the library
keeps the floor of `design@git@git-floor-for-commit-trees`. The refusal is tested by
`cargo test -p knowledge-architect-git rewrite::tests` over a version below, at and above the floor,
and through a command with a `git` first on `PATH` that answers `git version 2.39.5`, in
`path@history@tests/git_too_old.rs`.

**Relies on:**

- `design@knowledge-architect@git-crate`

### A rewrite brings the index and the working tree to its new tip by `read-tree -u -m <old> <new>`, once the branch has moved `##worktree-brought-to-the-new-tip-after-the-branch-moves`

`update_worktree` of `path@git@src/worktree.rs` runs `git read-tree -u -m <old> <new>` once its
caller has moved the branch from `old` to `new`: each file that differs between the two trees is
written or deleted, and git refuses, changing nothing, where a tracked file it would write
differs from `old`'s in the index or in the working tree. So `git status` prints nothing after a
rewrite run from a clean tree, and a change made to a tracked file between the caller's check and
the update is refused rather than overwritten, per
`design@knowledge-architect@no-operation-loses-content`. An untracked file that an ignore rule
covers, at a path `new` tracks, git overwrites, exit 0, measured with git 2.53.0, so a caller that
must lose nothing asks `untracked_entries` of `path@git@src/repository.rs` first and refuses such a
path itself, as the history crate does, per
`design@knowledge-architect@a-tool-s-writes-lose-nothing-the-project-wrote`. The rival,
`git checkout --force <branch>`, brings the tree along too and overwrites a changed tracked file.
The undo a rewrite prints runs the same command the other way, `git read-tree -u -m <new> <old>`,
with the same refusal and the same overwrite. It refuses while `GIT_INDEX_FILE` is set, per
`design@git@index-file-variable-kept`, and runs with `gc.auto=0`, per
`design@git@writes-turn-automatic-gc-off`.

**Relies on:**

- `design@knowledge-architect@no-operation-loses-content`
