---
kind: design
---
# `checks_over_mocks.rs`, the tests of the checks over the mock projects, is past one read

## Summary

`path@testing@tests/checks_over_mocks.rs` holds the tests that run the checks in process over the
mock projects, with the table `PLANTED` of the findings of `planted`. A session cannot read it
whole in one pass. The size signal for a split of `design@agent-skills@module-split-guidelines`
holds, and no signal against a split holds over the whole file. It is weighed again at the design
or the planning of the next work that changes the file's code, per
`design@agent-skills@split-issue-reenters-at-planning`.

## Details

### What

- **Size.** A Read of every line, limit 2100, with no size override, was refused: "File content
  (28052 tokens) exceeds maximum allowed tokens (25000)", measured on the branch that made a
  finding an enum of kinds, at its head before its merge. `wc -c` gave 85438 bytes there, and the
  file held 29 tests, counted by `grep -c '^ *#\[test\]' crates/testing/tests/checks_over_mocks.rs`.
- **How it got there.** The code-shape reviewer of that branch's review before the merge measured
  54544 bytes at the branch's base and found most of the growth in the conversion of `PLANTED` and
  of the tests to finding variants, which that branch wrote.
- **The signals against.** `PLANTED` is one large item, which a move does not divide; the file
  also holds independent groups of tests, so the signal does not cover the whole file.

The instance: the branch above made no split, since its work was the conversion of every finding,
and a move beside it would hide the conversion's edits in the diff.

### Why it matters

A review of a change to these tests reads in parts a file it cannot read whole, which
`design@agent-skills@module-split-guidelines` names as the failure a split prevents.

### What would close it

A split of the file by the mock or the family its tests are about, planned and committed before
the next work that changes the file's code, as `skill@knowledge-architect-planning@cutting-steps-and-slices`
says of a split; or that work's argued decision that no split pays.

### Suspected mechanism

Each work that adds a check adds its rows and its tests to the one file, and none weighed a split.

### Re-entry point

The design discussion or the planning of the next work that changes the code of
`path@testing@tests/checks_over_mocks.rs`.
