# Check design: Changelogs

A changelog can be well formed and still mislead. These checks deal with the
mistakes a tool can recognise from the files of the project. A version that does
not match the changes it announces is one. A changelog left out of the published
package is another. Whether an entry is true, or missing, remains for a reviewer.

How the files are read and combined is explained in
`design-area@model@changelogs`.

## Why does a project have to ask for these checks? `subject:changelog-opt-in`

Many projects already keep a changelog in their own style. If publishing a crate
were enough to turn these checks on, upgrading the checker would make them
rewrite years of release notes to get a passing run. That would work against
`goal@accessible-adoption` for a benefit they did not request.

A project asks for the checks by adding a `[changelog]` table to its manifest.
Without one, no file is assembled and the report does not mention changelogs at
all, so nobody can mistake the silence for a verdict. Reading the changelogs of
dependencies with `klarch changelog` needs no such table.

### What the project accepts by asking

Every changelog crate needs a CHANGELOG.md, and its files are held to the rules in
this area. The project must name its categories, since we have no sensible default
for what its users look for. Its other documents are checked exactly as before.

Problems in the files are reported in the last phase of a run, together with the
other checks on content. One misspelt category therefore does not hide what the
checker has to say about the rest of the project. A mistake in the table itself is
reported earlier, like any other in the manifest.

### What a passing check leaves to a reviewer

| The checker can tell | Someone has to judge |
| --- | --- |
| The entry has a known category and class | The change deserves that category and class |
| The crate may use this category | People affected by the change will read this crate's changelog |
| The version follows from the recorded classes | A change that mattered was recorded at all |
| The released sections are well formed | A released section still says what it said when published |

The last row could be checked against the tag of the release. We decided against
looking that far back in `design@knowledge-architect@no-history-beyond-the-branch`.
This project reviews its entries before publishing, as described in
`design@knowledge-architect@changelog-entries`.

## Does a version match the changes it announces? `subject:changelog-bump-check`

A release contains one breaking change among thirty fixes, and someone numbers it
as a patch. Users who accept patches automatically receive the break. The person
choosing the number had to find the largest change in a long list, and no test
fails when they miss it. Since each entry records its own class, the comparison
can be made mechanically.

### What each class allows

The checker takes the highest class among the entries of a version and compares
that version with the one below it.

| From | Patch | Minor | Major |
| --- | --- | --- | --- |
| 1.2.3 | 1.2.4 | 1.3.0 | 2.0.0 |
| 0.2.3 | 0.2.4 | 0.3.0 | 0.3.0 or 1.0.0 |
| 0.0.3 | 0.0.4 | 0.0.4 | 0.0.4, 0.1.0 or 1.0.0 |

A step that raises only the third number may also raise it further, as from 1.2.3 to 1.2.5. The reason is under
“A release without any entry”.

These steps follow the way Cargo decides which updates are compatible. Below
1.0.0 it treats a change in the first number that is not zero as incompatible.
Leaving 0.x is accepted for a major release and never asked for.

One cell is our own choice. For a minor change from 0.2.3, the Cargo book would
also accept 0.2.4. We require 0.3.0, which keeps minor changes away from users who
asked for any 0.2 version. This is how this repository numbers its releases, under
`design@knowledge-architect@versioning-policy`, and the check
applies it to every project that turns it on. A project following the other custom
will get a finding for each minor release. The owner kept the present choice and
asked for a discussion, which
`issue@knowledge-architect@a-minor-change-under-zero-x-may-take-the-patch-number`
prepares.

### Which files are compared together?

If every changelog crate takes its version from the workspace, one release covers
them all. The highest class can come from any of them, so their entries are judged
together. A breaking change in one crate then justifies the new version of a crate
that only received a fix. Otherwise each crate is judged by its own file.

The oldest version has nothing below it. Versions whose entries have no classes
offer nothing to compare. Both are left alone.

### What the check does not see

Only the headings and entries of the changelogs are compared. In a trial the
packages were at 0.2.2 while the newest heading was 0.2.0, and the checker found
nothing to report. Nor does it look at entries waiting under “Next release”, since
they have no version yet. During development it can therefore confirm the releases
already recorded. The comparison for a new release happens once its entries are
moved under its version. The release process has to make sure that this heading,
the packages and the tag agree.

### A release without any entry

It has no heading, so the next one appears to skip a number, per `design@model@absent-version-section`. Calling that next one wrong would tell a project to
renumber a version it has already published. We take a release that announces nothing for a patch, as
`design@knowledge-architect@changelog-entries` does here. So where the third number was due to rise, any higher one is accepted. A patch number
skipped by mistake then passes, which the owner preferred. The next patch is still reported after a minor release
without an entry. That happens to a crate that shares its version with some of the changelog crates but not all, since each is then judged alone. Listing that patch under `[changelog] unclassed` silences it.

- `relies-on` `grounding@check@version-compatibility`
- `relies-on` `design@knowledge-architect@no-history-beyond-the-branch`

## Will the changelog reach people who install the crate? `subject:changelog-include-check`

A changelog can be complete in the repository and absent from the package. Cargo
lets a crate restrict what it packages, and a list of patterns written before the
changelog existed will leave it out without complaint. Someone reading the sources
Cargo downloaded then finds nothing, and `klarch changelog` cannot show what
changed. Once a version is published its contents cannot be replaced, so the
mistake lasts until the next release.

### Follow Cargo's selection

The checker works out whether Cargo would package the file. It reports a crate
whose `include` or `exclude` patterns leave it out. A crate with neither is left
alone, because Cargo packages its files by default.

Searching the patterns for the filename would give wrong answers in both
directions. A directory pattern can exclude the file without naming it. Cargo
always packages the file named as the readme or the licence, whatever the patterns
say. It ignores `exclude` when `include` has any pattern. A pattern Cargo cannot
parse prevents packaging altogether, so that is reported too. The reading is shared
with other tools through
`design@knowledge-architect@tools-read-cargo-through-the-crate`.

Asking Cargo to list the package would remove the risk of reading its rules
differently. The checker also judges staged files and earlier commits, which are
not laid out on disk for Cargo to examine. If Cargo's rules change, compare our
reading with `cargo package --list` again.

- `relies-on` `grounding@cargo-reader@file-patterns`

## Can someone read a crate's changelog without its project? `subject:category-order-in-preamble`

Someone finds the changelog of one crate among the sources Cargo downloaded. The
file is short and mentions nothing about the rest of the project. They could take
it for the whole story and miss a required change recorded in another crate. A
tool reading the same file does not know the order of its categories either. The
publisher's manifest explains all of this, and no package contains it.

### Let the file introduce itself

Every crate's changelog begins with a short opening, or **preamble**. It names the
crate and says that only its entries are included. If there is an assembled
changelog, it says where to find it in the repository. It then lists the categories
in order, and any versions whose entries have no category.

```markdown
# Changelog of knowledge-architect-gates

This file holds the entries of this crate only. The changelog of the
whole project is CHANGELOG.md in its repository.

Categories, in order: Migration, New features, Workflow.
```

The sentences are fixed because `klarch changelog` reads them back. See
`design@query@changelog-places-each-crate-by-its-own-preamble`.

### Compare it and leave the edit to the author

The opening is determined by the manifest, so the checker can compare it and show
the expected text. `check --fix` does not write it. The rest of the file is written
by people, and an unexpected line in the opening may be an entry stranded there by
a misspelt heading. Replacing the opening could delete it. See
`design@check@safe-fix-definition`.

As a result, adding a category means editing every crate's changelog by hand. The
finding contains the text to copy. If projects change these settings often, a
command that updates the opening and preserves unknown lines could be worth
designing.

### Link only to an address the project supplies

A link to the assembled changelog would help readers on the web. We could build one
from the repository address in Cargo.toml, as an early proposal did. That requires
guessing how the hosting service arranges its pages, and it would have made a
repository address compulsory. The project can set `assembled-url` instead.
Otherwise the opening names the file in words.

Nobody follows the address to see whether it works. If readers report a dead link
after the repository or its main branch moves, look at this setting first. Versions
already published keep the old address.

- `relies-on` `design@check@safe-fix-definition`

## What if a generated changelog is no longer generated? `subject:generated-header-at-an-unassembled-path`

A project with two published crates drops one of them. The assembled changelog is
no longer produced, as `design@model@assembled-changelog-from-two-crates` explains,
but the last one is still in the repository. It keeps its header saying that it is
generated and should not be edited. A reader would take it for current, and a
contributor would wait for a command that never updates it.

### Recognise a retired output before asking for deletion

The checker reports a file with that header at the configured path and asks for its
deletion. The header is what tells our leftover from a file the project wrote. A
file without it is treated like any other document.

The assembly originally copied each entry from a crate’s own changelog. Entries of
the crate that was dropped may now exist only in Git history and in the packages
already published. Before deleting the file, consider whether readers still need
them somewhere.

Only the configured path is examined. If the project changes `assembled` at the
same time, the old file is not recognised.

- `relies-on` `design@model@assembled-changelog-from-two-crates`
