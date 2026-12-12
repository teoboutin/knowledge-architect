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
- `design@knowledge-architect@a-copy-of-the-writer-per-crate`

## The commands

### The history commands are the port's commands for the history tasks the owner took in, beside `backups` `##taken-in-history-tasks`

The crate ports the commands of the triocfd development tool's `history` subcommand for the tasks
the owner took in under `goal@tasks-a-tool-does-better-are-the-tool-s`: it holds `reword`,
`list-large-paths`, `move-commits` and `squash-scattered`, and `backups`, which serves `design@history@old-head-kept`. A command ships only
for a task taken in: the nearest rival, the three tasks already taken in before the port alone, lost
to the owner's word that took the whole table in. Each command's outcomes and codes are the table
"Exit codes" of `path@cli@README.md`.

**Relies on:**

- `design@history@old-head-kept`

### A history command is a generic tool, and shapes no branch by itself `##a-history-command-shapes-no-branch`

Each command of the history crate is judged by what it does to a history: it shapes no branch by
itself, since what to shape for review needs a judgement no command has, and
`goal@tasks-a-tool-does-better-are-the-tool-s` reaches updating a project's history only where the
judgement stays the agent's.

## `reword`

### `reword` takes each new message byte for byte from a file, and none of the triocfd tool's edits of a message `##reword-takes-each-message-from-a-file`

`reword` takes each message byte for byte from a file, `--message-for <commit> <file>`, repeatable,
or `<commit> --message-file <file>`. The messages it refuses are
`design@history@reword-refuses-a-message-equal-to-the-commit-s-own`,
`design@history@reword-refuses-an-empty-message` and
`design@history@reword-refuses-a-commit-whose-encoding-is-not-utf-8`. The triocfd tool's literal
edits of a message, `-m`, `--subject`, `--append`, `--replace`, `--all` and `--replace-re`, and its
`--filter`, which runs a command the caller names, are not built, and wait for triage in
`issue@history@the-dropped-options-of-reword-wait-for-triage`. Messages from files over the literal
edits kept, which fix a tag across a range in one call: the session ranked the cost of the edits, an
order-preserving parse of the options and about twenty tests, above a file per commit for such a
fix, which no goal ranks.

### `reword` refuses a named commit whose new message is its current message `##reword-refuses-a-message-equal-to-the-commit-s-own`

`reword` refuses, exit 1 in the plan run, each named commit whose new message is byte for byte its
current message. The rival writes such a message as the file gives it. A run naming only such
commits then creates a backup ref and moves the branch to the commit it is already on, and a run
naming others among them hides that a message file was not the one meant: the caller named the
commit to change its message.

### `reword` refuses a new message that is empty, as `git commit` does `##reword-refuses-an-empty-message`

`reword` refuses, exit 1 in the plan run, a new message that is empty, no byte but ASCII
whitespace. The rival writes it as the file gives it, a commit that git's own porcelain does not
make: `git commit` refuses an empty message without `--allow-empty-message`, measured with git
2.53.0, `git commit --allow-empty -m ""` and `-m " "` each printing
`Aborting commit due to empty commit message.`, exit 1.

### `reword` refuses a named commit whose `encoding` header is not UTF-8 `##reword-refuses-a-commit-whose-encoding-is-not-utf-8`

`reword` refuses, exit 1 in the plan run, a named commit carrying an `encoding` header other than
UTF-8's, the names `utf-8` and `utf8` compared with ASCII case ignored. The replay keeps every
header of the old commit, the `encoding` header included, so the rival that writes the new message
as the file gives it has its bytes read under that encoding. `reword` cannot know the encoding of a
message file's bytes: it takes no encoding with the file and reads the bytes with no decoding. Under
a header naming another encoding than UTF-8, the rival's commit would assert an encoding that
nothing checked. The rival that re-encodes the bytes needs a converter for every encoding the
header can name, which no command here needs otherwise.

### `reword` refuses no range into which another ref points `##reword-refuses-no-range-another-ref-points-into`

`reword` moves the branch HEAD is on alone, whatever other ref points to a commit of the range, and
refuses no such range. The rival is the triocfd tool's refusal of such a range without
`--allow-other-refs`, which counts each local branch, tag and other worktree's HEAD whose tip is a
commit of the range, each stash taken on such a commit, and no remote-tracking ref, in
`refs_inside_range` and `stashes_inside_range` of
`path@elsewhere@triocfd/tools/triocfd-cli/src/triocfd_cli/common/guards.py`. Its reason is not a
loss: the other ref keeps the old commits, unmoved, so neither shape loses content, per
`design@knowledge-architect@no-operation-loses-content`. It is that the old commits come back, with
their old messages, when a branch stacked on the range is rebased onto the rewritten branch, the way
a branch reaches a linear main under `goal@serves-one-kind-of-project` where it is not squashed; a
squash merge brings back no old message. `git rebase` drops each old commit that changes a file,
since `reword` keeps every tree, and keeps each old commit that changes none, with its old message.
The rival's check counts only a ref whose tip is a commit of the range: a branch already stacked on
the range with a commit of its own, `s` below, is not counted, and brings the old commit back under
both shapes. The refusal changes the outcome only for a ref whose tip is a commit of the range when
`reword` runs, `t` below, a branch given its own commits later. Measured with git 2.53.0 by this
script, run in a new empty directory:

```sh
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@e GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@e
git init -q -b main r; cd r; git commit -q --allow-empty -m base
git switch -q -c f; echo 1 > a; git add a; git commit -q -m old-a; git commit -q --allow-empty -m old-e
git branch t; git switch -q -c s; echo 3 > c; git add c; git commit -q -m c; git switch -q f
git for-each-ref --format='%(refname:short)' --points-at f refs/heads/ | tr '\n' ' '; echo   # f t
A=$(git commit-tree f~1^{tree} -p main -m new-a); E=$(git commit-tree f^{tree} -p $A -m new-e)
git reset -q --hard $E; git switch -q s; git rebase -q f 2>/dev/null
git log --format=%s main..s | tr '\n' ' '; echo                   # c old-e new-e new-a
git switch -q t; echo 4 > d; git add d; git commit -q -m d; git rebase -q f 2>/dev/null
git log --format=%s main..t | tr '\n' ' '; echo                   # d old-e new-e new-a
```

The refusal loses on the use the command serves: a slot of the pool of
`design@knowledge-architect@pool-component`, taken at a commit of the branch for a reviewer, stays
detached at that commit after its release, so a refusal that counts other worktrees' HEADs refuses
every reword of a branch reviewed in the pool, an occasion `reword` exists for: the repair
of a message after a review. Measured on this repository with git 2.53.0, after the review of the
branch that built `reword`: `git worktree list --porcelain` shows a released slot detached at a
commit of `merge-base(origin/main, HEAD)..HEAD`. Whether the plan names such a ref is open in
`issue@history@the-dropped-options-of-reword-wait-for-triage`, which lists the triocfd tool's
`--allow-other-refs`.

**Relies on:**

- `design@knowledge-architect@pool-component`

### `reword` admits uncommitted changes in the working tree and the index, and writes neither `##reword-admitted-with-a-dirty-tree`

`reword` writes each new commit with its old commit's tree and moves only the branch ref, so the
index and the working tree are as valid after it as before: it reads no `git status`, writes neither,
and checks before the move that the tree at HEAD is unchanged and that every rewritten commit keeps
its tree, its `author`, `committer` and `encoding` headers, and every commit it did not name its
message. Its undo is printed as the compare-and-swap of the branch ref, never `git reset --hard`,
which would destroy the dirty tree it admits. Why a history edit that changes no tree runs with
uncommitted changes, over the clean-tree rule for every history edit, is the second exception of
`design@knowledge-architect@history-edited-only-with-a-clean-tree`. It reads no `git status`, since
it admits a dirty tree and so asks nothing of its state.

**Relies on:**

- `design@knowledge-architect@history-edited-only-with-a-clean-tree`

## `list-large-paths`

### `list-large-paths` takes a size threshold alone, 512 KiB by default `##list-large-paths-takes-a-size-alone`

`list-large-paths` takes `--min-bytes <size>`, 512 KiB by default, the triocfd tool's value, read as
reached at or above the size. The triocfd tool's line threshold, `--min-lines`, and its section of
Git LFS pointers are not built, and wait in
`issue@history@list-large-paths-lacks-lfs-pointers-and-a-manifest-default`. The size alone over
either kept: the session ranked the work each would add to the first commands above its use, which
no goal ranks.

## `move-commits` and `squash-scattered`

### The fold of fixups is `squash-scattered --fixups`, and the rebase onto a moved main is `move-commits --onto`, each a mode of a command and not a command of its own `##fold-and-rebase-are-modes`

`squash-scattered --fixups` folds each `fixup!`, `amend!` and `squash!` commit of the range into its
target, chosen by git's autosquash convention, in git's order, among the commits before it: the
subject with every prefix removed is the whole subject of a commit that is not itself folded, the
first in range order; else, where it holds no space, a commit id of four digits or more, or its
beginning; else the beginning of a subject, the first in range order. A subject is the first
paragraph of a message, its lines joined by one space, as `%s` of `git log` reads it. Each folded commit's change joins its target's at the target's position, by `git`'s `fold`, since
a fold is an operation in git's terms, per `design@git@replay-and-fold-answer-one-commit-at-a-time`;
the target keeps its message for `fixup!`, takes the body of an `amend!`, and takes its own
message, a blank line, then the body of a `squash!`, byte for byte, a body being the message after
its subject paragraph and every blank line that follows it; an `amend!` after a `squash!` of the
same target is appended as a `squash!` is, as git does, and an empty body appends nothing. Two
departures from git: a `squash!` body is kept byte for byte, where git's cleanup deletes its lines
opening with `#`, the white space that ends a line, a run of blank lines and the blank lines at its
end, and ends it with a line feed, since every rewrite of the crate keeps a message byte for byte;
and a fixup whose only match comes after it, or that
matches no commit of the range, is refused in the plan, naming it, where git leaves it unfolded
without a word. `move-commits --onto <rev>` replays every commit of the range,
`merge-base(base, HEAD)..HEAD`, onto `<rev>`, in its order; it takes no named commit and no
`--after`. Both run the merge replay of
`design@history@a-tree-changing-rewrite-replays-by-merge-tree`, with its check before the move,
`design@history@a-replay-is-verified-before-the-move`, and its backup ref.

The rival, dropping the fold, since
`GIT_SEQUENCE_EDITOR=true git rebase -i --autosquash --keep-base <base>` already does it, loses on
four points: the harness refuses that command line in places, as it refused a subagent
`GIT_SEQUENCE_EDITOR`; it checks nothing, and a git before 2.44 folds nothing and exits 0 where `-i`
is left out, which the release notes of 2.44.0 imply, `path@history@docs/grounding/git.md`; a
conflict leaves a stopped rebase, with the project's hooks run; and a `squash!` body loses its lines
opening with `#` to the editor's cleanup. The plain `git rebase <base>` onto a moved main loses to the
mode, which leaves no stopped rebase, checks that every commit carried over, and keeps the old head
in a backup ref. Measured by `cargo test -p knowledge-architect-history --test autosquash`:
on the git that runs it, git's autosquash gives each row's outcome, and `--fixups` the same trees and
messages byte for byte but in the two departures. A mode, over a `fold` command of its own: a
separate command duplicates the gathering, its loop, its check and its backup ref, which
`squash-scattered` holds. The owner expects the rebase mode to be rarely useful, since a rebase onto
a moved main often meets conflicts no regeneration resolves: the owner's report of expected use.


**Relies on:**

- `design@git@replay-and-fold-answer-one-commit-at-a-time`
- `design@history@a-tree-changing-rewrite-replays-by-merge-tree`

### `squash-scattered` gathers the commits it names at an anchor, the oldest by default, its message theirs oldest first `##a-gather-sits-at-its-anchor`

Without `--fixups`, `squash-scattered` takes two named commits of the range or more and writes one
commit where the anchor sat: `--anchor oldest|newest|<commit>`, `oldest` by default, the anchor one
of the named commits, the gather a fold of `git` whose target is the anchor. Its message is the
named commits' messages, oldest first, joined by one blank line, byte for byte;
`--message-file <file>` gives it instead, read byte for byte, and `--keep-anchor-message` keeps the
anchor's, the name of tcfd's `--fixup` changed since `--fixups` names the fold. It takes no `-m`, as `reword` takes none, per
`design@history@reword-takes-each-message-from-a-file`, and writes no trailer block, since every
rewrite of the crate keeps a message byte for byte. A gather that moves a change past a commit that
touches the same lines meets the merge replay's conflict and its check of the tree at HEAD, like
any other rewrite that keeps the tree. `oldest` over `newest` by default, which would keep the
gathered commit where the last change landed: the choice weighs the reader of the gathered commit
against the length of its command line, which no goal ranks, and the ranking is the session's.

## Every rewrite

### A rewrite refuses a range holding a merge commit, the parents read from each commit's stored object `##a-rewrite-refuses-a-merge-read-from-the-stored-parents`

Every rewrite reads each commit of the range from its raw object, by `read_commit_object`, and
refuses, exit 1 in the plan run, where a commit's stored object does not name exactly one parent,
the commit before it, the merge base for the first. The check is `reword_refusals` of `git`, which
the plan run and `git`'s `reword` both make over the same objects, per
`design@git@stored-objects-read-whatever-replace-refs-and-grafts-say`, so a merge hidden by a replace
ref or a grafts line is refused. `goal@serves-one-kind-of-project` builds nothing for merge commits:
a failure on a repository with merges is no defect of knowledge-architect. The refusal keeps a
rewrite from replaying a merge as a linear commit, which would drop its other parent's line from the
branch. A tree-changing rewrite makes the same refusal through `git`'s `fold`, which reads each
commit's stored object and refuses, before any write, one that does not name exactly one parent,
`ReplayError::NotOneParent`, which the plan reports, exit 1. `list-large-paths` reads the range and rewrites nothing, so it needs no refusal: it reads a
merge along its first parent.

**Relies on:**

- `design@git@stored-objects-read-whatever-replace-refs-and-grafts-say`

### A rewrite runs only where HEAD names a branch under `refs/heads/` `##a-rewrite-runs-on-a-branch-alone`

Every rewrite refuses, exit 1 in the plan run, a detached HEAD and a HEAD that is a symbolic ref to a
ref outside `refs/heads/`, such as a tag or a remote-tracking ref, naming the target, which
`full_ref_name` of `HEAD` gives. `current_branch` of `git` answers a branch under `refs/heads/` alone,
and an error for a failed git, distinct from a detached HEAD, so a failure is exit 2 and a HEAD on no
branch the refusal of exit 1. A rewrite moves the branch it names by compare-and-swap, per
`design@git@ref-writes-never-overwrite-another-writer`, and keeps it in the backup ref's name; the
rival, any ref HEAD points at taken for the branch, moves a tag in `reword --apply`.

## The tree-changing rewrites

### A tree-changing rewrite replays its commits by `git`'s merge replay, and stops with no ref moved at a conflict no regeneration resolves `##a-tree-changing-rewrite-replays-by-merge-tree`

`move-commits` and `squash-scattered` hand `git`'s `fold` the range's commits in their new order,
the parent of the first, and the folds, per `design@git@replay-and-fold-answer-one-commit-at-a-time`,
and decide each step `git` answers. A step whose merge conflicts only at paths that the step's own
regeneration writes keeps the merged tree, per
`design@history@generated-files-regenerated-through-a-hook`; any other conflict refuses the plan, exit 1, naming the commit and the paths, with no ref moved and the
working tree untouched, and the agent falls back to a hand rebase. The run leaves no stopped rebase,
checks nothing out while it replays, runs no hook of the project, and needs no sequence editor. The
rivals, a scripted `git rebase -i` and `git replay`, are `rejected@git@scripted-rebase-replays-the-commits`
and `rejected@git@git-replay-replays-the-commits`; the history crate composing the loop from
`merge_tree` and the writes of commits itself loses to
`principle@an-operation-in-git-s-terms-is-the-library-s`, since a replay is an operation in git's
terms. Measured by `cargo test -p knowledge-architect-history --test matches_rebase`: on the four histories
built from the triocfd tool's fixtures and a fifth of its own, each move and gather gives the trees
a scripted `git rebase -i` with the same todo gives, or stops where it stops, but one gather at
the oldest commit, which the rebase completes with another tree at HEAD and the verification of
`design@history@a-replay-is-verified-before-the-move` refuses, since a gather keeps the tree at
HEAD. What the run does with the working tree is
`design@history@a-tree-changing-rewrite-needs-a-clean-tree-and-brings-it-to-the-new-tip`.

**The floor.** Both commands need git 2.40, per
`design@git@merge-replay-needs-git-2-40`, and report `git`'s refusal below it, `ReplayError::GitTooOld`, as a run that
could not answer, exit 2, nothing written; the other commands need the checker's git 2.38.

**Relies on:**

- `principle@an-operation-in-git-s-terms-is-the-library-s`
- `design@git@replay-and-fold-answer-one-commit-at-a-time`
- `design@git@merge-replay-needs-git-2-40`

### A tree-changing rewrite refuses a working tree that is not clean, and an untracked entry the update would write, and brings the working tree to the new tip once the branch has moved `##a-tree-changing-rewrite-needs-a-clean-tree-and-brings-it-to-the-new-tip`

The rewrite of `design@history@a-tree-changing-rewrite-replays-by-merge-tree` refuses, exit 1, a
working tree that `git`'s `worktree_clean` finds not clean, untracked files included, naming each
path, since the update after the move overwrites what it holds, per
`design@knowledge-architect@history-edited-only-with-a-clean-tree`.
The update writes over the index and the working tree, a departure from
`principle@a-tool-s-writes-lose-nothing-the-project-wrote` that it argues: every byte it
overwrites in a tracked file is held by the old tip, which the backup ref reaches, and the clean
tree it requires leaves nothing uncommitted there. An ignored file is no part of an unclean tree, and the update would
overwrite one at a path the new tip tracks: measured with git 2.53.0, `git status --porcelain`
prints nothing over it and `git read-tree -u -m` exits 0 having written the tracked content, which
`an_ignored_file_the_new_tip_would_overwrite_is_refused` of `path@history@tests/replay.rs` takes
again with the refusal removed. So
the rewrite asks `git`'s `untracked_entries` once the replay is verified, and refuses, exit 1 in the
plan run as with `--apply`, an untracked entry at which the update would write: the path itself, a
directory that holds it, or a file where it needs a directory, per
`principle@a-tool-s-writes-lose-nothing-the-project-wrote`, which gives an ignored file a writer
must not lose. The rival, `git rebase`'s behaviour, overwrites it, since git holds an ignored file
expendable, and an ignored file such as `CLAUDE.local.md` holds work no commit holds. Once the branch has moved, `git`'s `update_worktree` brings the index and
the working tree to the new tip, per `design@git@worktree-brought-to-the-new-tip-after-the-branch-moves`,
so `git status` prints nothing after the run; where it fails, the run is exit 1 and prints the
backup ref and the undo of `design@history@a-replay-is-undone-by-a-compare-and-swap-and-a-tree-update`, since the ref has moved, per `design@check@fix-exit-code-after-a-write`.

**Relies on:**

- `design@git@worktree-brought-to-the-new-tip-after-the-branch-moves`
- `design@knowledge-architect@history-edited-only-with-a-clean-tree`
- `principle@a-tool-s-writes-lose-nothing-the-project-wrote`

### A replay is undone by a compare-and-swap of the branch and a tree update, never by a reset `##a-replay-is-undone-by-a-compare-and-swap-and-a-tree-update`

The undo that a tree-changing rewrite prints, after `--apply` and where the update of
`design@history@a-tree-changing-rewrite-needs-a-clean-tree-and-brings-it-to-the-new-tip` fails, is
two commands: the compare-and-swap of the branch back to the old head, per
`design@git@ref-writes-never-overwrite-another-writer`, then `git read-tree -u -m <new> <old>`,
which refuses where a tracked file it would write no longer holds the new tip's. The rival, the
triocfd tool's `git reset --hard <old>`, moves the branch whatever it holds and overwrites every
tracked change of the working tree and the index, which
`design@knowledge-architect@no-operation-loses-content` counts as lost. The tree update still
overwrites an ignored file at a path the old head tracks and the new tip does not, one created
after the move, as the forward update would without the refusal before it: the undo is a command
an agent runs, with no such refusal, a loss that rule forbids and
`issue@history@the-printed-undo-overwrites-an-ignored-file` records.

**Relies on:**

- `design@git@ref-writes-never-overwrite-another-writer`
- `design@knowledge-architect@no-operation-loses-content`

### A replay is verified against its plan, byte for byte, before the move `##a-replay-is-verified-before-the-move`

`--apply` of `move-commits` and `squash-scattered` compares what the replay of
`design@history@a-tree-changing-rewrite-replays-by-merge-tree` wrote with what the plan planned,
byte for byte, before the backup ref and the move: the count of commits; each commit's `author`,
`committer` and `encoding` headers, and its message, a fold's for a target; the tree at HEAD,
unchanged, for every rewrite but `move-commits --onto`, which carries each change onto a new base;
and, for each commit that is no fold target and met no conflict, the patch-id of its change over
the paths other than the generated files its regeneration wrote, taken with no line of context,
since `git patch-id` hashes every line of a hunk, so a change carried next to another commit's
change would otherwise differ, as `patch_id`'s unit test in `path@git@src/history.rs` measures. A difference refuses, exit 1, no ref moved, in the plan run as with
`--apply`, since the plan run writes the same commits, per `design@history@report-before-apply`; a
change carried across a rename on the new base differs by its paths and is refused, which leaves
a hand rebase. So a gather or a move
whose merge leaves the tree at HEAD changed is refused, where a rebase would write it. The rivals:
no check, which takes the merge's word for a reorder git judges clean; and the triocfd tool's
positional check, which misses a moved commit whose change differs while the tree at HEAD stays
equal.

### Each tree-changing rewrite writes the generated files of each new commit again through a hook, which resolves a conflict confined to them `##generated-files-regenerated-through-a-hook`

The hook is the trait `TreeFixer` of the history crate: a commit's tree with its generated files
written again, and the path of each. The merge replay calls it on each new commit's tree, the
merged tree first written as a commit no ref reaches, so the hook reads a commit as every reader of
a revision does. A conflict is resolved only where each of its paths is one that commit's own
regeneration writes: a path generated by another commit's tree, such as the tip's, is no function
of this one's, and the merge's content there would stay. `cli` implements it over `check`'s generated files of a commit, per
`design@check@check-publishes-the-generated-files-of-a-commit`, and passes it to `run` where a
manifest is found, so the history crate depends on `git` alone, per
`design@history@history-depends-on-git-alone`. With no manifest the rewrite runs with no hook, and a
conflict in what would be a generated file stops it, since
`goal@serves-one-kind-of-project` admits making what knowledge-architect provides usable outside a
target project "doing there what it does for a target project": the behaviour is the same, with
what needs a target project left out, and no behaviour of its own is built there. `reword` changes no tree and runs none.

In a project whose gates run `commits` over a branch, a rewritten branch whose commits keep the
generated files of their old trees fails that gate, and no command repairs it; the owner reported
not believing that a reorder conflicted often in triocfd, and that in this repository it may
be more likely, due to the generated indexes. A
conflict confined to generated files is resolved by the regeneration, since
`principle@generated-files-are-pure` makes each a function of the rest of the tree, so the side the
merge took is overwritten by the one the tree needs. The hook is a writer of the generated files:
where `check` refuses the tree, as every writer does over an incomplete model, per
`design@knowledge-architect@a-writer-refuses-over-an-incomplete-model`, and over a crate's changelog it cannot
read, per `design@model@assembled-file-not-overwritten`, `FixError::Refused` refuses the plan,
exit 1, naming the commit of the range and the commit written for the hook that the reason names; a failure of git, `FixError::Failed`, is exit 2. Measured by
`cargo test -p knowledge-architect-testing --test history_replay`: a reorder whose commits each
write the root's issue index conflicts in it at both commits, and leaves a branch that `commits`
passes at every commit.

The rivals: leaving the regeneration out loses to the gate a rewritten branch would fail, above. Running a `klarch index` found on `PATH` loses since the history commands are
commands of `klarch`, so the call is in-process, with no path to search and no version to match. A
separate command that applies the checker's fixes across the branch, and `--exec <command>` run
after each replayed commit, each run after the commit is written, so neither resolves a conflict met
during the merge; a command the caller names can also be a project's gates, which are a tool of their own. A callback type of `git` loses to `git` answering each step and the history
crate deciding, per `design@git@replay-and-fold-answer-one-commit-at-a-time`.

The hook covers the replays the history commands drive, and no stopped `git rebase` or
cherry-pick: covering a git command outside those the history commands provide has no bound on the
cases to handle.

**Relies on:**

- `principle@generated-files-are-pure`
- `design@check@check-publishes-the-generated-files-of-a-commit`
- `design@knowledge-architect@a-writer-refuses-over-an-incomplete-model`
- `design@model@assembled-file-not-overwritten`
- `design@git@replay-and-fold-answer-one-commit-at-a-time`
- `design@history@history-depends-on-git-alone`

### A tree-changing rewrite refuses, in its plan, a commit it would leave changing no file `##a-rewrite-refuses-a-commit-it-empties`

Where a commit's last step of the replay leaves its tree equal to its new parent's, and the commit,
or a commit the rewrite gathers into it, changed a file before the rewrite, the plan names it as a
commit the rewrite empties, and refuses, exit 1, no ref moved. A fold whose fixup undoes its
target's change, a gather whose commits undo each other, and a move whose change is already in the
commits before it, produce one. A commit that changed no file before the rewrite, gathered with
commits that changed none either, is kept as it is, as `git rebase` keeps a commit empty from the
start; judging the target alone would let a gather at an empty anchor write an empty commit. GitHub's rebase merge drops a commit that changes no file, and its message with it,
per `design@knowledge-architect@a-record-rides-on-a-commit-that-changes-a-file`, so an emptied
commit's record would not reach the main branch. The rivals, writing the empty commit and leaving
it to the merge to drop, and dropping it in the rewrite, each lose its message without a word; the
refusal leaves the agent to reword another commit or gather it.

**Relies on:**

- `design@knowledge-architect@a-record-rides-on-a-commit-that-changes-a-file`

## Every command

### With no merge base of the base and HEAD, the run is refused, exit 2, naming both causes `##no-merge-base-refused-naming-both-causes`

The range is `merge-base(<base>, HEAD)..HEAD`. With no merge base, every command but `backups` is
refused, exit 2, naming the two causes, histories with no common commit and a shallow clone, told
apart by `is_shallow`, and, in a shallow clone, the repair `git fetch --unshallow`. The rival,
reading the absent merge base as an empty range, would answer a question the run could not ask.

### A shallow clone runs where the merge base of the base and HEAD exists `##a-shallow-clone-runs-where-the-merge-base-exists`

A command runs in a shallow clone where the merge base exists. Measured with git 2.53.0, the Debian
package: in a clone cut by a depth that holds no common commit, `git merge-base` exits 1, printing
nothing, and from the depth that holds one it names the fork point and the range is the branch's
whole, so on a linear range, the one every rewrite admits, the range is complete or absent, never
short. The origin's `main` holds `m1`, `m2`, `m3`, and a branch `feat` holds `f1`, `f2`, `f3` over
`m3`, cloned with `--depth <d> --no-single-branch --branch feat`:

| origin | depth | `--is-shallow-repository` | merge base | range |
| --- | --- | --- | --- | --- |
| `main` at `m3` | 2 | `true` | exit 1 | absent |
| `main` at `m3` | 3 | `true` | exit 1 | absent |
| `main` at `m3` | 4 | `false` | `m3` | `f1 f2 f3` |
| `main` moved on to `m5` | 2 | `true` | exit 1 | absent |
| `main` moved on to `m5` | 3 | `true` | exit 1 | absent |
| `main` moved on to `m5` | 4 | `true` | `m3` | `f1 f2 f3` |
| `main` moved on to `m5` | 5 | `true` | `m3` | `f1 f2 f3` |

At depth 4 over `main` at `m3` the clone holds every commit, and git reports it not shallow. The
script, run in a new empty directory, takes the measurement again:

```sh
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@e GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@e
git init -q -b main work; (cd work; git config commit.gpgsign false
  for i in 1 2 3; do git commit -q --allow-empty -m m$i; done
  git checkout -qb feat; for i in 1 2 3; do git commit -q --allow-empty -m f$i; done
  git checkout -q main)        # for the second half: git commit -q --allow-empty -m m4, then m5
git clone -q --bare work origin.git
for d in 2 3 4; do git clone -q --depth $d --no-single-branch --branch feat "file://$PWD/origin.git" c$d
  (cd c$d; git rev-parse --is-shallow-repository; mb=$(git merge-base origin/main HEAD)
   echo "exit $?"; [ -n "$mb" ] && git log --format=%s --reverse $mb..HEAD)
done
```

The rival, every shallow clone refused, refuses ranges the measurement shows complete.

### A failed git is exit 2 in the history crate before any ref is created or moved, never an empty answer `##history-reads-a-failed-git-as-exit-2`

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

### Every history command refuses `GIT_INDEX_FILE` at the crate's entry, before it runs git `##every-command-refuses-the-index-file-variable-at-the-entry`

Every command of `klarch history` is refused, exit 2, while `GIT_INDEX_FILE` is set, by
`refuse_index_file` of `path@history@src/lib.rs`, which the crate's entry `run` calls before it runs
git and `cli` calls before it asks git for the top level, under the rule of
`design@git@index-file-variable-kept` that an operation that belongs to no commit refuses the
variable: no history command judges a commit's tree, and a rewrite that updates the working tree once
the branch has moved would write the index the variable names, another index than the repository's,
while the repository's own index stayed at the old tip. The refusal sits at the entry every history
command shares, as `init`'s sits in `create`, so a command added later is refused with the others;
the rival, a refusal in each command, leaves a command added without it unrefused.

**Relies on:**

- `design@git@index-file-variable-kept`

### The base is `--base`, or the manifest's `[history] base`, and with neither the run is refused `##range-and-base`

`--base <rev>` overrides the key; with neither, the run is refused, exit 2, naming both repairs. The
key is a built-in table of the manifest, `[history]` holding `base` alone and refusing every other key,
per `design@model@an-extension-claims-its-manifest-tables`, which `Manifest::history_base` answers;
`cli` reads it and hands it over, so the crate reads no manifest. Where no manifest of the repository
is found, the key cannot exist, so `--base` is needed there. The rivals lose: the base always
required, as `commits` takes its range, meets no criterion the key fails, at the cost of an argument
at every run, while `principle@nothing-of-a-project-is-compiled-in` has a project's own files declare
what a tool reads; `origin/HEAD` as the default is a guess the project cannot correct, since a clone
may have no such ref, or one naming another branch than the one the project merges into.

**Relies on:**

- `design@model@an-extension-claims-its-manifest-tables`
- `principle@nothing-of-a-project-is-compiled-in`

### A revision the caller names is resolved once, and every later question to git takes what it resolved `##a-revision-is-resolved-once`

The base is resolved by `resolve_revision` of `git`, one run of `git rev-parse` that gives its commit
and the full name of the ref it names, and a commit named to `reword`, `move-commits` or
`squash-scattered`, and the revision of `--after`, `--onto` or `--anchor`, by `commit_of`; every later
invocation takes the resolved ids, and the plan's line on the base reads the reflog of the resolved
full name. A revision that names nothing is the refusal of an argument, exit 2, the run that could
not answer, per `principle@exit-code-ladder`. The rival, the
caller's text handed to each invocation that needs it, reads a ref that moves between two
invocations twice, so a plan could describe the commit of one state and the ref of another.

### The plan prints the base, and when a remote-tracking base last moved `##a-stale-base-shows-in-the-plan`

The plan of a rewrite prints the base and, where it is a remote-tracking ref, when that ref last
moved, read from its reflog by `ref_last_moved` of `git`, or that the reflog holds no entry, the
ordinary state of a fresh clone, so a stale base, whose range holds commits already on the main
branch, shows in the plan. The rival, a plan with no such line, shows the commits of a stale base as
the branch's own with nothing that names the cause. Measured with git 2.53.0, the Debian package: on
a fresh clone, `refs/remotes/origin/main` has no reflog entry, even with
`core.logAllRefUpdates=true`, so `git reflog show` prints nothing and exits 0, and
`.git/logs/refs/remotes/origin/` holds `HEAD` alone; a fetch that moves nothing adds no entry; after
a fetch that moves it, the reflog holds one entry, printed `origin/main@{<seconds>}`. The script, run
in the directory of the script of `design@history@a-shallow-clone-runs-where-the-merge-base-exists`,
with its `work/` and `origin.git/`:

```sh
git -c core.logAllRefUpdates=true clone -q "file://$PWD/origin.git" r
(cd r; git config core.logAllRefUpdates true
 git reflog show --date=unix --format=%gd -n 1 refs/remotes/origin/main --; echo "exit $?"
 git fetch -q; git reflog show --date=unix --format=%gd -n 1 refs/remotes/origin/main --)
(cd work; git commit -q --allow-empty -m m6; git push -q ../origin.git main)
(cd r; git fetch -q; git reflog show --date=unix --format=%gd -n 1 refs/remotes/origin/main --)
```

### Every command reports its plan by default, and writes a ref only with `--apply` `##report-before-apply`

Without `--apply`, a rewriting command prints its plan and whether `--apply` would succeed, exit 0
where it would and 1 where it would refuse, a negative answer about its subject per
`principle@exit-code-ladder`, and moves no ref; a refusal by arguments is exit 2 and
writes nothing, per `principle@a-refusal-by-arguments-writes-nothing`. A plan run of `reword` writes no
object and makes every check `--apply` makes before it writes: those of `reword_refusals` of `git`
over the commits' raw objects, and git's own object check over each new commit object, by
`reword_object_refusal` of `git`, which hashes each with `git hash-object` without `-w`, so a new
commit git refuses to write, such as one whose author line names no email, is refused by the plan.
The rival, a plan that makes only the replay's own checks, those of `reword_refusals`, writes no
object either, and loses on the rule above: its exit 0 would promise an `--apply` that git then
refuses. Measured with git 2.53.0 by this script, run in a new empty directory:
`git hash-object -t commit --stdin` without `-w` refuses an author line with no email and a NUL
byte in the message, exit 128 each, and the count of loose objects stays `0`:

```sh
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null
git init -q r; cd r; T=$(git hash-object -t tree /dev/null); git count-objects -v | head -1   # count: 0
printf 'tree %s\nauthor t 1 +0000\ncommitter t <t@e> 1 +0000\n\nm\n' $T | git hash-object -t commit --stdin; echo $?   # 128
printf 'tree %s\nauthor t <t@e> 1 +0000\ncommitter t <t@e> 1 +0000\n\nm\0n\n' $T | git hash-object -t commit --stdin; echo $?   # 128
git count-objects -v | head -1                                                     # count: 0
```

A plan run of a tree-changing command, `move-commits` or `squash-scattered`, writes objects and no
ref: `git merge-tree --write-tree` writes each tree it computes, and each commit is written so that
the next step merges onto it and the hook reads it, as `--apply` writes them. No ref reaches them,
and git's gc removes them. So it makes every check `--apply` makes, the hook's and the verification
before the move of `design@history@a-replay-is-verified-before-the-move` included, over the
same objects; a refusal by arguments still comes before any object is written. The rival, a plan run
that writes nothing, could not merge a step onto the one before it, nor tell a conflict from a clean
merge.

With `--apply`, the run writes the new commits, verifies them against the old before it moves
anything, creates the backup ref, per `design@history@old-head-kept`, moves the branch by
compare-and-swap, and prints the backup ref and the undo command. A refusal of the plan's checks and
a verification that fails are exit 1, no ref moved; a failure of git before any ref is created or
moved is exit 2; a failure after is exit 1, since code 2 promises an untouched tree, per
`design@check@fix-exit-code-after-a-write`. The rival, apply by default with a dry run on request,
saves one call and loses the moment where the agent reads the plan before it acts, which serves an
agent's safety.

**Relies on:**

- `principle@exit-code-ladder`
- `principle@a-refusal-by-arguments-writes-nothing`
- `design@check@fix-exit-code-after-a-write`

### The commands print concise plain lines with no colour `##history-output-shape`

Each command prints what an agent needs to judge its operation, the range, the plan, the checks that
passed, the backup ref and the undo command, as plain lines, with no styling and no prose. The
triocfd tool's coloured, longer report served mostly a human reader, as the owner reported.

### The commands print text alone, with no JSON form `##history-prints-text-alone`

The text is internal, since `design@knowledge-architect@printed-output-internal-unless-named` names none of it: the agent that runs a
command reads it. The rival, a JSON output, adds a
second form of the same lines, which, the session assumed, no reader asks for.

**Relies on:**

- `design@knowledge-architect@printed-output-internal-unless-named`

## The old head

### Every rewrite keeps the old head in a backup ref before it moves the branch `##old-head-kept`

A rewrite with `--apply` creates `refs/klarch-history/<command>/<branch>/<UTC YYYYMMDDTHHMMSSZ>` at
the old head, after its verification and before the branch moves, by `create_unique_ref`, which takes
the suffix `-<n>` where the name exists, and prints its name with the undo command. No command drops
a backup ref by itself. The rival, relying on the remote as the safety net, as the triocfd tool does,
leaves a branch not yet pushed with no copy on origin, and the reflog, the only other place that
keeps the old head after the rewrite where no other ref holds it, counts as a loss under
`design@knowledge-architect@no-operation-loses-content`; the owner reported that agents kept losing
commits in history edits, and that recovering from the reflog was painful.

**Relies on:**

- `design@knowledge-architect@no-operation-loses-content`

### `backups` drops, with `--apply`, only a backup ref whose commits another ref holds `##backups-drop-only-what-another-ref-holds`

`klarch history backups [--older-than <n>d] [--drop <ref>...] [--apply]` lists every backup ref,
marking each that holds a commit no other ref holds. `--older-than` selects the backup refs older than
n days by the time in their name, and `--drop` the refs it names, each only where another ref holds
its commits; a `--drop` naming a backup ref that holds a commit no other ref holds refuses the whole
run, exit 1, nothing dropped, naming the ref and each such commit. Another ref holds a backup ref's
commits where `commits_only_reached_by` of `git`, with the prefix `refs/klarch-history/` excluded,
finds none, its holders being those of `design@history@a-holder-reaches-the-commits-through-no-backup-ref`;
another backup ref holds nothing, per `design@history@another-backup-ref-holds-nothing`; and a
grafts file holds nothing, per
`design@git@stored-objects-read-whatever-replace-refs-and-grafts-say`. So no command of the crate
loses content, per `design@knowledge-architect@no-operation-loses-content`; deleting a backup ref that alone holds a
commit stays an operation by hand, `git update-ref -d <ref>`, which `goal@the-owner-decides` reserves
to the owner as an action that cannot be undone. The rivals, a drop by age or by name whatever the
backup ref holds, lose a commit no other ref holds for a branch never pushed, or after a rewrite that
changes trees.

**Relies on:**

- `design@knowledge-architect@no-operation-loses-content`
- `design@git@stored-objects-read-whatever-replace-refs-and-grafts-say`
- `design@history@a-holder-reaches-the-commits-through-no-backup-ref`
- `design@history@another-backup-ref-holds-nothing`

### A holder of a backup ref's commits is a ref or a worktree's HEAD followed to the end of its chain, one ending under the backup prefix holding nothing, and no HEAD of a worktree git marks prunable is one `##a-holder-reaches-the-commits-through-no-backup-ref`

The holders `commits_only_reached_by` of `git` counts, with the prefix `refs/klarch-history/`
excluded, are every ref whose own name, and whose target where it is a symbolic ref, followed to the
end of its chain, lie outside the prefix, and the HEADs of the worktrees of
`design@history@a-worktree-head-holds-a-backup-ref-s-commits`, each followed to the end of its chain
in the same way. Nothing else is a holder, a reflog entry included, per
`design@history@no-reflog-entry-holds-a-backup-ref-s-commits`. A holder is what still reaches the
commits once the backup ref is dropped, so a drop it allows loses nothing at the moment of the
drop, per `design@knowledge-architect@no-operation-loses-content`:

- a symbolic ref or a HEAD whose chain ends under the prefix reaches them through a backup ref, so
  dropping that backup ref leaves it dangling and the commits reached by nothing: counted, it
  would make the backup ref its own holder;
- a worktree git marks prunable, its directory removed, loses its record with its HEAD at
  `git worktree prune`, and a locked worktree whose directory is gone is not marked prunable and
  keeps its HEAD.

The nearest rival, git's own reachability, `git rev-list <tip> --not
--exclude=refs/klarch-history/* --all`, counts each ref by its own name and every worktree's HEAD:
it counts a symbolic ref into the prefix, which `--exclude` does not match, and the HEAD of a
prunable worktree, and with either as the one holder `backups --apply` drops the backup ref and the
commits are then reached by no ref, the second once the record is pruned. Measured with git 2.53.0,
each script run in a new empty directory. The first, by this script: `%(symref)` of
`for-each-ref` and the `branch` field of the porcelain listing name the end of a chain of two
symbolic refs, `rev-list` counts the symbolic ref as a holder and prints `0`, and once the backup
ref is dropped no ref contains the commit and the worktree's HEAD dangles:

```sh
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@e GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@e
git init -q -b main r; cd r; git commit -q --allow-empty -m a; git commit -q --allow-empty -m b
O=$(git rev-parse HEAD); git update-ref refs/klarch-history/x $O; git reset -q --hard HEAD~1
git symbolic-ref refs/heads/s refs/klarch-history/x; git symbolic-ref refs/heads/s2 refs/heads/s
git for-each-ref --format='%(refname) %(symref)' refs/heads/s2    # refs/heads/s2 refs/klarch-history/x
git worktree add -q --detach ../w; git -C ../w symbolic-ref HEAD refs/heads/s2
git worktree list --porcelain | grep '^branch'                    # main, then refs/klarch-history/x
git rev-list $O --not --exclude='refs/klarch-history/*' --all | wc -l     # 0
git update-ref -d refs/klarch-history/x
git for-each-ref --contains $O | wc -l; git -C ../w rev-parse -q --verify HEAD || echo dangling  # 0, dangling
```

The second, by this script: its listing marks the removed worktree `prunable` and the removed
locked one `locked` alone, and it prints `0`, `0` after `git worktree prune`, which keeps the
locked record, and `1` once that record is unlocked and pruned too:

```sh
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@e GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@e
git init -q -b main r; cd r; git commit -q --allow-empty -m a; git commit -q --allow-empty -m b
O=$(git rev-parse HEAD); git update-ref refs/klarch-history/x $O; git reset -q --hard HEAD~1
git worktree add -q --detach ../wt $O; git worktree add -q --detach ../lk $O; git worktree lock ../lk
rm -rf ../wt ../lk; git worktree list --porcelain           # wt: prunable; lk: locked alone
git rev-list $O --not --exclude='refs/klarch-history/*' --all | wc -l     # 0
git worktree prune; git rev-list $O --not --exclude='refs/klarch-history/*' --all | wc -l  # 0
git worktree unlock ../lk; git worktree prune
git rev-list $O --not --exclude='refs/klarch-history/*' --all | wc -l     # 1
```

**Relies on:**

- `design@knowledge-architect@no-operation-loses-content`

### The HEAD of every worktree git does not mark prunable holds a backup ref's commits `##a-worktree-head-holds-a-backup-ref-s-commits`

`commits_only_reached_by` of `git`, with the prefix `refs/klarch-history/` excluded, counts as a
holder the HEAD of every worktree, a bare repository's included, that names a commit, is detached
or on a branch outside the prefix, and whose record `git worktree list --porcelain` does not mark
`prunable`, its chain followed as
`design@history@a-holder-reaches-the-commits-through-no-backup-ref` says. The rival that counts the
refs alone, no worktree's HEAD, refuses a drop that loses nothing at the moment of the drop, per
`design@knowledge-architect@no-operation-loses-content`: a commit checked out detached in another
worktree is held by that HEAD and by nothing else, and git keeps it as it keeps one a ref reaches.
Any holder, a branch included, can move after the drop. Measured with git 2.53.0 by this script, run in a new empty directory: `for-each-ref` names no ref
outside the prefix that contains the commit, and the commit survives the drop of the backup ref,
every reflog expired and `git gc --prune=now`:

```sh
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@e GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@e
git init -q -b main r; cd r; git commit -q --allow-empty -m a; git commit -q --allow-empty -m b
O=$(git rev-parse HEAD); git update-ref refs/klarch-history/x $O; git reset -q --hard HEAD~1
git worktree add -q --detach ../w $O
git for-each-ref --contains $O --exclude='refs/klarch-history/*' | wc -l  # 0
git update-ref -d refs/klarch-history/x
git reflog expire --expire=now --all; git -C ../w reflog expire --expire=now --all
git gc -q --prune=now; git cat-file -t $O                         # commit
```

**Relies on:**

- `design@knowledge-architect@no-operation-loses-content`

### No reflog entry holds a backup ref's commits `##no-reflog-entry-holds-a-backup-ref-s-commits`

`commits_only_reached_by` of `git` counts no reflog entry as a holder of a backup ref's commits. A
reflog entry keeps a commit only until it expires, and `design@history@old-head-kept` counts a
commit that a reflog alone holds as lost, which is why a rewrite keeps a backup ref at all: the
rival, a reflog entry counted as a holder, would let `backups` drop the one ref that keeps the
commit.

**Relies on:**

- `design@history@old-head-kept`

### Another backup ref is no holder of a backup ref's commits `##another-backup-ref-holds-nothing`

`backups` counts no ref under `refs/klarch-history/` as a holder of another backup ref's commits.
The rival, another backup ref counted as a holder, has two backup refs of the same commits each count
as the other's holder, so one run would drop both and lose the commits no other ref holds.

### A ref under the backup prefix that is a symbolic ref, or whose object is no commit, is no backup ref `##a-symbolic-or-non-commit-ref-is-no-backup-ref`

`backups` lists such a ref apart, never selects it, and refuses a `--drop` that names it, exit 2.
The rival, such a ref taken for a backup ref, has the holder test judge what it cannot judge: a
symbolic ref lists its target's commit, and a blob reaches none.
