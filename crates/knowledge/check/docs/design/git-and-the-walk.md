# Which tree a check examines

A contributor may have three versions of a file at once. One is on disk, one
is staged and one is in the last commit. A check can pass over one and fail over
another. This area explains which tree each command judges and how its output
says so. Which files of that tree are read is settled in
`design@model@git-supplies-the-walk`.

## How can I check a commit before making it? `subject:staged-tree-source`

A contributor renames a design subject and updates the citations. They stage
the renamed subject and forget one of the files that cite it. The working tree
is consistent, so `check` passes. The commit is broken, and `commits` can only
say so once it exists. The owner also requires that a pre-commit hook can use this
check, since it runs at exactly this moment.

`check --staged` judges the tree that `git commit` would record now. It starts
from HEAD and applies what is staged, reading each file from Git's objects. A
repair left unstaged therefore cannot hide the problem. Plain `check` judges the
files on disk, including untracked ones.

### The same rules as on a fresh checkout

Continuous integration runs `check` on a checkout of the commit. The staged run
applies the same rules, including the comparison of AGENTS.md and
the published handbook with what this version of the tool produces. The
narrower rules of `commits` leave those out, because an old commit cannot be
expected to hold today's text, as
`design@check@an-old-commit-keeps-its-own-handbook` explains. Using them here would pass a commit that the next
check then refuses.

Some answers still come from outside the staged tree.

| Question | Where the answer comes from | What can differ |
| --- | --- | --- |
| May this running tool judge the project at all? | The version pin of the manifest on disk | A staged change of the pin is not compared. |
| Is the missing target of a path citation ignored? | The ignore rules on disk | A staged change to `.gitignore` is not seen. |
| Are private files and the worker directory ignored? | The ignore rules on disk | The same. |
| Does a tracked path also match an ignore rule? | Git compares the index with the ignore rules on disk | An unstaged rule can cause a finding or hide one. |

Someone committing part of a change to the ignore rules or the pin should also
check the commit from a clean checkout.

### How we ask Git what would be committed

Listing the index looks simpler than comparing it with HEAD. It misleads in one
case. A file announced with `git add -N` appears in the index with empty
content, exactly like a staged empty file, and the commit will not contain it.
Git's staged diff leaves it out. We observed this on Git 2.43.0.

The diff has habits of its own. Without `--relative`, a project in a
subdirectory receives changes from its siblings. The raw output shortens object
names unless told otherwise, and a user's configuration can hide a changed
submodule. The call sets each of these explicitly. See `snapshot_entries` in
`path@git@src/snapshot.rs`.

`git write-tree` would give the exact tree. It also writes objects into the
repository, which a check has no business doing.

### When there is no tree to commit

During a conflicted merge the index holds several versions of a file. The run
stops and names the conflicted paths. Choosing one of the versions would judge a
commit that nobody can make.

### Say which tree was judged

The summary of a staged run contains `tree: staged`. If nothing in the project is
staged, it adds that the tree of HEAD was judged. A contributor who forgot to
stage would otherwise take the pass for a verdict on their edits.

- `relies-on` `design@check@handbook-must-match-its-sources-and-the-running-tool`
- `relies-on` `design@model@git-supplies-the-walk`

## Why does the summary count the files it read? `subject:summary-prints-the-walked-file-count`

A finding shows that a file was read. Nothing in a clean report shows that one
was missed. The line `walk: n file(s)` gives someone comparing two runs a sign
that they examined different documents. It is printed whenever a tree was
judged, whether the run passed or stopped at an early phase.

### Compare counts taken over the same tree

A new document in the working tree raises the count, as it should. Compare a
local run with continuous integration on the same commit and with no other
files present. A difference that remains deserves attention even when both
runs pass. `design@model@git-supplies-the-walk` names the places to look.

### What equal counts leave open

Two runs can read the same number of files and not the same ones. A count is
cheap to print and easy to compare by eye, and it catches the common case of
one file too many or too few. A list of names or a digest of them would catch
the rest. Consider one if equal counts ever hide a difference.

- `relies-on` `design@model@git-supplies-the-walk`

## Which command checks one particular commit? `subject:check-judges-no-given-commit`

Run `cargo klarch commits` for HEAD. For another revision use
`cargo klarch commits '<rev>^!'`. Git excludes all parents, including
both sides of a merge. Subtracting just the first parent would also
select commits brought in by the merge.

### The rules come from today's tool

The commit is read as it was, and the checker you run supplies the rules. A
commit that passed when it was made can fail now, and the reverse. To learn what
its author saw, build the checker of that revision in a checkout of it. State
which version supplied the rules whenever you compare two verdicts. See
`design@check@only-the-newest-files-are-judged`.

### Why `check` takes no revision

The range already selects a single commit, so `check` offers no second way to
ask. Nothing technical prevents one. If people keep failing to find this
form, an option on `check` could call the same computation.
