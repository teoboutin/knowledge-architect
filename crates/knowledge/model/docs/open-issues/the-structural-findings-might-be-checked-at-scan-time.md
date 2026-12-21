---
kind: question
---
# Would the model's structural findings be better checked at scan time?

The owner reported believing that the structural findings of phases 2 and 3, such as a slug defined
twice, make more sense checked at scan time. They run today after the scan, in a separate call.

## What remains open

`design@knowledge@validity-for-exploration` settles who establishes
the guarantees and when readers need them. The assumption that a
lookup can always use partial observations failed in
`issue@query@unreadable-input-disappears-from-lookup`.

Decide where validation runs when carrying out
`issue@knowledge@validate-record-for-exploration`. Currently
`Model::build` collects observations and a separate call to
`foundation` judges them. Consider how a caller could accidentally
bypass validation with each design. Keep enough information to
explain the repair, including both sites of a duplicate identity.
Preserve the reasons for withholding misleading downstream findings
in `design@knowledge-architect@phases-gate-the-report`.
