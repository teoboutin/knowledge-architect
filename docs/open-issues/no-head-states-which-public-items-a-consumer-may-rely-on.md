---
kind: question
---
# No head states which public items of the published crates a consumer may rely on

## Summary

Every published crate's public items are public in the Rust sense and on crates.io, but the owner's
intent is that only some of them are offered to consumers as an interface they may rely on: the
command line of `klarch`, the gates and the mutation libraries, and the framework an extension's
binary is built on. The other public crates, `git`, `cargo-reader` and `query` among them, are
built for this project itself. No head defines the line, nor how an item enters the offered
interface, when, or what entering it binds.

## Details

### What

- `design@knowledge-architect@facade-role-modules-per-kind-of-use` says which crates hold what an
  extension is written against (`check` and `cli`) and which hold what no extension is written
  against (`query`, `transcript`, `create`, `worktree-pool`, `git`, `cargo-reader`), and
  `design@knowledge-architect@api-facade` gives every crate a facade, `testing` holding what an
  extension's tests are written against; neither says that the second group is no interface a
  consumer may rely on.
- `design@knowledge-architect@versioning-policy` classes "a breaking change to the library API" as
  major, without saying which library API.
- The owner stated, at the review before the merge of slice 4 of the per-crate changelogs, the
  list of the summary, said it may be incomplete, said that nothing is done to cater to an external
  consumer relying on an item outside it, and asked for a later discussion that defines the
  line and the methods to decide what enters the offered interface, when and how: the opt-in is
  item by item, and binds once documented as more stable.
- The instance that raised it: `design@query@a-function-takes-a-configured-manifest` was argued
  from whether a program that links `query` and no check is served by
  `goal@documentation-has-a-structure-and-a-model`; the head now rests on that intent of the owner, not yet drafted as a goal.

### Why it matters

The versioning policy classes changes by what a consumer could no longer do, per
`design@knowledge-architect@capability-cost-before-migration`, and a head that argues from what a
consumer relies on, as the instance does, has no recorded line to read. A release's review cannot
tell whether a change to `query`'s functions is a library break, which strains
`design@knowledge-architect@versioning-policy`.

### What would close it

A design discussion under `skill@knowledge-architect-design`, on the owner's word or when a change
is classed by whether a consumer relies on a public item: the line of the offered interface, the
owner's intent that bounds what the project serves, drafted as a goal under
`skill@knowledge-architect-goal-setting`, and how an item enters it and what entering binds, in a
head of `register@knowledge-architect@design` that `design@knowledge-architect@api-facade` and
`design@knowledge-architect@versioning-policy` cite; `design@query@a-function-takes-a-configured-manifest`
then cites the goal.
