---
kind: design
---
# `worklist/tests.rs`, the unit tests of `worklist`, is past one read

## Summary

`path@query@src/worklist/tests.rs` holds the unit tests of every part of `worklist`: the work
file and its notices, the selection, the verdict lines of `judge`, the reports and the outputs, and
the title listing. A session cannot read it whole in one pass, the size signal for a split of
`design@agent-skills@module-split-guidelines`, and no signal against a split was found. It is
weighed at the design or the planning of the next work that changes the file's code, per
`design@agent-skills@split-issue-reenters-at-planning`.

## Details

### What

- **Size.** A Read of the whole file, lines 1 to 1812, was refused with "File content (32582
  tokens) exceeds maximum allowed tokens (25000)", measured by the code-shape reviewer of the
  branch that made the title listing prefer a labelled re-entry paragraph, at that branch's commit
  "[query] The title listing reads an issue's labelled re-entry paragraph first, and drops its label
  in every spelling". On the main branch before it, the file held 77281 bytes, `wc -c`, already
  above that limit by the reviewer's measure.
- **The parts**, by the order of the file: the work file and its notices; the selection over
  `small_graph`; the verdict lines of `judge`; the reports and the outputs; the title listing over
  `titled_graph`.
- **Signals against a split.** None shown: the shared helpers, `table_of` among them, stay
  reachable from child modules of the test module, since a child module keeps every reach.

Instance: that branch added tests of the title listing to the file and weighed no split, since a
split moves code the change does not write, which is a step before the work, per
`skill@knowledge-architect-development`.

### Why it matters

A review of a change to the tests of one part of `worklist` reads in parts a file it cannot read
whole, which `design@agent-skills@module-split-guidelines` names as the failure a split prevents.

### What would close it

A split of the file into child modules of the test module, one per part of `worklist`, planned and
committed before a piece of work that changes the file's code; or that work's argued decision that
no split pays.

### Suspected mechanism

Each work that tests a part of `worklist` appends its tests to the one file.

### Re-entry point

The design discussion or the planning of the next work that changes the code of
`path@query@src/worklist/tests.rs`.
