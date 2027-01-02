---
kind: observation
---
# A direct edit to a handbook page can disappear during regeneration

In a disposable project created with `klarch init --docs-only`, append
a sentence to the published Author chapter. The checker reports an
outdated generated file and advises transferring direct edits to the
sources first. Running `klarch generate` or `klarch check --fix` directly
can still remove the sentence without an opportunity to act on that
advice.

The generator can reproduce its edition. An uncommitted edit to that
edition may have no other copy. See `design@check@regeneration-discards-hand-edits`.

## A new file can disappear too

In a disposable project, an investigator added an untracked note
and a JSON file to the generated handbook. The checker identified
them as outside the edition and `check --fix` removed both. Git
could not restore either. Compare that with a tracked page retired
by an upgrade before deciding whether extra protection is worthwhile.

We tried to keep each untracked file and report it, on 24 December 2026. In a new project without a commit, all
pages are untracked. Dropping a harness from `[agents]` then left our own agent definitions behind, and `check` failed until someone deleted them
by hand. So a repair has to tell our own pages from those of a contributor.

## Open question

How often do contributors lose edits despite the catalogue and repair
guidance? If it recurs, investigate whether a tool can distinguish such
edits from ordinary stale output cheaply enough to justify intervention.
