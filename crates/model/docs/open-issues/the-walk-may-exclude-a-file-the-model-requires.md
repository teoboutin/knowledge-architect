---
kind: todo
---
# A row of `[walk]` may keep out a file the model requires, and only one such case is reported

## Summary

The manifest's `[walk]` rows, `skip-dirs`, `skip-files` and `exclude`, may name any path. A row
that keeps out a file the model requires is reported in one case only: under the `claude` harness,
a root CLAUDE.md outside the walk, by `check` in `path@model@src/tree.rs`, with the
repair of each cause that holds, "remove the row of [walk] that keeps it out" for a walk row and
"change the table of the extension that generates it, so that it generates another file" for an
extension's generated list, and beside them "where the project runs no agent under the `claude`
harness, declare `harness = []` in [agents]". The direction: the walk does not allow excluding a
file the model requires, since a model built without it lacks what it defines, as "Why it matters"
says.

## Details

### What

- The one case reported today, in phase 2: "the root CLAUDE.md is outside the walk, so the model lacks what it defines and its import of the installed primer cannot be read", raised in `check` of `tree` when the root CLAUDE.md is
  present and the walk does not read it.
- The rule to build: a row of `[walk]` that keeps out a file the model requires is refused.
  Under the `claude` harness the root CLAUDE.md is one such file. The manifest,
  knowledge-architect.toml, is another, under the same direction: a `skip-files` row may name it,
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

This case stays in phase 2, in `model`'s foundation, while every other finding on the installed files is
in the last phase; this work replaces it.

### Why it matters

A file a row keeps out is read by no check, and a model built without it lacks what that file
defines, which every finding computed from it then misses, against
`goal@documentation-stays-consistent`. One case reported and the rest silent is a rule nobody can
state from the tree.

### What would close it

A design discussion under `skill@knowledge-architect-design` that lists the files the model
requires and decides where a row naming one is refused; the refusal built, with a test over a mock
project for each kind of file; the case of `tree` folded into it. A stricter check, so a
Migration entry names what a project that keeps such a file out must change.
