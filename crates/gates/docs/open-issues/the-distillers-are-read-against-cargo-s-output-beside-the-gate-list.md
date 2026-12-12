---
kind: design
---
# The distillers of the gates' output are read against cargo's and libtest's output formats, in the module that holds the gate list

## Summary

`path@gates@src/gates.rs` holds the recommended list, `rust_project`, the run, and the distillers
that cut a failing gate's output into its extract: `extract`, `is_progress`, `without_progress`,
`distill_test`, `slow_tests` and `ancestry_hint`, with their tests. The distillers are read against
the output formats of cargo and libtest, a reference nothing else of the module rests on, which is
a signal for a split of `skill@knowledge-architect-development@discriminating-tests`'s module
guidelines. No split is decided.

## Details

### What

The instances, found by the code-split scout dispatched for the work that built the gates' merge mode,
`design@gates@merge-checks-behind-one-flag`:

- the comment above `is_progress` reads cargo's convention of a status verb right-aligned in a
  12-column field;
- `distill_test` reads libtest's `failures:` blocks;
- the test constant `NO_FAIL_FAST_SUITE` holds the output of `cargo test --no-fail-fast` taken with
  cargo 1.98.0;
- the two parts changed apart on the main branch: the commit "A progress line is one whose verb
  cargo right-aligned in its 12-column field" changed `is_progress` and its tests alone, while the
  commits "The doc gate denies through `CARGO_ENCODED_RUSTDOCFLAGS`" and "The test gate passes
  `--no-fail-fast`" changed only the list in `rust_project`.

The signals against the split: a change of a gate's command can change the output its distiller
reads, as the commit adding `--no-fail-fast` to the test gate was followed by a change of
`distill_test` for the output that flag produces, so a cut between the list and the distillers is
crossed by such a change; and `rust_project` is one item large by itself, which moving code does not
divide. `path@gates@src/cross.rs` was cut out on the same kind of ground, the behaviour of the `cc`
crate and clippy for a target the machine cannot link.

Suspected mechanism: the distillers grew in the module of the run that calls them, while each
reads a format another tool owns.

Re-entry point: the design or the planning of the next work that changes the distillers.

### Why it matters

A review of a change to the list reads the distillers' code, and a review of a distiller reads the
list, each outside its subject, which the module guidelines of the development skill name as the
failure a split prevents.

### What would close it

A design decision at that re-entry point: a module of the distillers' own, planned as a move before
the work, or the argument that the signals against the split prevail, written as the module's
comment.
