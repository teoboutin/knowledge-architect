---
kind: design
---
# `graph.rs` of `query` is past one read

## Summary

`path@query@src/graph.rs` is larger than a session can read whole in one pass, so a review of a change to
it reads in parts a file it cannot read whole. The size signal for a split holds; no signal against
it was found. It is weighed again at the design or the planning of the next work that changes the
file's code, per `design@agent-skills@split-issue-reenters-at-planning`.

## Details

### What

- **Size.** On 2026-12-14, a code-shape reviewer's read of the whole file, at the head the first review
  of the branch of the release's quick fixes read, was refused with "File content (26133 tokens) exceeds maximum allowed tokens (25000)".
  The file held 1567 lines and 68794 bytes there.
- **A possible cut.** Its test module, from its `mod tests` to the end of the file, moved to a child
  module file, which keeps every reach, since a child module sees its parent's private items.
- **The signals against.** None found by that reviewer.

### Why it matters

A review of a change to this file reads in parts a file it cannot read whole, the failure
`design@agent-skills@module-split-guidelines` names for a split to prevent.

### What would close it

A split of the file, planned and committed before a piece of work that changes its code, or that
work's argued decision that no split pays.

### Suspected mechanism

Each work that adds a function or a test to the module appends it to the one file.

### Re-entry point

The design discussion or the planning of the next work that changes the code of
`path@query@src/graph.rs`.
