---
kind: question
---
# `tree.rs` holds the layout of docs/work/ beside the check of the declared paths, two parts that change apart

The checks of the layout of docs/work/ and of declared paths in `path@model@src/tree.rs`
can change independently. Would separating them make the next change
easier to understand and verify?

## Context

- **Two parts that change apart.** The functions `work_layout` and
  `document_directory` judge the working documents. The functions `declarations`
  and `citation_free` check paths and patterns from the manifest.
  Sharing their discovery under `design@model@plan-model-first-class`
  leaves the question of module boundaries open.
- **The signal against.** `declarations` is one process over the declared paths, and the findings
  slice 1 of the milestone on per-crate changelogs added to it, a glob of `[walk.citation-free]` that
  matches no file and a path matched at both levels, are changes that process applies. It argues
  against dividing `declarations`, not against moving the layout of docs/work/ out.
- **Size is no signal here.** The file's tests are a child module of their own,
  `path@model@src/tree/tests.rs`, and a Read of each file with no size override returns it
  whole, measured on the branch that moved them, tree.rs at 1106 lines.

The instances:

- slice 1 of that milestone added the two findings above to `declarations`, and its design audit
  decided no split;
- the work that added the register `principle` made `foreign_root_homes` name the skill of its
  repair per register, and its plan weighed the split and did not take it;
- the work that made a finding an enum of kinds,
  `design@knowledge-architect@a-finding-is-an-enum-of-kinds`, converted the findings of phase 2,
  and decided no split, since a move beside the conversion of each site would hide it;
- the branch that moved the tests of four modules past one read into child modules moved this
  file's tests, and weighed this signal without carrying a split of code, which was not its work.

## Why it matters

A review of a change to the layout of docs/work/ reads `declarations` in the same file, and a change to
either shows in one file's diff beside the other, which is the failure the second signal of
development guidance names. `design@methodology@component-cut-grounds`
asks for units with one purpose.

## Lead

Before the next change to these checks, trace which facts and helpers
each needs. Would a separate module for that layout clarify what
each part can assume, or make the shared inputs harder to follow?
See `design@methodology@module-split-guidelines`.

## Suspected mechanism

Each check of phase 2 was added to the one module of the tree, and the layout of the plans directory grew there
beside the check of the declared paths.

## Re-entry point

The design discussion or the planning of the next work that changes the code of
`path@model@src/tree.rs`.
