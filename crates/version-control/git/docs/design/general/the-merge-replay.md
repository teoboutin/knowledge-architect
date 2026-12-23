# The merge replay

## Replaying commits onto a new parent, and folding fixups into their targets, are one function each of `git`, which answers one commit at a time `subject:replay-and-fold-answer-one-commit-at-a-time`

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
git 2.44, per the release notes read in `grounding@version-control@merge-availability`, and whose usage line
opens with "(EXPERIMENTAL!)" in `git replay -h` on git 2.53.0: the replay would rest on an
interface git does not hold stable, and would need a floor above 2.40. That the loop gives a scripted rebase's trees, or
stops where it stops, is measured by `cargo test -p knowledge-architect-history --test
matches_rebase`, over the histories that test describes; one case departs by design, a gather the
rebase completes with another tree at HEAD, which the history crate's verification refuses.

- `relies-on` `design@knowledge-architect@an-operation-in-git-s-terms-is-the-library-s`

## The merge replay needs git 2.40, which `merge_tree` checks before it runs `subject:merge-replay-needs-git-2-40`

Every step of the replay that merges runs `git merge-tree --write-tree --merge-base=<parent>
<new parent> <commit>`, and `--merge-base` is new in git 2.40, per the release notes read in
`grounding@version-control@merge-availability`. So `merge_tree` asks git's version first and refuses below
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

- `relies-on` `design@knowledge-architect@git-crate`

## A rewrite brings the index and the working tree to its new tip by `read-tree -u -m <old> <new>`, once the branch has moved `subject:worktree-brought-to-the-new-tip-after-the-branch-moves`

`update_worktree` of `path@git@src/worktree.rs` runs `git read-tree -u -m <old> <new>` once its
caller has moved the branch from `old` to `new`: each file that differs between the two trees is
written or deleted, and git refuses, changing nothing, where a tracked file it would write
differs from `old`'s in the index or in the working tree. It refreshes the index first. Without
that, a file written again with the same bytes, as `mutate` restores one, made git refuse after the
branch had already moved, per `grounding@version-control@stale-index-entries`. So `git status` prints nothing after a
rewrite run from a clean tree, and a change made to a tracked file between the caller's check and
the update is refused rather than overwritten, per
`design@knowledge-architect@no-operation-loses-content`. An untracked file that an ignore rule
covers, at a path `new` tracks, git overwrites, exit 0, measured with git 2.53.0, so a caller that
must lose nothing asks `untracked_entries` of `path@git@src/repository.rs` first and refuses such a
path itself, as the history crate does, per
`design@knowledge-architect@a-tool-s-writes-lose-nothing-the-project-wrote`. The rival,
`git checkout --force <branch>`, brings the tree along too and overwrites a changed tracked file.
The undo a rewrite prints runs the same command the other way, after the same refresh, `git read-tree -u -m <new> <old>`,
with the same refusal and the same overwrite. It refuses while `GIT_INDEX_FILE` is set, per
`design@git@index-file-variable-kept`, and runs with `gc.auto=0`, per
`design@git@writes-turn-automatic-gc-off`.

- `relies-on` `design@knowledge-architect@no-operation-loses-content`
