---
kind: todo
---
# The git library's contracts on what reaches git and what a failure answers, fixed on one branch

## Summary

A cluster of the issue record: three entries on what the functions of `path@git@src/` let reach git
and what they answer when git fails, which one branch closes together. Each member's own entry holds its
observation, its reason and its closing work; this entry holds only that they go together.

## Details

### What

The members:

- `issue@git@arguments-reach-git-unchecked`
- `issue@git@paths-are-decoded-outside-the-listings`
- `issue@git@rev-parse-answers-none-for-every-git-failure`

They go on one branch because each touches how the `git` crate builds an invocation or reads its
answer: `Invocation` and the decoders the operations share, in `path@git@src/invocation.rs`, and the
operations that build one and read its answer, in `path@git@src/listing.rs`,
`path@git@src/history.rs`, `path@git@src/repository.rs` and `path@git@src/snapshot.rs`; so one
grounding in those modules and their heads serves all three. Found by a triage
of the whole issue record on 2026-11-11, which read every entry against the tree and sized it: each
member was judged to have a clear path to closing, and to be more work than a fix of a few dozen
lines.

### Why it matters

Each member's cost of being left is its own entry's. Taken one per branch, each pays again the
grounding, the review and the merge that the others share, so the cluster is the unit the roadmap
orders.

### What would close it

One branch that closes every member. A member closed alone, or found to need a design discussion,
leaves this list in the commit that closes it or moves it; the entry closes with its last member.