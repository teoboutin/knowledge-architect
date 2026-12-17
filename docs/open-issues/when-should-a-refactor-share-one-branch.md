---
kind: question
---
# When should several implementation slices share one branch?

## Summary

Use the experiment in `milestone@plans@executable-methodology` to decide whether to offer
an execution method for refactors whose intermediate states are costly to make mergeable.

## Details

### What

Compare targeted investigation, intermediate code and record review, periodic transcript
review and one final integration review with the usual slice process. Track actual handoffs,
deliberate inconsistencies and their lifetimes, review effort, findings that would have been
cheaper earlier, discarded compatibility work and failures to recover intent.

### Why it matters

Requiring coherent intermediate installations can consume most of a redesign. Deferring
checks can let assumptions drift across sessions. A branch-specific exception supplies
an opportunity to observe both costs.

### What would close it

Read the checkpoint and retrospective evidence at integration. Decide applicability,
owner involvement, intermediate evidence and the conditions for closing a refactor.
Distinguish changes justified for every plan from those specific to a coupled migration.
