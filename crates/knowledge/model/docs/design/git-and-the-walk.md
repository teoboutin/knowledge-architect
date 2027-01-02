# What a run reads

Every answer the tools give is an answer about some set of files. This area
explains how that set is chosen and what a project can do to change it.

Two sets matter. The **listing** is every path Git reports for the tree, and it
settles whether a cited file exists. The **walk** is the smaller set whose text
is read for definitions and citations. A file can be in the listing and outside
the walk. A link to it is then checked, and nothing it says is.

## Which files does a run read? `subject:git-supplies-the-walk`

Someone adds a line to `.gitignore` to hide a build output. The pattern happens
to match the name of a design document too. If the checker followed ignore rules
for every file, that document would leave the check along with any broken
citation in it, and the next run would pass. An earlier version did exactly
that. It matched ignore patterns itself, and one line in the root file was
enough to make a dangling citation disappear.

### A tracked file cannot be ignored out of the check

Git already distinguishes a file the project tracks from a file it has never
seen. Ignore rules apply only to the second kind. We ask Git for both lists,
starting from the directory that holds the manifest. A tracked file is
included whatever the patterns say. An untracked file is included unless they
cover it, so a new document is checked before anyone stages it.

A tracked file that is missing from the working tree stays in the set and is
reported. Its deletion may be intended, but until it is staged nothing
distinguishes that from an accident. The finding asks for one or the other.

### Why ask Git rather than match the patterns ourselves?

Our own matcher needed neither Git nor a child process. It read only the root
ignore file and supported a subset of the syntax chosen for one project. A
nested ignore file had no effect. A negation or a `**` had to be refused, since
skipping an unsupported pattern would change the walk without telling anyone.
Each gap could be filled, and the result would still be a second reading of
rules whose meaning Git defines.

Git costs a dependency in return. A project outside a repository cannot be
checked, and a failed call stops the run under
`design@git@failed-git-is-an-error`. See `assumption@git-development` for the
wider premise.

### What is left out on purpose

The remaining exclusions say something about the file that an ignore pattern
could not.

| Left out | Why |
| --- | --- |
| Paths under a `[walk]` row of the manifest | The project says so, in a file that reviewers read. |
| Generated files | Their text is judged where it was written. See `design@model@every-declared-path-is-checkable`. |
| Plan material, material at any depth in subject registers and archived excerpts | They preserve what someone observed, mistakes included. See `design@model@material-is-not-checked-and-defines-nothing`. |
| Files other than `.md`, `.rs`, `.toml`, `.yml` and `.yaml` | The tool has no grammar for them. See `design@model@comments-of-configuration-files`. |
| Names the tool refuses | They are reported instead. See `design@model@unportable-names-refused`. |

The suffixes are compiled in. A project that could declare its own list
could also declare an empty one and pass every check. The match is exact, so a
file named `NOTES.MD` or `notes.markdown` is not read and nothing says so.

A `[walk]` row can also name a file the project depends on, such as the
manifest or a component's README. Some of these cases are reported and others
pass. See `issue@model@the-walk-may-exclude-a-file-the-model-requires`.

### The same selection over other trees

`check --staged` and `commits` apply these exclusions to a tree held in Git's
objects. See `design@check@staged-tree-source` and
`design@check@a-commit-message-is-a-document`.

### Two clean runs can disagree about what they read `tag:warning`

Each clone has a private exclude file, `.git/info/exclude`. Git applies it and
offers no option to turn it off. A line there can hide a new document on one
machine while another machine reads it, and both runs can pass. A rule in another
letter case does the same on a disk that ignores case, per `design@git@ignore-rules-by-exact-case`. A
different version of Git could conceivably list files differently too.

Compare the file counts described in
`design@check@summary-prints-the-walked-file-count`. If they differ for one
commit, compare the two lists, then the exclude files and the Git versions.
The per-user ignore file is not a suspect, since
`design@git@per-user-ignore-file-left-out` disables it. Reporting the hidden files
directly is proposed in
`issue@model@the-walk-does-not-report-what-the-per-clone-exclude-file-removes`.

- `relies-on` `assumption@git-development`

## Why must a path in the manifest name something that exists? `subject:every-declared-path-is-checkable`

A manifest excludes a directory of imported notes. Months later someone deletes
the directory and leaves the row. It does no harm until another contributor
creates a directory with the same name for new documents. They are now excluded
by a decision nobody made about them.

### Report a row as soon as it names nothing

Every path the manifest declares is looked up in the listing, and one that is
missing is a finding. The project then removes the row while someone still
remembers what it was for. Citation-free globs are held to the same test, per
`design@model@citation-free-globs`.

### A generated path cannot be held to that test

A fresh clone has no build output. A row naming one would fail there and
pass on the machine that built it, so the test would have to be dropped and the
stale row would go unnoticed again. Generated paths therefore stay out of the
manifest's exclusions and leave the walk by other means.

Build directories are untracked and covered by the ignore rules. The checker
relies on the same rules when a citation points into one, per
`design@model@ignored-targets-are-not-asserted`. Files that the tool or an
extension writes are known to the writer, which supplies their paths. The
listings that registers used to keep are recognised in the same way, per
`design@model@file-registers-keep-no-committed-list`.

Reading any of these as authored text would also be wrong. A listing repeats
the identifiers its sources define, so each would appear to be defined twice.

### The assembled changelog is declared all the same

A project has to say where it wants its assembled changelog, so the manifest
holds that generated path under
`design@model@assembled-changelog-location`. No gap opens, because another check
covers it. The file must match what the generator produces, and an absent one is
reported too.

With a single changelog crate there is nothing to assemble, per
`design@model@assembled-changelog-from-two-crates`. The key then has no effect
on the walk and a file at that path is read as any other. One that still
carries the generated header is reported under
`design@check@a-leftover-assembled-changelog-is-reported`.

- `relies-on` `design@model@git-supplies-the-walk`

## How should a manifest spell a path? `subject:declared-path-spelled-as-git-lists-it`

A row is compared with the paths Git lists. Git writes `imports/raw` and never
`./imports/raw`, `imports//raw` or `/imports/raw`. A row in another spelling could
name a directory that exists and still match nothing.

### Correct what has one meaning and refuse the rest

`./imports//raw` can only mean `imports/raw`. The loader drops the dot and the
empty segment, and two spellings of one directory become one declaration.
Refusing them would make someone retype a path whose meaning was never in doubt.

A leading `/` or a `..` is different. What it names depends on where the project
was cloned or on what lies above it, which no other checkout has to share. Such
a row is reported and has no other effect. Where a row holds a glob, even a dot
or an empty segment is refused, for the reason given in
`design@model@citation-free-globs`.

- `relies-on` `design@model@git-supplies-the-walk`

## How does a project name the files that must stay free of citations? `subject:citation-free-globs`

A workspace with twenty published crates has twenty changelogs that readers
will open away from the repository. Listing them by path would leave out the
twenty-first. The table `[walk.citation-free]` takes globs so that a new crate
is covered when it appears. It holds two lists, `all` and `entries`. What each
forbids and why is explained in `design@check@citation-free-paths`.

### A small dialect of our own

| In a glob | Meaning |
| --- | --- |
| `*` | Any run of characters within one segment of the path |
| `**` as a whole segment | Any number of segments, including none |
| A final `/` | Every file under each matching directory |
| Anything else | Itself, including `?` and `[` |

We could have used a library. Its character classes, alternatives and escapes
would then become part of our manifest format, and a later version would have
to keep accepting them under `design@knowledge-architect@versioning-policy`.
Three rules were enough for the files we needed to name. A project that cannot
express its case with them would be a reason to reconsider.

A dialect of our own means a matcher of our own. A first recursive version took
over a minute on a pattern of ten stars against a path of forty characters.
Any replacement should be tried on such a pattern.

### Refuse a spelling Git would never list

A plain path with a stray dot or empty segment is corrected, as
`design@model@declared-path-spelled-as-git-lists-it` explains. In a glob the
correction could change the meaning. In `a/*//b` we cannot tell whether the
writer forgot a segment that the star was meant to cover. Such a glob is
refused, together with one that holds `.`, `..` or a leading `/`.

The argument covers the empty segment. A dot is unambiguous even in a glob and
is refused only to keep one rule for all of them. That was the implementer's
preference, and accepting a dot would cost little.

### Each glob has to match something its level reads

A glob that matches nothing is reported like any dead row of the manifest.
Generated files do not count as matches, because their findings belong to their
sources.

### One file, one level

A file matched at both levels is reported. The two lists permit different
things, and choosing the stricter one in silence would hide the contradiction
from whoever wrote the manifest. A caller that continues past the finding gets
the level `all`, which admits nothing that `entries` would refuse.

- `relies-on` `design@model@every-declared-path-is-checkable`
- `relies-on` `design@check@citation-free-paths`
- `relies-on` `design@knowledge-architect@versioning-policy`

## Why is a symbolic link or a submodule not read as a document? `subject:symbolic-links-and-submodules-are-not-read`

Suppose `notes.md` is a symbolic link to a file outside the project. Opened
through the filesystem, it yields the text of that file. In a commit, Git stores
only the target's path. On a system without symbolic links, a checkout can hold
that path as the content of an ordinary file. Following the link would let one
commit have three different texts.

### Report the entry before opening it

Git records what kind of entry each path is, in the index and in every commit.
We classify an entry from that record before reading any bytes. In the working
tree we also look at the entry on disk. A new link may not be staged yet, and one
that replaced a tracked file is still an ordinary file in the index. Either way
the link is a finding and no document.

A submodule raises another concern. Git lists one entry for the whole
repository beneath it and never descends. Passing over it in silence would
suggest that its documents had been checked. What a submodule should mean to
the project that holds it is an open question in
`issue@check@what-is-a-submodule-to-its-project`.

### A project can keep one deliberately

An exclusion in the manifest silences the finding. The entry stays unread, and
the manifest shows that somebody chose so.

### The manifest is opened before this rule can apply

We need the manifest to know what to list. In the working tree it is opened
through the filesystem, so a linked manifest is followed there. The readers of
a staged tree or a commit refuse it. The owner is inclined to refuse every
symbolic link with no way to keep one, a change to weigh against projects that
link one instruction file to another. Both points are in
`issue@check@a-linked-manifest-splits-the-readers`.

## Which file names does the checker refuse? `subject:unportable-names-refused`

A contributor on Linux commits a file called `con.md`. Everything passes until
a colleague tries to check out the project on Windows, which reserves that name
for a device. By then the name is in history and other files may cite it.

### Names that another system cannot create

We refuse a path when any part of it could not be created on Windows. That
covers the characters `<>:"|?*\`, control characters, a trailing space or
period, and device names such as `NUL` or `COM1` whatever their case or
extension. The check runs on every system, so the author hears of it while
renaming is still cheap. The need arose while preparing these tools for
publication, when we could no longer assume which systems a project uses.

### Names that break the report itself

A line break is refused for another reason. A finding occupies one line that
starts with a path, and a citation is one span of text. A name that contains a
line break can be written in neither. The finding about such a file escapes the
break, so someone reading the output by line still sees one finding.

### The file is reported and not read

Its existence still counts when a citation points at it. To keep such a file, a
project can exclude it in the manifest, or ignore it if it is untracked. An
excluded name still prevents the checkout described above. Names that differ
only by case also collide on some systems, and this check does not look for them.

## What if a tracked file also matches an ignore rule? `subject:tracked-and-ignored-is-a-finding`

The file is part of every commit, while the ignore rule tells a reader that it
is not part of the project. Git acts on the first statement. Someone who
recreates the file after deleting it will meet the second, when `git add`
declines to include it.

### Ask the project to settle the contradiction

The checker reads the file, since it is tracked, and reports it. The author can
narrow the pattern or stop tracking the file. We cannot tell which was meant.

The report stops at this phase, as explained in
`design@check@phases-gate-the-report`. One of the two statements is wrong, and
later findings could rest on a file that is about to leave the project.

### Commits are not asked

The question concerns the index, so `check` and `check --staged` ask it and
`commits` does not. Both checks use the ignore rules on disk, even
when the staged rules differ. The contradiction therefore has to be found before the
commit or in a checkout of it.

- `relies-on` `design@check@phases-gate-the-report`

## Read the documents on several threads `subject:documents-read-on-several-threads`

Every command reads and parses the whole project before it answers, and `commits` does so again for each commit of a range. In this repository
that was 0.33 of the 0.42 seconds of a commit, most of it in the Rust parser.

### Each document is read by itself

What is found in a document depends on its path and its text alone. So threads can share the documents out, and the results go back in the order
of the walk. No finding or list changes. On 26 December 2026 we compared the output of ten calls before and after, and they were the same.

| On a machine with 32 threads | One thread | Eight |
| --- | --- | --- |
| `check` | 0.46 s | 0.18 s |
| `list` | 0.38 s | 0.10 s |
| `commits` over 20 commits | 9.7 s | 3.6 s |

Two threads gave 6.3 s for the last row and four gave 4.5 s. Sixteen gave 3.2 s for 16% more processor time than eight, so eight is the
most we start. Eight threads use 10 to 20% more processor time than one. Several agents often run these commands at once on one machine. A project of a few documents is read on one thread.

### Keeping what did not change between commits

Two neighbouring commits share nearly every file, so `commits` could keep a parsed document by the id of its content. That would save processor
time, where threads cost some. We took the threads first since they help every command, and with them each further commit costs about 0.17 s here.
Consider it if someone waits for `commits` over a long branch.
