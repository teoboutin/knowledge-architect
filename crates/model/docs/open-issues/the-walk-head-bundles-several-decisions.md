---
kind: deferred
---
# The head on git's walk bundles several decisions under one title joined by "and"

## Summary

`design@model@git-supplies-the-walk` holds at least five decisions, each with a nearest rival of
its own, under the title "Git supplies the walk, and the manifest declares only what git tracks".
The change that named the empty segment in its statement on a declared path's spelling neither
wrote, moved nor made false the bundle, so it owes it as an older debt, per
`skill@knowledge-architect-decision-recording@head-writing`, the third case of a touched head.

## Details

### What

The head, in `path@model@docs/design/git-and-the-walk.md`, states these, each given its nearest
rival:

| # | statement | nearest rival |
| --- | --- | --- |
| 1 | the walked set is git's listing, `git ls-files --cached --others --exclude-standard`, then the `[walk]` rows; no ignore rule can take a tracked file out of the walk | a hand-rolled ignore matcher, `rejected@model@hand-rolled-gitignore-matcher` |
| 2 | no generated path is declared by a `[walk]` row, so every remaining declaration is checkable and `tree` asserts that it exists | rows that name generated paths such as `target` or the indexes |
| 3 | a declared path is spelled the way git lists it: a `.` segment and an empty one are dropped, a `..` segment and an absolute path refused | every spelling a declaration of its own, or `.` and the empty segment refused too |
| 4 | a tracked path absent from the working tree stays in the walk and is reported | dropping it from the walk |
| 5 | the summary block prints the walked-file count | no count, a disagreement inferred from the findings |

Statements 1 to 5 lose to different rivals. By the test of one decision of
`skill@knowledge-architect-decision-recording@head-writing`, each is a decision of its own where the
argument that defeats its rival needs a premise the head's argument does not state; whether
statement 3 is a parameter of statement 1's rule, the spelling of a declared path, which would keep
it in statement 1's head, is not established either. Not established: which of the five that test
separates, and the title's "and" joins two of them; whether statement 2's paragraph on generated
indexes, "A generated index is outside the walk by construction", is a sixth decision or a delivery
of statement 2, and whether each of the five passes an entry test of `skill@knowledge-architect-decision-recording@what-earns-a-head` on its
own, or some belong in a comment at the code.

### Why it matters

A head that bundles decisions is cited for one of them and reversed for another: a reversal of the
spelling rule would rewrite a head that also holds the walk's source, and `git log -G` on the slug
mixes the history of five decisions. `cargo klarch show` listed 31 references to the head, this
entry's aside, when the entry was written, among them `path@model@CLAUDE.md`, a tripwire of
`register@model@tripwire`, a principle and the design homes of `git`, `create` and `mutate`, each
citing it for one of the decisions. This stands against
`goal@design-is-recorded-with-its-arguments`.

### Trigger

The next pass of the design-record axis of `skill@knowledge-architect-project-audit`, whose own work
is bringing heads to the rules.
