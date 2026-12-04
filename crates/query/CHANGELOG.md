# Changelog of knowledge-architect-query

This file holds the entries of this crate only. The changelog of the whole project is CHANGELOG.md in its repository.

Categories, in order: Migration, New features, Workflow.

Versions with no category and no class: 0.1.0.

## Next release

- Migration, major: `worklist` under `WorklistMode::Write` packs the selection of the record its
  seeds give, not the whole record: the seeds, every entry that cites a seed and every entry a seed
  cites, the `rejected` entries their heads cite and the issues and tripwires citing those heads,
  each pull-in alone, every entry of a declared register whose `search-whole-for` names a Component
  the work touches, every goal, and the principles in scope or pulled in. A caller that has every
  entry graded gives each as a pull-in. Under `WorklistMode::Verify` and `WorklistMode::LeftOut`, a
  snapshot that opens with no account of the search, one an earlier version wrote, is refused.
- Migration, major: `WorklistMode::Write` gains the fields `pull_ins`, `planned` and `components`,
  and `WorklistMode` the variants `Titles`, with the files of the work whose words leave its bound,
  and `LeftOut`; a program that builds or matches the value
  names them.
- New features, minor: `WorklistMode::Titles` writes the title listing a seed review reads, cut by
  search unit above the bound, and `WorklistMode::LeftOut` prints the entries a search's selection
  did not hold, from its snapshot. Under `WorklistMode::Write`, the principles in scope are graded
  by principle agents, an entry cited outside the selection is given by its title line, the run
  prints the selection's size against the whole record's, and the snapshot lists the planned files,
  the Components named, the seeds, the pull-ins and the selection; under `WorklistMode::Verify`,
  the generated lines and the fit lines mark a seed `(seed)` and a pull-in `(pull-in)`.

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
