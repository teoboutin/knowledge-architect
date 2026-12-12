---
kind: todo
---
# A design-record audit could prune by the entry tests before it reads wording

## Summary

The design-record axis of `skill@knowledge-architect-project-audit` judges every entry against every
rule in one pass. The owner reported proposing that its default method first judge every head and
`rejected` entry against the entry tests and the recording tests alone, removing what passes none,
and only then read the remaining entries for wording, titles and splits.

## Details

### What

Today `design@agent-skills@design-record-axis` re-applies every rule on design heads, principles and
`rejected` entries to every entry, and its auditors read each entry whole for all of them at once.
The proposed method has two steps: a pruning step, which judges only whether each entry passes an
entry test or a recording test, as `design@agent-skills@entry-test-1-reads-function-and-contract`
and `design@agent-skills@losing-alternatives-filter` read them, and removes the entries that pass
none, as `design@agent-skills@audit-outcomes` lets the session remove them; then the present pass,
over what remains. The owner reported the plan to run the pruning step first on this repository, on
a branch of its own, as `issue@agent-skills@this-repository-s-heads-await-the-design-record-axis`
records.

### Why it matters

Every entry the pruning step removes is one the costlier step does not read for its wording, its
title or its split: a judgement of one question per entry against a reading of every rule. The
saving is not measured; the pruning branch on this repository gives a first measure, the count of
entries removed against the count read.

### What would close it

A decision under `skill@knowledge-architect-design` on the axis's method, recorded in
`design@agent-skills@design-record-axis` and the project-audit skill: the pruning step made the first
step of the default pass, with its rule for an entry the two readings disagree on, or the single
pass kept, with the reason; informed by the measure of the pruning branch.
