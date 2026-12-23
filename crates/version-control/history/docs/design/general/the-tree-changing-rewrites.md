# The tree-changing rewrites

## A tree-changing rewrite replays its commits by `git`'s merge replay, and stops with no ref moved at a conflict no regeneration resolves `subject:a-tree-changing-rewrite-replays-by-merge-tree`

`move-commits` and `squash-scattered` hand `git`'s `fold` the range's commits in their new order,
the parent of the first, and the folds, per `design@git@replay-and-fold-answer-one-commit-at-a-time`,
and decide each step `git` answers. A step whose merge conflicts only at paths that the step's own
regeneration writes keeps the merged tree, per
`design@history@generated-files-regenerated-through-a-hook`; any other conflict refuses the plan, exit 1, naming the commit and the paths, with no ref moved and the
working tree untouched, and the agent falls back to a hand rebase. The run leaves no stopped rebase,
checks nothing out while it replays, runs no hook of the project, and needs no sequence editor. The
rivals, a scripted `git rebase -i`, which runs the project's hooks and leaves a stopped rebase
when killed, and `git replay`, an interface git marks experimental, lose as
`design@git@replay-and-fold-answer-one-commit-at-a-time` argues; the history crate composing the loop from
`merge_tree` and the writes of commits itself loses to
`design@knowledge-architect@an-operation-in-git-s-terms-is-the-library-s`, since a replay is an operation in git's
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

- `relies-on` `design@knowledge-architect@an-operation-in-git-s-terms-is-the-library-s`
- `relies-on` `design@git@replay-and-fold-answer-one-commit-at-a-time`
- `relies-on` `design@git@merge-replay-needs-git-2-40`

## A tree-changing rewrite refuses a working tree that is not clean, and an untracked entry the update would write, and brings the working tree to the new tip once the branch has moved `subject:a-tree-changing-rewrite-needs-a-clean-tree-and-brings-it-to-the-new-tip`

The rewrite of `design@history@a-tree-changing-rewrite-replays-by-merge-tree` refuses, exit 1, a
working tree that `git`'s `worktree_clean` finds not clean, untracked files included, naming each
path, since the update after the move overwrites what it holds, per
`design@knowledge-architect@history-edited-only-with-a-clean-tree`.
Updating the index and working tree is part of the requested rewrite.
The backup ref reaches the old tip and the clean tree check establishes
that no uncommitted tracked edits would be lost. An ignored file is no part of an unclean tree, and the update would
overwrite one at a path the new tip tracks: measured with git 2.53.0, `git status --porcelain`
prints nothing over it and `git read-tree -u -m` exits 0 having written the tracked content, which
`an_ignored_file_the_new_tip_would_overwrite_is_refused` of `path@history@tests/replay.rs` takes
again with the refusal removed. So
the rewrite asks `git`'s `untracked_entries` once the replay is verified, and refuses, exit 1 in the
plan run as with `--apply`, an untracked entry at which the update would write: the path itself, a
directory that holds it, or a file where it needs a directory, per
`design@knowledge-architect@a-tool-s-writes-lose-nothing-the-project-wrote`, which gives an ignored file a writer
must not lose. The rival, `git rebase`'s behaviour, overwrites it, since git holds an ignored file
expendable, and an ignored file such as `CLAUDE.local.md` holds work no commit holds. Once the branch has moved, `git`'s `update_worktree` brings the index and
the working tree to the new tip, per `design@git@worktree-brought-to-the-new-tip-after-the-branch-moves`,
so `git status` prints nothing after the run; where it fails, the run is exit 1 and prints the
backup ref and the undo of `design@history@a-replay-is-undone-by-a-compare-and-swap-and-a-tree-update`, since the ref has moved, per `design@check@fix-exit-code-after-a-write`.

- `relies-on` `design@git@worktree-brought-to-the-new-tip-after-the-branch-moves`
- `relies-on` `design@knowledge-architect@history-edited-only-with-a-clean-tree`
- `relies-on` `design@knowledge-architect@a-tool-s-writes-lose-nothing-the-project-wrote`

## A replay is undone by a compare-and-swap of the branch and a tree update, never by a reset `subject:a-replay-is-undone-by-a-compare-and-swap-and-a-tree-update`

The undo that a tree-changing rewrite prints after `--apply` is
one command line: the compare-and-swap of the branch back to the old head, per
`design@git@ref-writes-never-overwrite-another-writer`, then a refresh of the index and `git read-tree -u -m <new> <old>`,
which refuses where a tracked file it would write no longer holds the new tip's. They are joined by `&&`. As two lines,
the second still ran after the first had refused because the branch had moved since, and staged a
reversal of the newer work. Where the update of
`design@history@a-tree-changing-rewrite-needs-a-clean-tree-and-brings-it-to-the-new-tip` fails, only
the first half is printed, since no file was written. The rival, the
triocfd tool's `git reset --hard <old>`, moves the branch whatever it holds and overwrites every
tracked change of the working tree and the index, which
`design@knowledge-architect@no-operation-loses-content` counts as lost. The tree update still
overwrites an ignored file at a path the old head tracks and the new tip does not, one created
after the move, as the forward update would without the refusal before it: the undo is a command
an agent runs, with no such refusal, a loss that rule forbids and
`issue@history@the-printed-undo-overwrites-an-ignored-file` records.

- `relies-on` `design@git@ref-writes-never-overwrite-another-writer`
- `relies-on` `design@knowledge-architect@no-operation-loses-content`

## A replay is verified against its plan, byte for byte, before the move `subject:a-replay-is-verified-before-the-move`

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

## Each tree-changing rewrite writes the generated files of each new commit again through a hook, which resolves a conflict confined to them `subject:generated-files-regenerated-through-a-hook`

The hook is the trait `TreeFixer` of the history crate: a commit's tree with its generated files
written again, and the path of each. The merge replay calls it on each new commit's tree, the
merged tree first written as a commit no ref reaches, so the hook reads a commit as every reader of
a revision does. A conflict is resolved only where each of its paths is one that commit's own
regeneration writes: a path generated by another commit's tree, such as the tip's, is no function
of this one's, and the merge's content there would stay. `cli` implements it over `check`'s generated files of a commit, per
`design@check@check-publishes-the-generated-files-of-a-commit`, and passes it to `run` where a
manifest is found, so the history crate depends on `git` alone, per
`design@history@history-depends-on-git-alone`. With no manifest the rewrite runs with no hook, and a
conflict in what would be a generated file stops it. The commands serve such a repository under
`goal@git-history-tools`, which asks for reshaping a branch into a history readers can follow and
names no behaviour of its own for a repository without a manifest: the behaviour is the same as in
a target project, with what needs a target project left out, and no behaviour of its own is built
there. `reword` changes no tree and runs none.

Two commits editing independent crates can both change the assembled
changelog. Regenerating it after reordering resolves the collision.
A historical handbook is different. The current generator might teach
a method the author of that commit never saw. A conflict confined to
AGENTS.md still needs a human or agent to decide which edition belongs
with that tree. See `design@check@one-list-of-generated-files`.

The hook is a writer of the generated files:
where `check` refuses the tree, as every writer does over an incomplete model, per
`design@check@a-writer-refuses-over-an-incomplete-model`, and over a crate's changelog it cannot
read, per `design@model@assembled-file-not-overwritten`, `FixError::Refused` refuses the plan,
exit 1, naming the commit of the range and the commit written for the hook that the reason names; a failure of git, `FixError::Failed`, is exit 2. Measured by
`cargo test -p knowledge-architect-testing --test history_replay`: a reorder whose commits each
change separate crate changelogs conflicts in the assembled file at both commits, and leaves a branch that `commits`
passes at every commit.

The rivals: leaving the regeneration out loses to the gate a rewritten branch would fail, above. Running a `klarch generate` found on `PATH` loses since the history commands are
commands of `klarch`, so the call is in-process, with no path to search and no version to match. A
separate command that applies the checker's fixes across the branch, and `--exec <command>` run
after each replayed commit, each run after the commit is written, so neither resolves a conflict met
during the merge; a command the caller names can also be a project's gates, which are a tool of their own. A callback type of `git` loses to `git` answering each step and the history
crate deciding, per `design@git@replay-and-fold-answer-one-commit-at-a-time`.

The hook covers the replays the history commands drive, and no stopped `git rebase` or
cherry-pick: covering a git command outside those the history commands provide has no bound on the
cases to handle.

- `relies-on` `design@check@generated-files-are-pure`
- `relies-on` `design@check@check-publishes-the-generated-files-of-a-commit`
- `relies-on` `design@check@a-writer-refuses-over-an-incomplete-model`
- `relies-on` `design@model@assembled-file-not-overwritten`
- `relies-on` `design@git@replay-and-fold-answer-one-commit-at-a-time`
- `relies-on` `design@history@history-depends-on-git-alone`

## A tree-changing rewrite refuses, in its plan, a commit it would leave changing no file `subject:a-rewrite-refuses-a-commit-it-empties`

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

- `relies-on` `design@knowledge-architect@a-record-rides-on-a-commit-that-changes-a-file`
