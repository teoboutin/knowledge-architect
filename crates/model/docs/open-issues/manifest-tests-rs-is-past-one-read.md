---
kind: design
---
# `manifest/tests.rs` is past one read

## Summary

`path@model@src/manifest/tests.rs` is more than a session reads whole in one pass: a Read of every
line was refused. The size signal for a split of `design@agent-skills@module-split-guidelines`
holds. The branch that met it wrote only a few tests there and did not split code it does not write,
as `skill@knowledge-architect-development` says, so it is weighed at the design or the planning of
the next work that changes the file's code, per `design@agent-skills@split-issue-reenters-at-planning`.

## Details

### What

- **Size.** A Read of every line, with no size override, was refused by the code-shape reviewer of
  the review before the merge of the branch whose first commit is "[model] `[changelog]` values the
  preamble writes refuse a line break": at 29023 tokens on the main branch before that branch, and
  at 30515 tokens after its first round, against a reader's limit of 25000. So the signal held
  before the branch.
- **The signals against.** None of the three holds, by that reviewer's reading: the file is a list
  of independent `#[test]` functions, no single item is large, and child modules of
  `manifest::tests` keep every reach.
- That branch placed its later tests of the key spelling in `path@model@src/manifest/toml_key.rs`
  rather than here, for the same signal.

A later instance: the work that made a finding an enum of kinds, `design@knowledge-architect@a-finding-is-an-enum-of-kinds` converted the assertions of its tests from a finding's text to its variant, and decided no split of the file, since a move beside the conversion of each site would hide it. Measured again after its conversion: a Read of all 2070 lines, with no size override, was refused at 31919 tokens, against a reader's limit of 25000, so the size signal still holds. The weighing passes to the next work that changes the file's code after it.

### Why it matters

A review that reads the file in parts judges code it has not read whole, which is the failure the
size signal names in `design@agent-skills@module-split-guidelines`.
`goal@projects-are-split-into-modular-units` asks for units with one purpose.

### What would close it

A split of the tests into child modules of `manifest::tests`, planned and committed before the next
work that changes the file's code, as `skill@knowledge-architect-planning@cutting-steps-and-slices`
says of a split; or that work's argued decision that no split pays.

### Re-entry point

The design discussion or the planning of the next work that changes the code of
`path@model@src/manifest/tests.rs`.
