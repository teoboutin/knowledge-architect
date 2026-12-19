---
kind: deferred
---
# A finding carries a fix, which `check --fix` applies, and no suggestion an editor or an agent could offer beside it

## Summary

A finding of the checker carries at most one `Fix`, a write or a removal that `check --fix`
applies, per `design@check@fix-scope`. A repair that needs a choice, such as which of two spellings
of a path to keep, has no field: it is stated in words in the finding's action alone. A field for
such suggestions, tagged as rustc tags each suggestion with an applicability, was weighed by the
design that made a finding an enum of kinds, `design@knowledge-architect@a-finding-is-an-enum-of-kinds`,
and parked, since no consumer of it exists.

## Details

### What

- **Where a suggestion would go.** Beside `Fix` on `Custom` and on each of the checker's variants
  that has one, as a list of candidate edits that no command applies, each tagged with how safe it
  is to apply, as rustc's `Applicability` (`MachineApplicable`, `MaybeIncorrect`, …) tags its
  suggestions.
- **Why it is not built.** Nothing reads it today: `check --fix` applies only the kinds
  `design@check@fix-scope` lists, which need no choice, and no editor integration or agent text
  reads a finding as data. The owner reported that the quick fixes of paths, whose spec was deleted
  unbuilt by the commit "The spec of the path quick fixes leaves unbuilt, on the owner's word, with
  the issues on it", are on hold and not yet fully ruled out, and that an extension might want quick fixes of
  its own.
- **What a design would decide.** Whether a suggestion is a variant of `Fix` that `--fix` never
  applies, or a field of its own; which consumer reads it; and whether
  `design@check@safe-fix-definition` admits any of them to `--fix`.

### Why it matters

A repair that needs a choice is today readable only from the text of a finding, which is internal,
per `design@knowledge-architect@printed-output-internal-unless-named`, so no program can offer it.
`issue@check@no-command-applies-the-repair-a-message-finding-names` meets the same limit for a
repair that replaces a span.

### Trigger

The first design that adds a fix needing a choice, such as a respelling of a path, or a consumer
that reads a finding's repair as data, an editor integration or an extension that asks for quick
fixes of its own.
