---
kind: observation
---
# A row of `[walk]` may keep out a file the model requires, and diagnostics differ

Recheck required files against `skip-dirs`, `skip-files` and `exclude`.
The shared AGENTS.md is checked in the last phase per
`design@check@shared-entry`. This alone gives no rule covering every
required input.

## Context

- Up to version 0.13.0, a row that kept out the root CLAUDE.md of an old installation was
  reported in phase 2, because its sections defined entities. Shared introductions
  define none.
- The rule to build: a row of `[walk]` that keeps out a file the model requires is refused.
  Consider the manifest,
  knowledge-architect.toml, for example. A `skip-files` row may name it,
  as the reproduction of
  `issue@check@a-linked-manifest-splits-the-readers` does
  to keep a linked manifest, and no finding names that row.
- What happens today was tried in December 2026 on a new project with the handbook, with a row of
  `exclude` for one file at a time:

  | Excluded file | What `check` reports |
  | --- | --- |
  | docs/goals.md | A finding in phase 2 that names the row |
  | docs/design/README.md | “invalid subject register”, which does not name the row |
  | docs/principles.md, README.md, AGENTS.md, knowledge-architect.toml, the README.md of the handbook | Nothing |

  Whether each silent file is one the model requires is not established. The documents of a
  component are listed in `design@model@components-carry-the-same-documents`.
- Where the refusal belongs: a declaration that is wrong is a phase-1 finding, absent from the
  configuration, per `design@model@a-wrong-declaration-is-a-finding`, so a refused row would leave
  the walk; whether the refusal can be decided in phase 1, from the manifest and the harness alone,
  or needs the listing, is not established.

## Why it matters

A file a row keeps out is read by no check, and a model built without it lacks what that file
defines, which every finding computed from it then misses, against
`principle@incomplete-verification`. Today one row is refused by name, another leads to a misleading
finding and others pass in silence.

## Possible resolution

A design discussion that lists the files the model
requires and decides where a row naming one is refused; the refusal built, with a test over a mock
project for each kind of file. A stricter check, so a
Migration entry names what a project that keeps such a file out must change.
