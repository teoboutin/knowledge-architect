---
kind: todo
---
# Design guidance describes the premortem without naming it, and other activities use the name

## Summary

Planning, recording, bounded and execution guidance speak of the premortem or of its causes. Design guidance, where the step is
made, describes it as assuming that the agreed design shipped and failed, and never gives the word.

## Details

### What

`grep -in premortem crates/methodology/src/guidance/*.txt` finds it in the texts of planning, recording,
bounded and execution, and not in design's. Planning has a plan hold a "Premortem tracing each failure
cause to its thread". Design guidance also limits the step on bounded work to
a reversal with named effects, where bounded guidance says "For each premortem cause" with no word on
a change that owed none.

### Why it matters

A session that reads the activities in order meets a term with no definition. It has to infer that
the two are one step, and whether a bounded change with no premortem owes an account of it.

### What would close it

The section "Before implementing" of design guidance names the premortem, and bounded guidance says
that its account applies where design guidance asked for one.
