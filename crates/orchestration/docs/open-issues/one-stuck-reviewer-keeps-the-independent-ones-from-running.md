---
kind: design
---
# A reviewer that waits or runs out of attempts keeps every later reviewer from starting

## Summary

A review pass runs its assignments in order and stops at the first question. An assignment that uses its
three attempts ends the pass, with the independent reviewers after it never launched.

## Details

### What

Observed on 2026-12-17 in one merge review of seven assignments. It stopped for a question six times
and never reached the sixth assignment. When code-claims reported a gap for the third time, `resume` ended with
"repeated incomplete report, investigate before starting another pass". code-shape and the transcript
reader had not run. No step before the judgement of the independent reports depends on code-claims.

In `path@orchestration@src/review/drive.rs` the bound `round >= 2` is tested after the answer to the third
question is consumed. The question asks for "direction for a new independent attempt" that can no
longer be made, and nothing tells the main session so. After the refusal `inspect` reports no
unanswered question and five outstanding actions.

Suspected mechanism: the order that the transcript reader needs, after the others, is applied to
assignments that are independent of one another.

### Why it matters

The main session finds each reviewer's questions one at a time, and loses the findings of the
reviewers never launched. A new pass over the same commit pays again for those that had finished.

### What would close it

A decision, against `design@orchestration@verification-pass`, on whether independent assignments go on
while one waits or has failed, and on what an exhausted assignment leaves possible. The third
question, if it is still asked, says that its answer permits no further attempt.
