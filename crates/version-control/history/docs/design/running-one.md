# Running a rewrite

## Why print a plan first? `subject:report-before-apply`

The commits named may not be the ones meant. The owner asked that the plan be
read in any case, "to avoid mistakes".

### `--apply` writes, and nothing else does

Without it a command prints what it would do, and says whether `--apply` would
succeed. The exit code is 0 if it would and 1 if it would refuse. It is also 0 when there is nothing to do, that is nothing to fold for `--fixups`, nothing to split or to prune, or commits already in place for
`move-commits`. Code 2 means that the
command could not tell, and that no ref has moved.

Agents act on that answer. Many run the plan and `--apply` in one command. So the plan
makes the checks that `--apply` makes, and runs a `--filter` too. For all but `reword` it has to write
commits to do that, which no ref reaches and Git deletes later.

### One case it does not foresee

Git refuses to write a commit whose author line is malformed. Only an import from another
system leaves such a line. The plan of `reword` writes no commits, so it says yes, and `--apply` then stops with
nothing moved. We used to try each commit first. The owner had called such cases "fairly implausible".

### Read the messages yourself

The plan of `reword` shows the old and new first line of each message, and below them how
much changes in the rest.

    body: -2 +3 lines
    blank lines at the end: 0 before, 1 now

In December 2026 a whole series gained a blank line at the end of each message, and a plan that
somebody read said nothing of it, per `design@history@reword-takes-a-file-a-filter-or-a-replacement`. The counts
show that, or a paragraph that got lost. They cannot show a word missing from a line you
wrote anyway, which is what backticks leave when the shell runs them. Read the file for that.

The counts help only someone who reads them. Two messages damaged by backticks that month, per
`design@history@old-head-kept`, were applied at once, and only the last lines of the output were
printed. See `issue@history@a-reword-applied-at-once-has-its-plan-unread`.

We print no diff of the messages. People read a long plan less carefully, and the
owner asked for short output. If damaged messages still get through, find out first whether
the plan was read. A diff would be missed in the same way.

- `relies-on` `design@cli@exit-code-ladder`

## What still quotes a subject that a rewrite replaces? `subject:old-subjects-still-quoted`

A commit of a branch is cited by its subject, since a rebase gives it a new SHA, per
`design@check@branch-shas-are-refused`. A rewrite that changes the subject leaves such
citations behind, and no check reads them. In December 2026 sessions and reviewers found them
by searching the log and the files by hand, after rewordings and after folds.

### The plan names the places, and never refuses

`reword`, `squash-scattered` and `prune-dead-paths` print them with the plan.

    old subject still quoted: Add the date parser
        commit 5f0c2d1e9b7a4c3f8e6d5b4a39281706f5e4d3c2 Print dates
        docs/notes.md

It names the messages that will remain in the range, as they will read, and the files committed
at HEAD. So a message repaired by the same command is not listed. Someone still has to judge each
place. Another commit can have had the same subject, and a sentence can use the same words.

A check in `commits` would have to read the history on every run, and could only guess which quotation
was meant as a subject. The rewrite knows both subjects at the moment the citation breaks.

### A quotation is wrapped, and often shortened

On 25 December 2026 we looked in this repository for the subject of each of its commits. In
messages, nearly four quotations of five ran over a line break. In files it was three
of ten, and a third left out the `[component]` in front. So any run of spaces and line
breaks counts as one space, and the part in brackets is left out unless nothing else
changed.

### When it says nothing

- The new message still contains the old subject, as after a gather that joins its messages.
  Searching the log for the quotation then finds the right commit.
- The subject has one or two words. `Fix typos` would be found everywhere.
- The quotation is wrapped where each line begins with `//` or `>`, is shortened in another
  way, or stands in an edit that is not committed.

## Which commits does a command work on? `subject:range-and-base`

It works on the commits of the branch that the base does not have,
`merge-base(<base>, HEAD)..HEAD`.

### The base comes from the project

The owner wanted it declared once in the manifest, as `[project] base`, and
`--base` replaces it for one run. We do not guess from `origin/HEAD`. A clone may not have one,
or it may name another branch than the one the project merges into.

### An old base shows in the plan

If nobody has fetched for a while, `origin/main` is behind and the range holds commits that have
landed since. The plan says when the ref last moved. A fresh clone cannot
tell, per `grounding@version-control@shallow-clones`.

### No common commit is a refusal

A shallow clone may not reach far enough back, or the two histories may be unrelated. The command names both causes,
and gives `git fetch --unshallow` in a shallow clone. Where a merge base exists, a linear
range is complete, so a shallow clone is no reason to refuse by itself.

### The history commands work on branches without merges `assumption:linear-branches-to-rewrite`

The history commands are intended for projects that keep a linear history and rebase in place of merging, in and outside
projects that use our workflow. The owner plans to use them there, and called any further support of merges "a bonus". So a design need not support one.

A range that holds a merge can still turn up, and a rewrite would silently drop one side of it. So every rewrite has to look at the
stored parents and refuse. `list-large-paths` only reads, and misses a file that a merged branch added and deleted again. If merges become a use that we support, look again at both.

`assumption@linear-development-history` is about how changes reach the main branch. A branch can hold a merge even where that is linear, for example when someone
merged main into it, so that condition is not enough here.

### Another branch or tag in the range does not stop it

It keeps the old commits. If a branch was started from one of them, move it with
`move-commits --onto <new branch> --base <old commit>`, or the old commits
come back with it. The tool these commands were ported from refused here. The owner ruled that out, since
slots of the pool usually sit on commits of the branch. The plan does not mention
such a ref, per `issue@history@the-plan-names-no-other-ref-in-the-range`.

- `relies-on` `design@knowledge-architect@the-branch-base-is-one-project-key`
- `relies-on` `grounding@version-control@shallow-clones`

## What stops a rewrite, and what then? `subject:when-a-rewrite-stops`

`move-commits` and `squash-scattered` apply each commit's change to another
parent. That can fail, or succeed with a result nobody wanted. In each case
below the command exits 1 and moves nothing. The other rewrites merge nothing, per `design@history@a-rewrite-that-keeps-head-s-files-needs-no-clean-tree`. Of this table, only the row on a
merge in the range holds for them too.

| It stops when | What to do |
| --- | --- |
| Two changes touch the same lines | Rebase by hand and resolve it, or choose another order |
| Main has split a directory to which a commit adds a file | Rebase by hand and put the file where it belongs. Git names no conflicting file for this, per `grounding@version-control@merge-tree`, and until December 2026 we took it for a clean merge. |
| A commit would end up changing nothing | Its change is already there, or was undone. Fold it into another, or leave it out by hand. GitHub's rebase merge would drop it, and its message with it. A commit that was empty from the start is kept. |
| The generator cannot read the files of a commit | Fold the repair into that commit with `--fixups` first. With `--onto`, a repair in a later commit comes too late. |
| The files at HEAD would differ afterwards | The message names them. Reordering and folding must not change the result. If they are generated files, the ones at HEAD were stale. Commit them first. |
| The range holds a merge | Give `--base` a commit above the merge, or rebase by hand |
| Files are not committed | Commit or move them, per `design@history@a-tree-changing-rewrite-needs-a-clean-tree-and-brings-it-to-the-new-tip` |

### After a rebase by hand

Git can merge a generated file without a conflict and leave it wrong. After one hand rebase in December 2026,
it was wrong in all 41 commits. Run `check` at the end, which shows it for the newest files, and write them again there.
Nothing reports it in the commits before, `design@check@only-the-newest-files-are-judged`. If those have to be right, run
`git rebase -x 'klarch check' <base>`, which stops at each commit to repair.

### A merge without conflict can still go wrong

Gathering commits can carry a change across another one that touched the same
place. Git may merge each step cleanly and end with other files. So the last
tree is compared, for every command but a move onto a new base.

### We do not check that each commit still makes the same change

We did, by comparing patch ids. It refused correct results. Rebasing over a
renamed file changes the path in the patch, and a change that is partly there already
becomes smaller. In December 2026 the check would have stopped work that `git
rebase` did in a third of a second, with a message that named no file.

It caught one thing we know of. A merge driver configured to keep our side drops the
other change without a word, per `grounding@version-control@merge-tree`.
Git does the same in a rebase, and the project asked for it.

- `relies-on` `design@git@replay-and-fold-answer-one-commit-at-a-time`

## What happens to generated files during a rewrite? `subject:moving-or-folding-commits-writes-generated-files-again`

Two commits that each add an entry to a different changelog both change the assembled
one. Swapping them is a conflict there, although nobody wrote that file. The owner
expected most conflicts here to come from generated files, and asked that they always be written again.
Otherwise the new commits would not pass the project's own checks.

### Write them again for each new commit

After each merge the generated files are computed from the rest of that commit's files. A
conflict that touches nothing else is settled. It has worked in at least three real rewrites.
It prints nothing until the end.

A file counts as generated only if this commit's own configuration generates
it. Another commit's list could cover a file that is written by hand here.

### Inside a fold, only the result counts

A fixup can repair the very mistake that keeps the generator from reading the
files, such as a malformed changelog line. We used to generate after every step, and refused
such a fold at its first one. That stopped real work twice on 18 December 2026 and once
in another project. Now only the last step is generated, or one that has a conflict
to settle.

### A conflict in the handbook still needs someone

AGENTS.md is generated, but from the version of our tool as well. Writing it again in an old
commit could teach a method its author never had. See
`design@check@history-gets-generated-files-from-the-checker`.

### The commands do not know the checker

`cli` passes in the function that generates, `TreeFixer`. In a repository without our
manifest there is none, and any conflict stops the rewrite.

- `relies-on` `design@check@generated-files-are-pure`
- `relies-on` `design@check@history-gets-generated-files-from-the-checker`

## Why does a rewrite that changes files need a clean tree? `subject:a-tree-changing-rewrite-needs-a-clean-tree-and-brings-it-to-the-new-tip`

`move-commits` and `squash-scattered` move the branch, then bring the index
and the files to the new tip. They refuse to start while anything is
uncommitted, untracked files included, and name each path.

### Refuse before the branch moves

Git would not overwrite an edited tracked file. It would refuse, but only
after the branch had moved, and leave the person with a branch at one commit
and files at another. Refusing at the start avoids that. It also lets them
compare the result with what they had, without their own edits mixed in.

The files are updated as `design@git@worktree-brought-to-the-new-tip-after-the-branch-moves`
explains. If that fails all the same, the run exits 1 and prints the backup and
the way back, per `design@history@old-head-kept`.

### An ignored file is the case Git would overwrite

`git status` does not show an ignored file, and Git replaces it without a word
where the new tip tracks the same path, per
`grounding@version-control@what-git-overwrites-silently`. `git rebase` does the same.
It also deletes a directory of ignored files where the new tip has a file.
We refuse, because the check is cheap and such a file, for example local
settings, can have no other copy. Nobody is known to have lost one.

### The other rewrites need no clean tree

`reword`, `split-by-path` and `prune-dead-paths` change no file, so uncommitted work stays valid and is left alone. For the
same reason the way back they print moves only the branch.

### A file marked `assume-unchanged` or `skip-worktree`

`git status` does not show an edit to it, and Git refuses to replace an edited one, which would again come after
the move. So we refuse where the new tip changes such a file and it exists on disk. A
marked file that stays the same is no obstacle. Nor is one that a sparse checkout leaves out, which is
marked too, and refusing every mark would shut out each such checkout.

We do not look whether the file was really edited, so we also refuse for one that Git would usually have
updated. Clearing the mark is enough then. Nobody is known to have met this. If someone does,
`git read-tree -n -u -m <old> <new>` reports an edited marked file without changing anything, and could
replace our own check.

- `relies-on` `grounding@version-control@what-git-overwrites-silently`

## How does someone get back to the branch they had? `subject:old-head-kept`

A rewrite replaces commits, and the result can be wrong in ways no check
sees. In December 2026 sessions undid a rewrite at least three times. One had
reworded the wrong commit. In the other two the shell had expanded backticks
inside the new message. Each noticed within a minute or so and ran the command
the rewrite had printed.

### A backup, and one command to return

Before it moves the branch, a rewrite creates a ref at the old head,
`refs/klarch-history/<command>/<branch>/<UTC time>`. It then prints the name of that
ref, the command that goes back and the command that drops the backup. Both are plain
Git. A project can give our tool another name, and an older `klarch` may be the one
installed.

The remote is no substitute, since the branch may never have been pushed. The
reflog keeps the old head too, but the owner reported that recovering from it was
painful. Its entries for a rewrite carry no message to recognise them by, per
`grounding@version-control@when-an-unreferenced-commit-goes`.

### The way back must not destroy newer work

- It moves the branch only if the branch is still where the rewrite left it.
  Someone who has committed since gets a refusal.
- After a rewrite that changed files, it brings them back with `git read-tree`.
  Git refuses to write over a file edited since. `git reset --hard` would
  replace it, and is how agents have lost edits.
- It is a single command line. When it was two, the second half still ran
  after the first had refused, and staged a reversal of the newer commits.

If the files could not be updated after the rewrite, the printed command moves
only the branch, since the files never changed. The way back can still
overwrite an ignored file, per
`issue@history@the-printed-undo-overwrites-an-ignored-file`.

### A backup is meant to be short-lived

Whoever made the rewrite drops the backup once they have looked at the
result. `backups` lists those that were forgotten and drops them by age or
by name. It does not ask whether anything else holds the old commits. After that,
Git's collection may delete them, and it can be the next `git gc`. In a trial
one removed commits over two weeks old as soon as their backup was gone. The listing prints the
commit of each backup, so a mistake noticed in time can be repaired.

It used to refuse to drop a backup unless some other ref held its commits. A
rebase merge gives every commit a new identity, so nothing ever did. On 23
December 2026 this clone held 156 backups of 43 branches, and 42 of the branches
were gone. The owner had said on 18 December that backups "are not worth
preserving on time scales where such a thing truly matters". The question then was
about a backup that only a slot held.

No rewrite deletes an older backup by itself. If they pile up again, consider
whether a rewrite should drop those past a certain age.
