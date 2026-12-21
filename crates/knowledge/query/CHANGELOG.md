# Changelog of knowledge-architect-query

This file holds the entries of this crate only. The changelog of the whole project is CHANGELOG.md in its repository.

Categories, in order: Migration, New features, Workflow.

Versions with no category and no class: 0.1.0.

## Next release

- Migration, major: Design partitions follow the area map and include
  enclosing introductions. Repair missing or ambiguous subject identifiers
  in the selection and extra area titles before partitioning.
  In partition inventories the enclosing heading now appears after
  “under” instead of “subject”.
- New features, minor: Individual grounding lookups and partitions with
  bodies include direct grounding premises and the titles of their
  applicability sections. Missing evidence is identified at the use.
- New features, minor: Show design areas, groups and subjects in authored
  order after the register opening. Include areas without subjects.
  Give readers following a design citation its local introductions and
  the map location.

## 0.11.0

- Migration, patch: `id` refuses an argument holding `@`, a whole reference given for the id, with the
  repair after the grammar:
  ``not an id: an id matches [a-z0-9]+(-[a-z0-9]+)+; give the id alone, the part after the last `@` ``.
  The line of a malformed id without `@`, and the exit code 1, are unchanged. A consumer whose tests
  pin that line for such an argument changes them.
- New features, minor: `worklist` with `WorklistMode::Write` takes as `seeds_from` a plan document's
  directory or its `README.md`, and seeds from that `README.md`'s section "What is already decided";
  it refuses a harvested slice.
- New features, minor: `worklist` with `WorklistMode::Verify`, when every report passes, writes
  `closing-sections.md`, every report's `## Decided` and `## Met outside the task` in the order of
  `agents.txt`, at every occasion. Each verdict file holds its act verdicts whole under
  `## Act verdicts`, then its light verdicts, `constrains` or `touches` with the action `respect` or
  `none` and an empty `owner-question`, as their lines under `## Light verdicts`, with no entry text;
  the line it prints per subject counts its act verdicts.
- New features, minor: every published crate compiles for Windows, where `knowledge-architect-git`, and
  each crate that depends on it, did not.
- New features, minor: `changelog`, `ChangelogRequest` and `VersionRange` in
  `knowledge-architect-query`, the logic of the command `changelog`, and `cli::ChangelogArgs` with
  the variant `cli::Command::Changelog` in `knowledge-architect`, a binary that flattens
  `cli::Command` offering the command with no change.

## 0.10.0

- New features, minor: the package `knowledge-architect-query` holds the logic of `show`, `issues`, `tripwires`, `anchors`, `id` and
  `worklist` as typed functions, and depends on nothing of the checks, for a program that consults a record.
