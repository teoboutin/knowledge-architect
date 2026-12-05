# Design

How history is built, and why. Each level-three heading is one decision with its standing
argument. What the Component is for is `design@knowledge-architect@history-crate`; the designs it
did not keep are `register@history@rejected`.

## Dependencies

### The history crate depends on no crate of the workspace but `git` `##history-depends-on-git-alone`

The crate needs nothing of the workspace's crates but `git`: it takes no decision about a project's
documents, so it reads no manifest, no model and no check, and it runs in a repository no manifest
governs, per `design@check@installed-binary-version-check`, where the model has nothing to read.
`cli` reads `[history] base` and hands it over, per `design@history@range-and-base`. Of `check` it
would use the writer to stdout alone, one function with its test, which it holds as a copy, per
`design@knowledge-architect@a-copy-of-the-writer-per-crate`. The rival, a dependency on `check` for
that writer, brings the model's parse into the build of a crate that runs with no manifest, which
`design@git@the-library-brings-no-parse-of-the-model-into-a-tool-s-build` keeps out of a tool's
build on the same ground, and builds the checker into every test of a rewrite. A dependency from
outside the workspace is argued where a command needs one; the time in a backup ref's name is read
from the standard library's clock.

**Relies on:**

- `design@check@installed-binary-version-check`

## The commands

### The history commands are the port's commands for the history tasks the owner took in, beside `backups` `##taken-in-history-tasks`

The crate ports the commands of the triocfd development tool's `history` subcommand for the tasks
the owner took in under `goal@tasks-a-tool-does-better-are-the-tool-s`: `reword`,
`list-large-paths`, `move-commits` with its mode onto a moved base, `squash-scattered` with its
fold of `fixup!` commits, `split-by-path` and `prune-dead-paths`, of which `reword` and
`list-large-paths` are built today; and `backups`, which serves `design@history@old-head-kept`. A
command ships only for a task taken in: the nearest rival, the three tasks already taken in before
the port alone, lost to the owner's word that took the whole table in. Each command is a generic
tool, judged by what it does to a history: it shapes no branch by itself, since what to shape for
review needs a judgement no command has.

The command lines are adapted from the triocfd tool's, never copied: `reword` takes each message
byte for byte from a file, `--message-for <commit> <file>`, repeatable, or `<commit>
--message-file <file>`, and refuses a named commit whose new message equals its message, an empty
new message and a target whose `encoding` header is not UTF-8; `list-large-paths` takes
`--min-bytes <size>`, 512 KiB by default, read as reached at or above the size. The triocfd
tool's literal edits of a message, its `--filter`, its line threshold and its section of Git LFS
pointers are not built, the session's default the owner approved, and wait for triage in
`issue@history@the-dropped-options-of-reword-wait-for-triage` and
`issue@history@list-large-paths-lacks-lfs-pointers-and-a-manifest-default`. Each command's
outcomes and codes are the table "Exit codes" of `path@cli@README.md`.

### A rewrite refuses a range holding a merge commit, the parents read from each commit's stored object `##a-rewrite-refuses-a-merge-read-from-the-stored-parents`

Every rewrite reads each commit of the range from its raw object, by `read_commit_object`, and
refuses, exit 1 in the plan run, where a commit's stored object does not name exactly one parent,
the commit before it; `git`'s `reword` checks the same again before it writes, per
`design@git@stored-objects-read-whatever-replace-refs-and-grafts-say`, so a merge hidden by a
replace ref or a grafts line is refused. The history tools are not built for merge commits, on the
owner's word: a failure on a repository with merges stays no defect, and the refusal keeps a
rewrite from replaying a merge as a linear commit, which would drop its other parent's line from
the branch. `list-large-paths` reads the range and rewrites nothing, so it needs no refusal: it
reads a merge along its first parent.

**Relies on:**

- `design@git@stored-objects-read-whatever-replace-refs-and-grafts-say`

### A rewrite runs only where HEAD names a branch under `refs/heads/` `##a-rewrite-runs-on-a-branch-alone`

Every rewrite refuses, exit 1 in the plan run, a detached HEAD and a HEAD that is a symbolic ref to a
ref outside `refs/heads/`, such as a tag or a remote-tracking ref, naming the target, which
`full_ref_name` of `HEAD` gives. `current_branch` of `git` answers a branch under `refs/heads/` alone,
and an error for a failed git, distinct from a detached HEAD, so a failure is exit 2 and a HEAD on no
branch the refusal of exit 1. A rewrite moves the branch it names by compare-and-swap, per
`design@git@ref-writes-never-overwrite-another-writer`, and keeps it in the backup ref's name; the
rival, any ref HEAD points at taken for the branch, moved a tag in `reword --apply`, as the adversarial
review of the reword found.

### With no merge base of the base and HEAD the run is refused, and a shallow clone runs where the merge base exists `##a-shallow-clone-runs-where-the-merge-base-exists`

The range is `merge-base(<base>, HEAD)..HEAD`. With no merge base, every command but `backups` is
refused, exit 2, naming the two causes, histories with no common commit and a shallow clone, told
apart by `is_shallow`, and for the second the repair `git fetch --unshallow`. Measured with git 2.53.0
in `path@history@docs/grounding/git.md`: in a clone cut by a depth that holds no common commit,
`git merge-base` exits 1, and from the depth that holds one the range is whole, so on a linear range,
the one every rewrite admits, the range is complete or absent, never short. The rival, every shallow
clone refused, refuses ranges the measurement shows complete; reading the absent merge base as an
empty range would answer a question the run could not ask.

### A failed git is exit 2 in the history crate, never an empty answer `##history-reads-a-failed-git-as-exit-2`

Every function of `git` the crate calls answers a failed git as an `Err` carrying git's reason, per
`design@git@failed-git-is-an-error`, and the crate gives it the code 2, the run that could not answer,
per `principle@exit-code-ladder`, before any ref is created or moved, and 1 after, per
`design@history@report-before-apply`. Read as an empty answer, a failed `list_refs` would show no
other holder of a backup ref's commits, and a failed `added_blobs` a range that adds nothing, each a
verdict on no evidence. The crate does not join `principle@failed-git-or-cargo-is-an-error`, whose
rule and argument cover a verdict on a project's documents.

**Relies on:**

- `design@git@failed-git-is-an-error`
- `principle@exit-code-ladder`

### `reword` admits uncommitted changes in the working tree and the index, and writes neither `##reword-admitted-with-a-dirty-tree`

`reword` writes each new commit with its old commit's tree and moves only the branch ref, so the
index and the working tree are as valid after it as before: it reads no `git status`, writes neither,
and checks before the move that the tree at HEAD is unchanged and that every rewritten commit keeps
its tree, its `author`, `committer` and `encoding` headers, and every commit it did not name its
message. Its undo is printed as the compare-and-swap of the branch ref, never `git reset --hard`,
which would destroy the dirty tree it admits. Every other rewriting command checks trees out and
refuses a dirty tree, per `design@knowledge-architect@history-edited-only-with-a-clean-tree`, whose
second exception this is. Reword with a dirty tree over the clean-tree rule for every command: both
meet every binding criterion; the first costs one more case in that head, the second has a failing
commit message wait for a clean tree; the session ranked the immediate repair of a failing message
above one rule with no exception, which no goal ranks.

**Relies on:**

- `design@knowledge-architect@history-edited-only-with-a-clean-tree`

## Every command

### The base is `--base`, or the manifest's `[history] base`, and with neither the run is refused `##range-and-base`

`--base <rev>` overrides the key; with neither, the run is refused, exit 2, naming both repairs. The
key is a built-in table of the manifest, `[history]` holding `base` alone and refusing every other key,
per `design@model@an-extension-claims-its-manifest-tables`, which `Manifest::history_base` answers;
`cli` reads it and hands it over, so the crate reads no manifest. Where no manifest is found, the key
cannot exist, so `--base` is needed there. A revision the caller names is resolved by `commit_of`,
and every later invocation takes the resolved ids. The plan of a rewrite prints the base and, where
it is a remote-tracking ref, when that ref last moved, read from its reflog, or that the reflog holds
no entry, the ordinary state of a fresh clone, as `path@history@docs/grounding/git.md` measures, so a
stale base, whose range holds commits already on the main branch, shows in the plan. The rivals lose:
the base always required, as `commits` takes its range, meets no criterion the key fails, at the cost
of an argument at every run, while `principle@nothing-of-a-project-is-compiled-in` has a project's
own files declare what a tool reads, `rejected@history@base-always-required`; `origin/HEAD` as the
default is a guess the project cannot correct, `rejected@history@origin-head-as-the-default-base`.

**Relies on:**

- `design@model@an-extension-claims-its-manifest-tables`
- `principle@nothing-of-a-project-is-compiled-in`

### Every command reports its plan by default, and writes a ref only with `--apply` `##report-before-apply`

Without `--apply`, a rewriting command prints its plan and whether `--apply` would succeed, exit 0
where it would and 1 where it would refuse, a negative answer about its subject per
`principle@exit-code-ladder`, and moves no ref; a refusal by arguments is exit 2 and
writes nothing, per `principle@a-refusal-by-arguments-writes-nothing`. A plan run of `reword` writes no
object, since it makes every check of `git`'s `reword` over the commits' raw objects; a plan run of a
tree-changing command writes the objects `mktree` and `merge-tree` compute, which no ref reaches.
With `--apply`, the run writes the new commits, verifies them against the old before it moves
anything, creates the backup ref, per `design@history@old-head-kept`, moves the branch by
compare-and-swap, and prints the backup ref and the undo command. A failure before any ref is created
or moved is exit 2; one after is exit 1, since code 2 promises an untouched tree, per
`design@check@fix-exit-code-after-a-write`. The rival, apply by default with a dry run on request,
saves one call and loses the moment where the agent reads the plan before it acts, which serves an
agent's safety, `rejected@history@apply-by-default`.

**Relies on:**

- `principle@exit-code-ladder`
- `principle@a-refusal-by-arguments-writes-nothing`
- `design@check@fix-exit-code-after-a-write`

### The commands print concise text with no colour, which is no contract `##history-output-shape`

Each command prints what an agent needs to judge its operation, the range, the plan, the checks that
passed, the backup ref and the undo command, as plain lines, with no styling and no prose, and the
text is declared no contract. The triocfd tool's coloured, longer report served a human reader. The
rival, a JSON output, adds an interface others consume that no reader asks for,
`rejected@history@json-output`.

## The old head

### Every rewrite keeps the old head in a backup ref before it moves the branch `##old-head-kept`

A rewrite with `--apply` creates `refs/klarch-history/<command>/<branch>/<UTC YYYYMMDDTHHMMSSZ>` at
the old head, after its verification and before the branch moves, by `create_unique_ref`, which takes
the suffix `-<n>` where the name exists, and prints its name with the undo command. No command drops
a backup ref by itself. The rival, relying on the remote as the safety net, as the triocfd tool does,
leaves a branch not yet pushed with no copy on origin, and the reflog, the only other holder, counts
as a loss under `design@knowledge-architect@no-operation-loses-content`; the owner reported that agents
kept losing commits in history edits, and that recovering from the reflog was painful.

**Relies on:**

- `design@knowledge-architect@no-operation-loses-content`

### `backups` drops, with `--apply`, only a backup ref whose commits another ref holds `##backups-drop-only-what-another-ref-holds`

`klarch history backups [--older-than <n>d] [--drop <ref>...] [--apply]` lists every backup ref,
marking each that holds a commit no other ref holds. `--older-than` selects the backup refs older than
n days by the time in their name, and `--drop` the refs it names, each only where another ref holds
its commits; a `--drop` naming a backup ref that holds a commit no other ref holds refuses the whole
run, exit 1, nothing dropped, naming the ref and each such commit. Another ref holds a backup ref's
commits where `commits_only_reached_by` of `git`, with the prefix `refs/klarch-history/` excluded,
finds none: every ref outside the prefix and HEAD hold, another backup ref holds nothing, since two
backup refs of the same commits would each count as the other's holder and one run would drop both,
and a grafts file holds nothing, per
`design@git@stored-objects-read-whatever-replace-refs-and-grafts-say`. A ref under the prefix that is
a symbolic ref, or whose object is no commit, is no backup ref: listed apart, never selected, and
refused by `--drop`, exit 2, since the holder test cannot judge it, a symbolic ref listing its target's
commit and a blob reaching none. So no command of the crate loses content, per
`design@knowledge-architect@no-operation-loses-content` and
`principle@a-tool-s-writes-lose-nothing-the-project-wrote`; deleting a backup ref that alone holds a
commit stays an operation by hand, `git update-ref -d <ref>`, which `goal@the-owner-decides` reserves
to the owner as an action that cannot be undone. The rivals, a drop by age or by name whatever the
backup ref holds, lose a commit no other ref holds for a branch never pushed, or after a rewrite that
changes trees, `rejected@history@a-backup-dropped-whatever-it-holds`.

**Relies on:**

- `design@knowledge-architect@no-operation-loses-content`
- `design@git@stored-objects-read-whatever-replace-refs-and-grafts-say`
