---
kind: design
---
# The facade head names neither `gates` nor `mutate`, two crates whose library is in the consumer interface

## Summary

`design@knowledge-architect@api-facade` makes each crate of the checker's tools a facade, its
public surface read in its lib.rs and every `pub` item no consumer can reach refused by
`#![warn(unreachable_pub)]`. It lists `check`, `cli`, `query`, `transcript`, `create`,
`worktree-pool`, `history`, `git`, `cargo-reader` and `testing`, and `model` by its own head.
`design@knowledge-architect@this-repository-s-consumer-interface` puts the libraries of `gates` and
`mutate` in the consumer interface, and neither crate is named by the facade head nor carries the
lint.

## Details

### What

At the tip of slice 2 of the milestone of the consumer interface:

- `grep -ln unreachable_pub crates/*/src/lib.rs` lists eleven crates, and not `gates`, `mutate`
  or `agent-skills`;
- `path@gates@src/lib.rs` declares `pub mod process` beside its re-exports, so its public surface
  is not read in lib.rs alone; `path@mutate@src/lib.rs` keeps its modules private and re-exports
  at its root.

The facade head's title limits it to "the crates of the checker's tools", and its argument, a
public surface read in one file, with no item public that no consumer reaches, would serve any
library in the consumer interface. Whether `gates` and `mutate`, generic tools under
`goal@generic-tools-and-procedures-are-shipped`, are members of the rule is a widening of the head
that its words do not admit, so it goes to `skill@knowledge-architect-design`. A design-record auditor of slice 2 met it and dropped it as outside its axis;
the transcript review of the slice found the item with no outcome.

### Why it matters

A consumer of `gates` or `mutate` reads a public surface that no lint keeps to what the crate
means to offer, against `goal@generic-tools-and-procedures-are-shipped`, whose consumers use these
libraries directly; and a head that lists the facades leaves two crates of the consumer interface
unnamed, so a reader cannot tell whether they were weighed.

### What would close it

A decision under `skill@knowledge-architect-design`: the facade head widened to every library of
the consumer interface, with the lint and a facade built in `gates` and `mutate`; or the two crates
argued out of its rule in the head, with the reason.
