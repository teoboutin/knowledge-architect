---
kind: design
---
# `registers.rs` is past one read

## Summary

`path@check@src/check/registers.rs` is more than a session reads whole in one pass: a Read of the
file was refused whole. The size signal for a split of `design@agent-skills@module-split-guidelines`
holds. No work has yet needed the split, so it is weighed again at the design or the planning of the
next work that changes the file's code, per `design@agent-skills@split-issue-reenters-at-planning`.

## Details

### What

- **Size.** A Read of the whole file was refused at 40,748 tokens, against a reader's limit of
  25,000, in the design discussion of the work that added the register `principle`. Most of the
  size is the inline tests: at the branch of that work, the code above `#[cfg(test)]` is 35,532 of 115,487
  bytes, a figure taken with `head` and `wc -c`, not from a Read (`not established` that the code
  part alone fits one read).
- **The signals against.** None counted: no work has counted the parts of the file that change
  apart, nor what every change reads together.

The instance: the work that added the register `principle` writes no code of the file but two places of its
tests: the `present` list of the fixture `all_of`, which gained the principles home, and the message
one test asserts, which names the principles home among those a location holds. Its plan weighed
the split and did not take it, and opened this entry, per `design@agent-skills@split-not-needed-is-an-issue`.

A later instance: the work that made a finding an enum of kinds, `design@knowledge-architect@a-finding-is-an-enum-of-kinds` converted the findings of the family `registers` into variants of `RegistersFinding`, and decided no split of the file, since a move beside the conversion of each site would hide it. Measured again after its conversion and the repairs of its review before the merge: a Read of all 3289 lines, with no size override, was refused at 46685 tokens, against a reader's limit of 25000, so the size signal still holds. The weighing passes to the next work that changes the file's code after it.

### Why it matters

A review that reads the file in parts judges code it has not read whole, which is the failure the
size signal names in `design@agent-skills@module-split-guidelines`.
`goal@projects-are-split-into-modular-units` asks for units with one purpose.

### What would close it

A split of the module planned and committed before the next work that changes its code, as
`skill@knowledge-architect-planning@cutting-steps-and-slices` says of a split, such as the tests
moved out; or that work's argued decision that no split pays.

### Suspected mechanism

Each assertion of a register home's shape was added to the one module of the family, with its tests
inline, and none weighed a split.

### Re-entry point

The design discussion or the planning of the next work that changes the code of
`path@check@src/check/registers.rs`.
