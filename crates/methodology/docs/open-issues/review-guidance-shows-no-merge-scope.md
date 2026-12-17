---
kind: todo
---
# Review guidance shows the scope of a checkpoint and none of a merge

## Summary

Every branch owes a merge review, and both examples of a scope file, in review guidance and in
`path@cli@README.md`, are a checkpoint's. A merge scope
made from it is refused, one error at a time.

## Details

### What

"Define the scope" of review guidance holds one JSON example, with `"moment":"checkpoint"` and
`boundaries`. On 2026-12-17 a session changed the moment to `merge`, listed the changes of its branch
and added `sessions`. `review --preview` refused it twice:

1. "adversarial boundaries require a code checkpoint", from `path@methodology@src/review.rs`;
2. "supply the specification, original work and applicable search evidence for informed reviewers",
   from `path@orchestration@src/review.rs`.

Without `sessions`, `Basis::axes` refuses first, with "required transcript review lacks session
evidence". The prose does say that boundaries belong to code checkpoints and that a merge needs
sessions. It asks for top-level `grounding` "for informed readers", and does not say that a scope whose
changes hold `decision` is refused without it.

### Why it matters

The merge review is the one no branch may skip, and its scope is the larger of the two. The session
learns its shape from refusals.

### What would close it

An example of a merge scope with `sessions` and `grounding`, and the changes that require `grounding`
or `specifications` stated beside it, with the README pointing to the one home or agreeing with it; or one refusal that names every missing or
misplaced field.
