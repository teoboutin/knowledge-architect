---
kind: todo
---
# A row of `[walk]` may keep out a file the model requires, and diagnostics differ

## Summary

Recheck required files against `skip-dirs`, `skip-files` and `exclude`.
The shared AGENTS.md is checked in the last phase per
`design@check@shared-entry`. This alone gives no rule covering every
required input.

## Details

### What

- The installed Claude tree reported an excluded root CLAUDE.md in
  phase 2 because its sections defined entities. Shared introductions
  define none.
- The rule to build: a row of `[walk]` that keeps out a file the model requires is refused.
  Consider the manifest,
  knowledge-architect.toml, for example. A `skip-files` row may name it,
  as the reproduction of
  `issue@check@a-linked-manifest-splits-the-readers` does
  to keep a linked manifest, and no finding names that row; what a row naming a manifest that is a
  plain file changes is not established. Which other files the model
  requires, such as a Component's required documents and its register homes, which
  `design@model@components-carry-the-same-documents` lists and `tree` asserts, is not
  established: whether a row can keep one of them out today, and what is reported then.
- Where the refusal belongs: a declaration that is wrong is a phase-1 finding, absent from the
  configuration, per `design@model@a-wrong-declaration-is-a-finding`, so a refused row would leave
  the walk; whether the refusal can be decided in phase 1, from the manifest and the harness alone,
  or needs the listing, is not established.

### Why it matters

A file a row keeps out is read by no check, and a model built without it lacks what that file
defines, which every finding computed from it then misses, against
`goal@documentation-stays-consistent`. One case reported and the rest silent is a rule nobody can
state from the tree.

### What would close it

A design discussion that lists the files the model
requires and decides where a row naming one is refused; the refusal built, with a test over a mock
project for each kind of file; the case of `tree` folded into it. A stricter check, so a
Migration entry names what a project that keeps such a file out must change.
