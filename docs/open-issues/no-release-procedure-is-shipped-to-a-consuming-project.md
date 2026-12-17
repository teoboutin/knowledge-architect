---
kind: todo
---
# No release procedure is shipped to a consuming project

## Summary

This observation concerns the former installed suite. Recheck it against current guidance
and its implementation. Historical identifiers below, including in quotations,
use slashes between their parts.

This repository releases its crates by a procedure of its own, skill / klarch-release with the
release workflow, and ships none of it. The owner reported intending to ship the generic parts of
that procedure later, built on the changelog model, the bump check and `cargo-reader`, which the
milestone on per-crate changelogs built. Nothing schedules that work yet.

## Details

### What

The owner reported, in the design discussion of the per-crate changelogs, the intent to start
publishing the generic parts of this repository's release procedure to go with the changelog model,
later, and that no consuming project needed to maintain such a changelog and publish at that time,
which the owner expected in the following weeks to months: a report of the owner, not measured.

What exists that such a procedure builds on:

- the changelog model, which reads each crate's CHANGELOG.md and renders the assembled file, per
  `design@model@changelog-entry-categories` and `design@model@assembled-changelog-layout`, and the
  checks over it, per `design@knowledge-architect@model-crate`;
- the bump check, which judges each released version against the classes of its entries, per
  `design@check@changelog-bump-check`;
- `cargo-reader`, which reads a `Cargo.toml` and the output of `cargo metadata`, per
  `design@knowledge-architect@cargo-reader-crate`;
- this repository's own procedure, skill / klarch-release: the choice of the version, the changelog
  section, the checks of the shipped text, the package lists, the dry run, the review and the merge,
  the owner's word to publish, the tag and the publish, and a failed publish; and the release
  workflow, `path@knowledge-architect@.github/workflows/release.yml`.

Which of these parts are generic, and what stays this repository's own, such as the checks of the
shipped text, is not decided. Two bounds are known:

- the changelog steps of such a procedure read the consumer interface each project records, per
  design / agent-skills / consumer-interface-recorded-in-heads, to tell a change an intended consumer
  meets from one none meets;
- the versioning and publishing policy stays with each project, and the shipped procedure carries
  generic steps alone, per
  `issue@knowledge-architect@the-workflow-has-no-skill-for-branch-work-or-releasing`.

The rule of the consumer interface does not depend on such a procedure.

### Why it matters

Under `goal@generic-tools-and-procedures-are-shipped`, the generic part of a publishing method is
shipped once the owner takes it in, and the owner reported intending to. Until then a consuming
project that declares `[changelog]` gets the checks of its changelogs and writes its release
procedure by hand, which `issue@knowledge-architect@the-publish-order-is-spelled-by-hand` shows
drifting in this repository.

### What would close it

A design discussion of the release procedure a consuming
project gets, whose plan document says what of skill / klarch-release it generalises, and the work
it plans built; or the owner's word that the procedure is not taken in.
