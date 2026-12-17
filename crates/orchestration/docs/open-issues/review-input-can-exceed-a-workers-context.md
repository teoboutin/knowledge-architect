---
kind: design
---
# A full branch patch can exceed the context available to each reviewer

## Summary

The worker receives an instruction to read each material in full. A large
integration branch can make that impractical for every reader of the change.
Preview counts assignments without estimating how much each reader must read.

## Details

### What

During the executable methodology integration the binary full-index diff
against main exceeded 7.5 million bytes. Messages, grounding and session
excerpts were additional inputs. This is a measurement of the prepared
material. No full-size paid run established a particular client's failure
threshold. The bounded delivery of a result to the main session does
nothing to bound what a worker has to read to produce it.

### Why it matters

Under `design@orchestration@review-scope` the judgement covers the full range.
Repeated full reads are expensive. A worker that cannot finish can report
a gap, but giving another worker the same input repeats the problem. A
well-formed reply alone cannot prove the patch was read.

### What would close it

Decide how to preview the cost and divide oversized assignments while
preserving independent judgement of the cumulative change. Try grouping
by subject with an explicit inventory of commits and paths, overlapping
coverage for cross-cutting changes and a separate check of interactions.
Account for deleted files, moves, earlier repairs, common prerequisites,
the final range and changes after each reading. Demonstrate on a real
large branch that a missing group remains visible and that a smaller
branch need not pay for the extra coordination.
