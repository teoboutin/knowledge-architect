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
snapshot of a tree, the worktree operations, the objects, the refs and the rewrites each sit in a
module of their own beside `path@git@src/invocation.rs`, and each asks git through `Invocation`,
per `design@git@git-is-asked-through-invocation`. The objects, the refs and the rewrites are three
domains, since each is read against a reference of its own: the raw format of a commit object and
of a tree, the compare-and-swap of `update-ref` and the reflog, and the replay of a range composed
of both. One module for all three would hold three references, the first signal of
`design@agent-skills@module-split-guidelines`; one module for the whole write side, its reads
included, would put the reads of history and the questions about a repository outside the modules
of their domains.

The nearest rival keeps every operation in the one module that owns `Invocation`, so that the set
of things the library asks git is read in one file. It loses because no such read exists: one
module holding the operations of every domain is a file a session cannot read whole in one pass,
the size signal of `design@agent-skills@module-split-guidelines`, as a read of the modules of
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
another worktree would run. So does every command of `klarch history`, refused by
`refuse_index_file` of `path@history@src/lib.rs`, which the history crate's entry `run` calls before
it runs git and `cli` calls before it asks git for the top level: none judges a commit's tree, and
the update of the working tree that a tree-changing rewrite makes once the branch has moved would
write the index the variable names, another index than the repository's, while the repository's own
index stayed at the old tip. The refusal sits at the entry every history command shares, as `init`'s
sits in `create`, so a command added later is refused with the others.

For the worktree operations, refusing over dropping the variable for them, as the repository
variables are dropped, which no goal ranks: the session ranked a loud refusal of a run under a
hook, or with the variable set on purpose, above a run that silently ignores a variable its caller
set. The other rival is an option of each operation that reads an index, set by its caller, with
the library keeping the variable for the checker: it would let a caller name an index for a
worktree operation, which no caller needs: the one caller of the worktree operations,
`worktree-pool`, runs each in a slot, which belongs to no commit,
`rejected@git@index-named-by-the-caller`.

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
`transcript` lists. An exit code by which git answers a question is no failure: `merge_base` answers
`Ok(None)` where `git merge-base` exits 1 with no common commit, `current_branch` answers `Ok(None)`
on a detached HEAD, and `top_level` answers `Ok(None)` outside a work tree, a bare repository
included, by asking `inside_work_tree` first, since `rev-parse --show-toplevel` exits 128 in a bare
repository and outside any repository alike, as `path@git@docs/grounding/git.md` measures; every
other exit stays an error carrying git's reason.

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

## The write side

### A commit is rewritten from its raw object, every byte kept but what the rewrite changes `##commits-rewritten-from-the-raw-object`

`read_commit_object` of `path@git@src/objects.rs` reads a commit's stored object, and `CommitObject::rewritten` gives the
object with its `tree` and `parent` lines replaced and, for a reword, its message: every other header is copied as its own
bytes, the `encoding` header and an unknown header among them, and the message of a commit not reworded is kept byte for
byte. `write_commit_object` writes the object by `git hash-object -t commit -w`. A commit whose tree, parents and message
do not change comes back as itself, and keeps its id and its signature. The nearest rival, `git commit-tree`, takes a
tree, parents and a message, per its documentation, and writes the other headers from the environment and the
configuration, so a rewrite through it would drop or change the headers the old commit held. A commit's message is read
from the raw object, never through `%B`, which appends a newline and transcodes from the `encoding` header, as
`path@git@docs/grounding/git.md` measures.

### A rewritten commit drops its signature headers, and the rewrite names each commit whose signature it dropped `##a-rewritten-commit-drops-its-signature`

`CommitObject::rewritten` drops the headers `gpgsig` and `gpgsig-sha256`, matched on the whole name, and `reword` answers,
beside the new head, each old commit whose signature it dropped, `Rewritten`, which the history crate prints. A signature
covers the object's bytes, so one kept over changed bytes fails verification on every rewritten signed commit, the
nearest rival's cost; a commit that is not rewritten keeps its signature, per
`design@git@commits-rewritten-from-the-raw-object`.

### A commit message holding a NUL byte is refused by the library before any object is written, whatever git's version `##a-message-holding-a-nul-is-refused-before-any-write`

`check_message` of `path@git@src/rewrite.rs`, a pure function, refuses a message holding a NUL byte, naming its offset;
`reword` calls it for every new message before any write, and the history crate's plan run calls it, so the plan, which
writes nothing, refuses the message too. On git 2.53.0 `git hash-object -t commit -w` refuses such a message with its
fsck code `nulInCommit`, as `path@git@docs/grounding/git.md` measures; the release notes of 2.40.0 say `hash-object` checks
an object with the code of `git fsck` from that version, so a git between the floor of 2.36 and 2.40 is taken to write it,
an inference not measured. The rival, leaving the refusal to git, writes such a commit below 2.40 and refuses it only
during the write at or above it.

### A tree is written level by level by `mktree`, never through an index `##trees-written-without-an-index`

`read_tree_entries` reads a tree's own entries by one `cat-file --batch`, `make_tree` writes one level by `mktree -z`, and
`write_tree` writes again each level a list of changes reaches over a base tree, keeping every other subtree by its id.
No function of the write side reads or writes an index, so `design@git@index-file-variable-kept` holds for them as it
stands. The nearest rival, an invocation that names a temporary index of its own and runs `read-tree` and `write-tree`,
as the triocfd tool does, strains that head, since a caller's `GIT_INDEX_FILE` and the temporary index would both claim
the index the invocation reads; it saves the code that writes nested levels in one function. The option of each
index-reading operation set by its caller is `rejected@git@index-named-by-the-caller`.

**Relies on:**

- `design@git@index-file-variable-kept`

### A ref write never overwrites what another writer put there `##ref-writes-never-overwrite-another-writer`

`move_ref` of `path@git@src/refs.rs` moves a ref by compare-and-swap, `update-ref <ref> <new> <old>`, and answers a lost
swap as a loss, never forcing it; `create_ref` creates a ref with an empty old value, which fails where the ref exists;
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
2.53.0 in `path@git@docs/grounding/git.md`: without it, `update-ref -d` of a symbolic ref deletes its target, and a create
through a dangling symbolic ref creates the target; with it, the delete removes the symbolic ref alone and the create is
refused. So a symbolic ref under a prefix a caller lists can never make a write reach another ref, and `list_refs` gives
each ref's object type and a symbolic ref's target, so the caller can tell such a ref apart. A caller that moves the
branch HEAD names reads it by `current_branch`, which follows a chain of symbolic refs to its end and answers a branch
under `refs/heads/` alone, so `--no-deref` moves that branch.

### Every writing invocation of the write side turns automatic gc off `##writes-turn-automatic-gc-off`

Every invocation of the write side that writes an object, or creates, moves or deletes a ref, runs with `-c gc.auto=0`,
built unrun by a private function of its module so that a unit test reads its arguments. A rewriter may write objects
and may not reorganise its caller's repository, the reason the triocfd tool gives. On git 2.53.0 `hash-object`, `mktree`
and `update-ref` run no automatic gc, as `path@git@docs/grounding/git.md` measures, so the option changes nothing there;
it is kept because nothing in git's documentation promises that plumbing never starts it. `stage_generated`'s
`hash-object -w` is no function of the write side.

### A read of stored objects answers what the objects hold, whatever replace refs and a grafts file say `##stored-objects-read-whatever-replace-refs-and-grafts-say`

`read_commit_object`, `read_tree_entries`, `added_blobs` and `commits_with_parents` ask with `--no-replace-objects`, and
`commits_only_reached_by` also sets `GIT_GRAFT_FILE` to the null device through the invocation's environment. Measured
with git 2.53.0 in `path@git@docs/grounding/git.md`: a `git replace --graft` hides a commit's parents from `cat-file
commit` and `rev-list` unless `--no-replace-objects` is passed; a `.git/info/grafts` line hides a merge's parent from
`rev-list --parents` even with `--no-replace-objects`, and is ignored with `GIT_GRAFT_FILE` naming the null device, while
`cat-file commit` shows the stored parents either way. A rewrite reads, writes and replaces the stored objects, so a read
through a replacement would describe objects the rewrite never touches: a merge would read as a linear commit and pass
the merge refusal, and a commit a grafts line alone makes reachable would read as held by another ref. So the parents a
rewrite judges are read from the raw object, and `reword` checks again that each commit it replays has the previous one
as its one stored parent, writing nothing otherwise.

### A read of git's text output names every option its form depends on, never relying on git's default or the caller's configuration `##git-output-read-in-a-form-no-configuration-changes`

`added_blobs` asks `git log` with `-c log.showSignature=false`, `--diff-merges=first-parent`, `--no-relative`,
`--no-renames` and `--no-abbrev`; `commits_with_parents` asks `rev-list` with `--topo-order`; `full_ref_name` asks
`rev-parse --symbolic-full-name` with `--verify`. Measured with git 2.53.0 in `path@git@docs/grounding/git.md`: under
`log.showSignature=true` gpg's lines enter `git log`'s stdout before a signed commit's record; under `log.diffMerges`
values other than the default, `first-parent` and `separate`, `-m` prints no record of a blob a merge brings along its
first parent; under `diff.relative=true` from a subdirectory, paths are named from it and the others dropped; without
`--topo-order` a commit dated before its parent is listed before it; and without `--verify` git prints
`--end-of-options` as a line of the answer. The nearest rival, git's defaults, reads an answer whose form a user's
configuration or git's own default changes, so a list would lose or misname entries with no error.

