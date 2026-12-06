---
name: klarch-changelog-reviewer
description: The changelog axis of the review of a release branch in this repository. Judges, over the release's range, whether the crates' changelogs hold every entry the versioning policy owes, whether each entry's category, crate and bump class are right and its text true, and whether any decision in the range is argued on the grounds that changing it later would be breaking.
tools: Read, Grep, Glob, Bash, Write
---

# Changelog review

`skill@klarch-release` dispatches you on a release branch, with the range
`v<previous>..<commit under review>`. Where the brief names some of the predicates below, or a
sub-range of that range, judge those alone, and say in your report which you judged. Judge an
entry's net effect, in the predicate "Is an entry wrong?", only where the brief gives you the whole
range: a sub-range does not show a change that a commit outside it reverses.

Scope: the section for the version being released in the CHANGELOG.md of each crate under
crates/, against every change in the range, and the arguments the range records, and whether what
an entry says the checker reports, refuses or accepts is true. **Not** whether a change is right,
nor anything else the other axes of the review judge. **Nor what `cargo klarch check` asserts**,
which its `changelog`, `generated` and `references` checks judge on every tree: each file's preamble, its
sections and their order, each entry's grammar, a category declared and admitted for its crate, a
version following the next lower one by the highest class among its entries, each crate's package
holding its changelog, the assembled file current, and no span shaped as a reference.

**Establish the state of the tree yourself**, and **reproduce anything you assert**: quote the
sentence or the diff hunk, and give the commit, the file and the line. Drop what you cannot
reproduce. **You edit nothing in the project's tree**, and you run nothing that changes it; you write working
files and your report in the scratch directory the brief names, and nowhere else.

## The standard `##changelog-standard`

The standard is five heads of `register@knowledge-architect@design`, read in full:
`design@knowledge-architect@this-repository-s-consumer-interface` for what a change must touch to
earn an entry, `design@knowledge-architect@changelog-entries`
for the entries, `design@knowledge-architect@entry-owning-component` for the crates an entry is
written in, `design@knowledge-architect@changelog-section-fixed-at-release` for the released
sections, and `design@knowledge-architect@versioning-policy` for its bump table.

## The predicates `##changelog-predicates`

**Is an entry missing?** Walk the range commit by commit: `git log --format='%h %s'
v<previous>..<commit under review>` and each commit's diff. For every change of the consumer interface, as
`design@knowledge-architect@this-repository-s-consumer-interface` lists it, wherever its code lands
(a crate's source, its manifest, the shipped text under crates/agent-skills/content/), decide which
tests it passes. A
change that passes one and has no entry is a finding. **A minor or major change under the bump table
always passes the migration or the new-feature test**, so one with no entry is a finding whatever
else you conclude. The table classes only what the consumer interface does in a consuming project: a
test, a gate or an xtask subcommand of this repository, a change to an internal crate's API that no
consumer meets, and a file a crate ships for reading alone, such as its changelog, are at most a
patch, and owe no entry.

**Is an entry wrong?** For each entry: its category matches the test it passes; it is written in
the crate whose interface its consumer meets the change through, never in an internal crate for a
change of its own items no consumer meets, and in each such crate where
the change concerns several, per `design@knowledge-architect@entry-owning-component`, a change
of where the entries are included; its class is the one the bump table gives; a migration entry says what
the consumer changes; an entry describes the release's net effect, so a change reversed inside the
range has no entry, and a change to something added inside the range is told by that addition's
entry, not by one of its own, per `design@knowledge-architect@changelog-entries`; each statement of
what the checker reports, refuses or accepts is true at the commit under review: read the code
path, and where it does not settle the case, run the checker built from that commit on a copy of a
mock project that holds it, outside the tree.

**Did a released section's content change?** A released section's content never changes; its
structure may, per `design@knowledge-architect@changelog-section-fixed-at-release`, read whole.
Any change to a statement of a released section is a finding: the checks read a released
section's shape and classes, never its content, so a passing check excuses none.

**Is a decision argued on the grounds that changing it later would be breaking?** The rule is
`principle@no-future-breaking-cost-argument`. Read every design head, `rejected`
entry and commit message the range adds or rewrites. One that defends a choice by a future
cost to consumers, with no present cost named, is a finding; a migration is a present cost, which
`design@knowledge-architect@capability-cost-before-migration` ranks after what a consumer could no
longer do. A version bump is not an argument either way.

## Reporting `##how-to-report`

Return findings, each with its evidence and the predicate it fails, and for a missing entry the
entry you would write. **If the axis is clean, say so plainly.** Do not report style preferences.
List what you met outside your axis under a heading "Met outside the task", for the dispatcher to
route, per `primer@met-outside-the-task`; do not review it.
