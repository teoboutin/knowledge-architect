# Model design: Changelogs

A project that publishes several crates has two kinds of reader for its
changes. One uses a single crate and wants to know what happened to it.
The other follows the project as a whole, perhaps to decide when to
upgrade. Contributors write one CHANGELOG.md for each crate, which serves
the first reader. The **assembled changelog** is generated from those files
for the second.

This area explains how the model reads and combines them. A **changelog
crate** is a component whose crate keeps such a file. Whether the files
follow the rules is a question for `design-area@check@changelogs`. Which
changes deserve an entry in this repository, and what a release does with
them, is explained in `design@knowledge-architect@changelog-entries` and the
subjects after it.

## Which crates should have a changelog? `subject:changelog-crates-are-listed-or-published`

A team adds a crate and publishes it. If the crates with changelogs are
listed somewhere by hand, nobody may remember to extend the list. The new
crate then ships without a changelog, and the check that should have noticed
trusts the list and stays silent.

### Publication already identifies the readers

Cargo.toml states whether Cargo would publish the package, and people who
depend on a published crate are the people who need its changelog. By
default the changelog crates are therefore the components whose package
Cargo would publish. The model still looks only at components the project
declared, as `design@model@components-carry-the-same-documents` asks. It
does not go looking for packages by filename.

### A project can choose the crates itself

Publication is a good default and an imperfect definition. The owner expected
that a project may want a checked changelog for a crate it does not publish,
and that publishing a crate deliberately without one would be rarer. Listing
components under `[changelog] components` covers both.

The list replaces the default, so it brings back the risk of forgetting a
crate. The owner judged that risk small because components are created rarely
and a review would see the omission. A project that adds crates often, or
generates them, has more reason to stay with the default.

### Follow Cargo where a different reading would lose a crate

Guessing wrongly about publication would either demand a changelog nobody
needs or lose one in silence. The cases that matter come from Cargo's own
rules.

| In the package's Cargo.toml | Reading |
| --- | --- |
| `version` absent | Not published |
| `publish` absent, `true` or naming a registry | Published, given a version |
| `publish` set to `false` or to an empty list | Not published |
| Either field inherited | Resolved from the workspace Cargo would use |

A field inherited from the wrong workspace can change the answer. The model
takes the workspace the package names, or else the nearest one above it that
does not exclude it. It does not check that this workspace lists the package
as a member. Cargo refuses such a package by itself, so the project has a
more urgent error to repair. The reader of Cargo.toml leaves this search to the
model, as `design@cargo-reader@a-manifest-is-read-as-written` explains.

### A Cargo.toml we cannot use leaves a hole in the set

The set is needed before the project's documents are read, because it decides
whether the file at the assembled path is generated or written by hand. An
unusable Cargo.toml does not stop the model. The model remembers the trouble
for the checker and leaves the crate out.

The remaining set can then look like a smaller project. The checker once
believed it. With one of two crates left out, it asked the user to delete the
assembled changelog and to stop mentioning it in the other crate. With any number
of crates, it said that a version was too high when the entry that explained it
was in the crate left out. Someone who followed this advice had to undo it after
repairing the Cargo.toml. With three crates, it called the assembled changelog out
of date and asked for `generate`, which refuses to write the file without the
missing entries.

So the checker reports the Cargo.toml and the mistakes that each other changelog
shows by itself. The findings on the opening of a changelog, on a missing one, on
the version numbers and on the assembled file wait until every Cargo.toml can be
used. With two crates known, the opening could be judged earlier, since it has to
mention the assembled file whatever the others are. We let it wait too. The run
fails anyway, and the finding comes as soon as the Cargo.toml is repaired.

- `relies-on` `grounding@model@publication-eligibility`
- `relies-on` `grounding@model@workspace-inheritance`

## What should an entry say about itself? `subject:changelog-entry-categories`

Someone upgrading wants the changes that require work before the new features.
Someone preparing a release wants to know how large a version step the changes
call for. Both could read every sentence. A short label at the start of each
entry answers them, and lets tools sort entries and check the version.

```markdown
## Next release

- Migration, major: rename the `base` key of `[history]` and move it
  under `[project]`.
- New features, minor: `commits` accepts `--base`.

## 0.2.0

- New features, patch: messages name the repair.
```

The first word is the **category**, which says what kind of attention the
change needs. The second is the **class**, one of patch, minor and major. The
text can continue on indented lines, so an entry can hold several paragraphs or
an example. A heading inside a fenced example is part of the text.

### Why labels instead of headings for each category?

The changelog once had a section for each category. When it was divided among
the crates, a file with three entries could need three headings, and one of this
project's categories would have appeared in a single crate. The owner suggested
turning the sections into labels that become headings again once the files are
assembled. Each small file stays easy to write and the long one stays easy to
navigate.

### Who decides the words?

The classes describe the version steps Cargo understands, so they are the same
in every project and built into the tool. Categories describe what a project's
own users want to find. The project names them in its manifest, in the order the
assembled changelog should use. It can also reserve a category for particular
components. In this repository only the crate that carries the guidance may
report changes to the way of working. A reservation that names no component is
refused in the manifest. Nobody could use the category, and an author would
learn it only from a finding on the first entry.

A category cannot contain a comma or a colon. Those characters end the category
and the class in an entry, so a name containing one could be read back as
something else.

A tool can check that a category exists and is admitted for the crate. It cannot
tell whether a change really requires migration. That judgement stays with the
author and the reviewer.

### What does “Next release” promise a reader?

Entries under this heading describe a development version. Authors may rewrite,
combine or remove them as the work changes. Entries under a version describe
something people may already have installed. See
`design@knowledge-architect@changelog-section-fixed-at-release` for what may
still change there.

Every file keeps the heading, even with nothing under it, so an author always
has one obvious place to write.

The file alone cannot show that an entry crossed from one side to the other.
Suppose a branch adds an entry under “Next release” while main renames that
heading to 0.2.0 and opens a new one. In a trial Git rebased the branch without
a conflict and left the new entry under 0.2.0, and the changelog checks passed.
After integrating a release into a branch, look at where its own entries ended up.

### Entries written before the convention

A project adopting labels may have released versions without them. Inventing
labels years later would attribute judgements to people who never made them.
The project lists such versions under `unclassed`. Their entries are kept as
written, and the version check leaves those releases alone.

### Reading around a mistake

A line that is neither a heading, an entry nor its continuation is recorded as
unread, with its position. The rest of the file is still parsed. The checker
reports the line, and anything that would drop it has to stop, as
`design@model@assembled-file-not-overwritten` explains.

A malformed entry does not prevent the model from being built. No subject or
citation gets its identity from an entry, so a misspelt category cannot hide a
caller or change which design a reader finds. Citations inside a changelog are
read as they are in any other document. If records ever refer to individual
entries, this separation needs to be reconsidered.

- `relies-on` `design@model@nothing-of-a-project-is-compiled-in`

## Why can a changelog heading not name a pre-release? `subject:changelog-version-is-a-release-version`

A project may publish 1.0.0-rc.1 before 1.0.0 and reasonably want to describe
it. A heading for that version is refused all the same. Only three plain numbers
are accepted.

### The version check would have nothing to compare

A released version is judged against the one below it, using the class of its
entries. The Cargo book gives classes to steps between ordinary versions and is
silent about pre-releases. We would have to invent whether a major change may
lead to a second release candidate, and every project using the check would be
held to our invention.

Build metadata raises another difficulty. Versions that differ only in their
build metadata have the same precedence, so 1.0.0+build.5 cannot be placed
before or after 1.0.0. A number with a leading zero is simpler. Cargo refuses it,
so no package can carry that version.

### What the author sees

The heading is recorded as an unread line. This matters for the entries below
it, because they would otherwise appear to belong to the version above. The
checker reports the heading, and the assembled changelog is not written until
someone repairs it. Entries for a release candidate can stay under
“Next release” until the final version.

### What would change this?

A project that supports users on successive pre-releases could need a section for
each. That calls for a rule about which steps are allowed between them. Accepting
the heading and skipping the check would be a smaller change, though a reader
could then take a pass to cover a release nobody examined.

- `relies-on` `grounding@check@version-compatibility`
- `relies-on` `design@model@assembled-file-not-overwritten`

## Why does a crate's changelog skip versions? `subject:absent-version-section`

When crates share one version number, a release gives a new version to crates
that did not change. Writing an empty section in each of their files would add
headings with nothing to read and would give every release a round of edits. A
crate's changelog has a section for a version only when it has an entry for it.
An empty section for a released version is reported.

### What the missing version means

Someone reading a single crate can take the gap to mean that its authors recorded
nothing to plan for in that version. It does not prove that the code was
identical. Shared versions still make sense of the gap, because the version check
puts the files of all the crates together before comparing one release with the
next. See `design@check@changelog-bump-check`.

### A release nobody wrote about

A release can go out without an entry in any crate. Nothing in the files then
shows that it happened. A project whose crates have separate versions meets this
whenever one crate is released without an entry of its own. The version check
accepts the gap if the silent release was a patch.

Allowing an empty section would record such a release. It would also bring back
the empty headings this design avoids, unless it were limited to versions no
crate has an entry for.

- `relies-on` `design@check@changelog-bump-check`

## When does a project need an assembled changelog? `subject:assembled-changelog-from-two-crates`

The assembled file exists to give an overview across crates. With a single
changelog crate it would repeat that crate's entries in another arrangement. In
a project whose only crate sits at its root, the default path of the assembled
file is also where the crate keeps its own changelog, so generating it would
replace the original.

Nothing is assembled until there are two changelog crates, even if the manifest
names a path. A project can therefore write the setting early and start receiving
the file when it adds its second crate.

### What happens when a project shrinks to one crate?

The file generated earlier stays on disk, and no command maintains it any more.
It becomes an ordinary file that belongs to the project, and the checker points
out the leftover. See `design@check@generated-header-at-an-unassembled-path`.

## Where does the changelog of the whole project live? `subject:assembled-changelog-location`

People look for a CHANGELOG.md at the root of a repository. That is the default,
and the manifest can choose another path. The file is committed so that someone
browsing the repository can read it without running our tools. It is in none of
the published packages, for the reasons in
`design@knowledge-architect@package-include-whitelist`.

### Why name a path and not a component?

Placing the file with one of the components would fit the rest of the
manifest. It fails for projects like this one, where the root is not a
published crate and no crate represents the whole. A path works for both layouts.

### Which paths are refused?

Generating the file replaces whatever is at its path. Some choices would have two
writers disagree over one file, or destroy the only copy of something.

| The path names | What would go wrong |
| --- | --- |
| Nothing, or the project root | There is no file to write |
| A file generated by an extension | Each writer would undo the other, and every run would find one of them out of date |
| An old register listing | Its reserved path stays outside the walk and migration can remove the file |
| A location the older installed methodology kept for itself, in a tree that still uses it | Installation removed files it did not recognise, and generation would put this one back |
| The changelog of one of the crates | The entries people wrote would be replaced by a rearrangement of them |

The first four are refused as mistakes in the manifest or the layout of the
project. The last is reported by the changelog check. Accepting any path
would leave contributors to discover the conflict through a file that never
settles.

AGENTS.md, the handbook and the collected principles and assumptions are generated
too, and the conflict with them is noticed later. If the file does not exist yet,
generation refuses and says that another generator claims the path. If it does, it
is kept because it lacks the header of an assembled changelog. The message then
suggests moving the file away, which does not help. Choose another path.

The path is normalised in the way of
`design@model@declared-path-spelled-as-git-lists-it`, so that two spellings of one
file cannot escape the comparison.

- `relies-on` `design@knowledge-architect@a-tool-s-writes-lose-nothing-the-project-wrote`
- `relies-on` `design@check@installed-files-outside-the-walk`

## How should entries from several crates be arranged? `subject:assembled-changelog-layout`

Someone moves a project from 0.8 to 0.9 and needs to know which of its files have
to change. If the changelog is arranged by crate, the required changes are spread
over every crate in the list, between features that can wait. Grouping entries by
category first puts them together.

```markdown
## 0.9.0

### Migration

#### knowledge-architect

- major: …

#### knowledge-architect-gates

- minor: …

### New features
```

The owner first proposed grouping by crate, which would have made the file a
simple concatenation. Seeing the two arrangements side by side, they found this
one more useful to act on. We accept that the file no longer follows the order of
its sources and that a crate can appear several times under one version.

### Names and order

Crates appear under their package name. A reader outside the project knows a crate
from Cargo and may never have seen the name its component has here.

They follow the order in which the manifest declares the components. A project
already chooses that order and can put its main crate first. Alphabetical order
would need no choice, and would put the main crate first only by chance.

Empty levels are left out. In a version without categories, the crates come
directly under the version.

### The same arrangement for the changelogs of dependencies

`klarch changelog` shows a project what changed in the crates it depends on. It
uses the same arrangement, so that a reader finds the required changes in the
same place. Those crates may come from different projects with different
categories. Each one is placed according to what its own file states, as
`design@query@changelog-places-each-crate-by-its-own-preamble` explains. Crates
without categories for a version come before the categories.

## How could a setting forge part of a changelog? `subject:preamble-values-hold-no-line-break`

Every crate's changelog opens with a few lines generated from the manifest, among
them the list of categories. Tools in other projects read those lines one by one
to understand the file, because they have no access to the publisher's manifest.
See `design@check@category-order-in-preamble`.

Suppose the address of the assembled changelog contained a line break followed by
“Categories, in order: Fixes.”. The opening would then hold a second list that
nobody declared. The checker would accept it, since the file matches exactly what
the manifest produces. A dependent project could sort the entries by the wrong
categories.

### Refuse the break in every value we copy

A category, the assembled path and its address all end up in the opening. A line
break in any of them is reported as a mistake in the manifest, and that value is
ignored. The problem was first noticed for the address. The path is written into
the same sentence and could do the same, so refusing it for the address alone
would have repaired one instance.

A lone carriage return is refused for a different reason. Our own reader does not
treat it as the end of a line, so it forges nothing there. Markdown does. Someone
looking at the rendered page would see a separate line that no check had read as
one.

- `relies-on` `design@check@category-order-in-preamble`
- `relies-on` `grounding@model@line-boundaries`

## When should we refuse to write the assembled changelog? `subject:assembled-file-not-overwritten`

Suppose an author types “Next Release” with a capital R. The model does not
recognise the heading and takes every line below it for part of the file's
opening. A reviewer of the first implementation tried this. The assembled
changelog was written without any of that crate's entries, and the command
reported success.

The result looked just like a release in which the crate had nothing to
announce. Someone planning an upgrade would have no reason to suspect a missing
migration step.

### Stop when something would be left out

Before writing, compare what the sources hold with what the arrangement has room
for. The file is refused as a whole if anything would be lost.

| In a crate's files | What a reader would miss |
| --- | --- |
| An extra line in the opening, often below a misspelt heading | Possibly every entry of the crate |
| A line that could not be read, including a conflict marker | The line, and any entry it was meant to introduce |
| An entry without a label, or with a category unknown or not admitted for the crate | The entry |
| A changelog excluded from the walk | Every entry of the crate |
| A Cargo.toml that is excluded or cannot be used | The crate itself |

Other mistakes leave nothing out. An incomplete opening, a missing changelog or a
word that is not a class are reported by the checker and do not prevent writing.

The same refusal protects a file somebody wrote by hand at the assembled path. A
generated file starts with a header that says so. Without it, we assume the file
belongs to the project and ask its owner to move it.

### Every writer must give the same answer

The assembled changelog can be written by `generate`, by its staged form, by
`check --fix` and while history commands rewrite a commit. If one of them were
more permissive, the omission would return through that route. One function
decides for all of them, using the rule that also places the entries. A second
version of the rule could let through an entry that the arrangement then drops.

A refusal prevents the other generated files from being written as well, so the
command does not leave a mixture of old and new results. It names the first
obstacle and its repair. During a rebase this means resolving a conflict in a
crate's changelog by hand before regenerating the assembled one.

### Would a partial file with a warning be enough?

A warning reaches the person running the command. The file reaches readers who
never saw it. A note inside the file could help them, but they would still have
to find the missing entries in a repository they may not know. The contributor
running the command has the sources at hand and is shown the line to repair.

- `relies-on` `design@knowledge-architect@a-tool-s-writes-lose-nothing-the-project-wrote`
- `relies-on` `design@check@a-writer-refuses-over-an-incomplete-model`
- `relies-on` `design@check@category-order-in-preamble`
