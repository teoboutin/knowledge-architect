# Choosing files in past commits

`split-by-path` and `prune-dead-paths` change which commit holds which file. Neither changes the files at HEAD. A fold with
`squash-scattered` can take a file out of the history as well, and is treated here for that reason. The first two
come from `tcfd history`, a tool of the owner, and depart from it where these subjects say so. It is in the triocfd repository, in
tools/triocfd-cli. We compared with revision 40a08434ea9a5ebc1af93627f734e6ff3dce1d34, whose docs/design/history.md has its reasons.

## What does a rewrite need that never changes the files at HEAD? `subject:a-rewrite-that-keeps-head-s-files-needs-no-clean-tree`

Someone may want to split a commit in the middle of other work. `move-commits` would refuse, since it brings the files
to the new branch and needs a clean tree for that.

### No clean tree, and nothing to bring along

The new branch ends with the files it had. So these two commands move the branch and touch neither the index nor a file, as `reword`
does, and uncommitted work stays valid. The way back they print moves only the branch.

### Nothing is merged, so nothing can conflict

Every file that they write into a commit comes from a commit of the branch, with the same content. Git's merge is not involved, and no
conflict can stop them halfway.

### Generated files are left as they are

`move-commits` writes them again, mostly to settle conflicts, per `design@history@moving-or-folding-commits-writes-generated-files-again`. Here
there are none. A generated file can then disagree with its sources in the middle of a branch, for example when a split puts the
sources into the later commit. `commits` judges the files of the newest commit alone,
per `design@check@only-the-newest-files-are-judged`, and those do not change.

Writing them again would also get in the way of a split. The commit with the sources would already receive the generated file, and
the one meant for that file could be left with nothing.

### What is checked before the branch moves

Git compares each new commit with the one before it, and the files that differ have to be exactly those the plan gave it. A commit that the plan does
not mention has to make the change it made before, and the files at HEAD have to be the same. The plan
writes the commits too, so it makes these checks and names their real ids. `git show` can open them before `--apply`.

- `relies-on` `design@check@only-the-newest-files-are-judged`

## How does one say which files of a commit go together? `subject:splitting-by-path`

A branch reads well with its code in focused commits and its records in one at the end, per
`design@methodology@one-commit-for-the-records`. Agents commit both together. On 30 December 2026 we looked at the branches and backups
in two clones, this repository and a project that uses our tools. 225 of 540 commits here and 77 of 143 there changed both documentation, that is Markdown or the
handbook, and something else.

### A group is a name and a pattern

    klarch history split-by-path --group 'records=*.md'

    before   A (code, docs)     B (code, docs)
    after    A   A (records)    B   B (records)

`tcfd` took directories, because it could not tell whether two patterns overlap. We ask that question of the files that a commit
really changes, and refuse one that two groups match. Directories alone could not say "all Markdown", which is spread over every
component.

The patterns are Git's own pathspecs, so `*.md` matches at any depth. `:(exclude)` takes files out again. A project whose product
contains Markdown needs that, as this repository does for the handbook sources.

### What no group matches comes first

So the records follow their code. The first commit keeps its message, and each other one gets the name of its group at the end of the subject. A
quotation of the old subject still leads to the code.
The message of the records then also describes the code, until someone gathers or rewords them.

`tcfd` wrote a file with every new message, to be edited before the split. `reword --message-for` does that afterwards, and a file format of
our own would need a reader, a writer and refusals for each way to edit it wrongly.

### Gathering is left to `squash-scattered`

The plan ends with the ids of all commits that hold one group alone, ready to be passed on. On 68 branches of the two clones we split all
commits into Markdown and the rest and moved the Markdown to the end. No branch had a conflict, and each ended with the same files. Those ids can
include the commits of an archive or a retired plan, which `design@history@folding-away-a-file` is about.

### A move between two groups is cut

Git finds a moved file by comparing the files of one commit. If a split puts the old name and the new one into two commits,
`git log --follow` stops there. The plan names each such file, and the commit can be left whole by naming only the others. Read those lines above all when you split by
component.

`tcfd` makes a commit of its own for the moves. That takes rules for where this commit goes, what happens to a file that was moved and edited, and a refusal where
none fits. Nobody has compared the two ways further. If people often have to leave a commit whole that they wanted to split, look at it again.

How often it happens depends on the groups. In the last 1,500 commits of this repository on 31 December 2026, 1 of 2,042 moves went between Markdown and
the rest, with a tenth of the content the same. Between components it was 1,284 of 1,971, with half of it the same. Eight commits held most of
these moves, so expect other numbers elsewhere.

### What it refuses

- A file that two groups match.
- A name that is a file before the commit and a directory after it, or the other way around, with its files in two groups.
  No commit in between could hold half of that. None of the 68 branches had one.

## When does a fold take a file out of the history? `subject:folding-away-a-file`

One commit adds a file and a later one deletes it. Fold both into one commit, and no commit of the branch holds the file any more. If they did nothing
else, the fold is refused, since nothing would be left. Usually other changes are folded with them, and then it goes through. For a sample
committed by mistake that is welcome. Our methods, however, retire a plan and archive a discussion this way on purpose, and
people look for them in the history later.

### Nothing else shows it

The files at HEAD are the same before and after, so the check that protects every other fold passes. The usual work leads straight to it. `split-by-path`
prints the ids of all commits with records, the archive among them, and `squash-scattered` takes these ids. In December 2026 two reviewers followed these steps in a trial, before the plan said anything about it, and lost a retired
document with exit 0 and no sign.

### The plan names each such file

    in no commit afterwards: docs/work/import/README.md, as 5f0c2d1e9b7a4c3f8e6d5b4a39281706f5e4d3c2 has it

`squash-scattered` prints this for each file that a commit of the branch deletes, if its text at that point is in no new commit and not in the base, under any name. That a
later file has the same path makes no difference. The commit is the one to leave out, or to
open once the fold is done, while the backup still holds it. An earlier version that a later one replaced is not named, since folding a series of edits is what the
command is for.

It does not refuse. It cannot know whether the text matters, and a refusal would stop everyone who folds away a file on purpose. A list of kept files, as
the prune has, would let the loss pass unseen in a project without our manifest.

### Give such files a group of their own

Leaving out the commit that deletes a plan is not always enough. After a split, its last text can share a commit with a design. Leaving that one out made the
gathering conflict in a trial. A group of their own for plans and archives avoids it, since the ids of each group are printed apart. The README
of the command line has the arguments.

## Which files does a prune remove from the past? `subject:what-a-prune-removes`

Someone commits a large file by mistake and deletes it a day later. Every clone will download it for good. A **dead path** is one that the
branch added and deleted again, so neither its base nor HEAD has it.

The owner keeps it working without our manifest for projects that do not use our workflow and have no such tool of their own. triocfd has one, and is no user of this. They also expect
to use the command after `list-large-paths`, in projects that commit larger files on purpose. Their "exact needs are not yet fully determined", so expect this
design to change with use.

### Every dead path, unless something speaks for it

Naming each file would miss those that nobody noticed. `tcfd` asked for directories to look in. Here they are optional.

So it also takes a source file that someone wrote and later replaced. The commit that used it may then not build, and a colleague's work is gone from the commit whose message
describes it. In a trial on 31 December 2026, two of the eight branches with dead paths in another project had nothing but such files. A tool cannot tell such a file from an abandoned one. So the
plan gives the size of each file and the commit that added it, and `:(exclude)` spares files. Whoever reads the plan decides.

| Kept | Why |
| --- | --- |
| What `[history] keep` declares in the manifest | A project can keep files in its history on purpose. |
| Working documents, archived discussions and issues, in a project with a manifest | Our methods put them there. An archive is added and removed on the same branch, and messages cite the issues they close. |
| A file that was moved or copied, once or more, and is still at HEAD under its last name | `git log --follow` would stop at the move, and its earlier commits would be gone. |

The second row is built in, because every project of ours has it and would learn of the key only after a loss. On 31 December 2026, 27 of 81 branches in two
clones had dead paths. Every one was a working document or an issue.

The plan lists what it keeps, and why. The exact path of a file removes it all the same, for a large file that landed in
docs/work by mistake. A directory or a pattern does not, since it says nothing about that one file.

### A commit that did nothing else is dropped

"Add the file" and "Remove the file" are the usual case. The other rewrites refuse to empty a commit, per `design@history@when-a-rewrite-stops`,
because there it comes as a surprise and takes a message with it. Here it is the purpose. The plan names each one, and what still quotes its
subject. A commit that was empty from the start stays.

### What it cannot do

- **Remove a file that is still at HEAD.** Delete it and commit that first. It refuses the exact path of one, and also that of a file from before the
  branch, which would come back.
- **Remove an older, larger version of a file that is still there.** `list-large-paths` calls such a path `alive`. It calls a file `dead` too if it was there
  before the branch, which made it larger and then deleted it. The prune leaves that one.
- **Work on a branch that contains a merge.** It refuses, per `assumption@linear-branches-to-rewrite`. Someone who cleans up the branch of a contributor who merged main into it
  has to rebase it first.
- **See every copy.** Git looks for the source of a new file only among the files that the same commit changed. If the original was left alone there and deleted
  later, its past goes, although `git log --follow` reaches it. `--find-copies-harder` looks at all files. Over 400 commits of this repository it took 5.2 s in place of 0.7 s and
found nothing more. We did not try it on a large repository. If someone loses a past this way, consider it for the prune.
- **Take the content out of reach at once.** The backup holds it until it is dropped, and so does any other branch or tag on the old commits, here or on a remote.

### Git's limit on moves has to be off

If a large commit moves files, edits them and gives them new names, Git stops looking for moves above a limit and still exits 0, per
`grounding@version-control@renames-above-the-limit`. The past of all these files would be pruned. So we ask with `-l0`. We ask for half of the content to be the same, as
`git log --follow` does. `tcfd` asked for a tenth.

### Why not `git filter-repo`

It is the best known tool for this, and it is made to rewrite a whole fresh clone. The notes of `tcfd` report what happened in a clone in use. A run repacked the
repository, moved the backup ref to the damaged branch, deleted the old commits and removed `origin` with its branches from the configuration. It also dropped the encoding that a
commit declares, and each of its ways to name paths deleted files that were still at HEAD. We did not try this again. We write commits and move one branch, and need no other program.

- `relies-on` `grounding@version-control@renames-above-the-limit`
