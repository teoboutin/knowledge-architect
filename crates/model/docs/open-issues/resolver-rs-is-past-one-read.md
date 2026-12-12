---
kind: design
---
# `resolver.rs` is past one read

## Summary

`path@model@src/resolver.rs` is more than a session reads whole in one pass: a Read with no range
returns it cut short. The size signal for a split of `design@agent-skills@module-split-guidelines`
holds. The work that last wrote into it, the pass that documented every public item the
documentation lints name, wrote only documentation and weighed no split, so the split is weighed at
the design or the planning of the next work that changes the file's code, per
`design@agent-skills@split-issue-reenters-at-planning`.

## Details

### What

- **Size.** A Read of the file with no range returned lines 1 to 1394 of 2687, with the message
  "showing lines 1-1394 of 2687 total (40936 tokens, cap 25000)", measured after that documentation
  pass, on the branch that added the doc gate.
- **The signals against.** One item large by itself: `enum Cause`, which moving code does not
  divide, and whose variant, arm and words a new refusal adds at once, per
  `design@model@resolver-outcome` and `design@model@cause-words-in-the-resolver`. Not established:
  whether moving the tests out of the file alone brings it within one read.

The instance: the commit "[model] Every public item the documentation lints name is documented"
added doc comments to the file and changed no code of it. The documentation added falls mostly
inside `enum Cause`: its fields and variants. The plan of that branch decided no split in that work,
since it changed no code of the file but its documentation, and that growth falls inside one item
that no move of code divides; and an issue for each file of the pass past one read.

A later instance: the commit "[model] A plan document's directory holds its transcripts and its
search files numbered, one per design discussion and per design audit" changed the file's code,
and its branch weighed the size signal against no signal against a split: that work, built before
its spec, took in correctness changes only, over taking in a split, which no goal ranks: the owner's
ranking. The weighing passes to the next work that changes the file's code after it.

A later instance: the work that had the gates run on Windows and macOS changed the file's code, the calls that print a path. It
weighed a split and made none, since nearly every edit replaces one call at one site and a move beside such
edits would hide them, which the commit "[model, check, query, create, xtask] A project-relative path is
printed with slashes on every system, by one function of the model" argues. The weighing passes to the next
work that changes the file's code after it.

### Why it matters

A review of a change to the file reads in parts a file it cannot read whole, which
`design@agent-skills@module-split-guidelines` names as the failure a split prevents.

### What would close it

A split of the module planned and committed before the next work that changes its code, as
`skill@knowledge-architect-planning@cutting-steps-and-slices` says of a split; or that work's argued
decision that no split pays, weighing the size signal against the signals against a split.

### Suspected mechanism

Each new refusal adds a variant of `enum Cause`, its arm and its words to the one module, and the
works that added them weighed no split.

### Re-entry point

The design discussion or the planning of the next work that changes the code of
`path@model@src/resolver.rs`.
