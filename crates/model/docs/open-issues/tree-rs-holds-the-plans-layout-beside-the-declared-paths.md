---
kind: design
---
# `tree.rs` holds the plans layout beside the check of the declared paths, two parts that change apart

## Summary

`path@model@src/tree.rs`, phase 2, holds two parts that change apart: the plans layout's code and
`declarations`, the check of the paths the manifest declares. That is the second signal for a split
of `design@agent-skills@module-split-guidelines`. The signal against a split that its record names
bears on `declarations` alone, so it does not outweigh the signal. The works listed below as
instances weighed a split of the file and took none, each for the reason it states. It is
weighed again at the design or the planning of the next work that changes the file's code, per
`design@agent-skills@split-issue-reenters-at-planning`.

## Details

### What

- **Two parts that change apart.** The plans layout's code, `plan_home`, `plans_layout`,
  `children`, `headed`, `unheaded_plan`, `specs_layout` and `plan_directory`, changes with the
  layout of the plans directory. `declarations`, with `citation_free`, changes with what the
  manifest declares and the walk lists. `issue@model@the-plans-layout-is-read-in-three-units`
  records the first part as one of three readings of the layout; it records no split of this file.
- **The signal against.** `declarations` is one process over the declared paths, and the findings
  slice 1 of the milestone on per-crate changelogs added to it, a glob of `[walk.citation-free]` that
  matches no file and a path matched at both levels, are changes that process applies. It argues
  against dividing `declarations`, not against moving the plans layout out.
- **Size is no signal here.** The file's tests are a child module of their own,
  `path@model@src/tree/plans_tests.rs`, and a Read of each file with no size override returns it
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

### Why it matters

A review of a change to the plans layout reads `declarations` in the same file, and a change to
either shows in one file's diff beside the other, which is the failure the second signal of
`design@agent-skills@module-split-guidelines` names. `goal@projects-are-split-into-modular-units`
asks for units with one purpose.

### What would close it

The plans layout's code moved into a module of its own, planned and committed before the next work
that changes the file's code, as `skill@knowledge-architect-planning@cutting-steps-and-slices` says
of a split, keeping each item's reach as `design@agent-skills@split-reach-rule` says; or that work's
argued decision that no split pays. A closure of
`issue@model@the-plans-layout-is-read-in-three-units` that gathers the layout's reading into one
unit outside this file closes this entry with it.

### Suspected mechanism

Each check of phase 2 was added to the one module of the tree, and the plans layout grew there
beside the check of the declared paths.

### Re-entry point

The design discussion or the planning of the next work that changes the code of
`path@model@src/tree.rs`.
