---
kind: question
---
# An issue on a split of code that bounded work changes is met at its re-entry point and weighed by no work

## Summary

Test split issue re-entry against bounded design now that split scouting and trigger checks are separate.

The examples below concern the old installation. References in excerpts are paraphrased.
For exact wording see this filename in the former agent-skills issue register before migration.

An issue on a split of code re-enters at "the design or the planning of the next work that changes
that code", per decision “split-issue-reenters-at-planning”. Bounded work is designed: its
record search reads such an issue and grades it `trigger-met`. The design skill then keeps it open,
since "the bounded path does not owe the split". The re-entry point is met and nothing weighs the
split, so while bounded work alone changes that code, the issue stays as it is. Should bounded work
whose search grades a split issue `trigger-met` weigh it, or should the issue's re-entry point name
an occasion that owes the weighing?

## Details

### What

The instance: the branch that gave the refusal of a `path` reference at a plan a relative-link
clause, bounded work, changed the code of `path@model@src/resolver.rs` and
`path@check@src/check/references.rs`. Its record search graded
`issue@model@resolver-rs-is-past-one-read` and the size issue for the reference checks
`trigger-met`, and the branch kept both open, as the bounded path of
skill “knowledge-architect-design” says. Its standing-state reviewer reported that each issue's
re-entry point had fired with no work weighing the split, and that the trigger test of
skill “knowledge-architect-issue-tracking / trigger-test” fails on it: the occasion it names, bounded
work, does not include the work it names.

A second instance: the branch of the release's quick fixes, bounded work, changed the code of
`path@query@src/worklist/tests.rs`, whose split `issue@query@worklist-tests-rs-is-past-one-read`
records, adding a field to a test helper and a test of `render`; its standing-state reviewer
reported the re-entry point met with no work weighing the split, and the branch kept the issue open.

A third instance: the branch that let an issue entry end with `## Supplement`, bounded work, changed
the code of `path@query@src/worklist/tests.rs`, `path@testing@tests/binary.rs` and
`path@testing@tests/checks_over_mocks.rs`; its record search graded
`issue@query@worklist-tests-rs-is-past-one-read`, `issue@testing@binary-rs-is-past-one-read` and
`issue@testing@checks-over-mocks-rs-is-past-one-read` `trigger-met`, and the branch kept the three
open.

The head's second premise reads: "the code a split issue names is changed, while the issue is open,
by a work that is designed or planned; were it changed only by works that go through neither, the
issue would sit untouched, and this head would be argued again". Bounded work goes through the
design skill and still does not weigh the split, so the premise holds by its words and fails by its
purpose. Not established: how often only bounded work changes the code a split issue names.

### Why it matters

A split issue whose code only bounded work changes sits untouched, which is the case the head's
second premise names as reopening it, and its re-entry point fires at each such work as a
`trigger-met` verdict that the work declines, which costs each search a read and decides nothing.

### What would close it

A ruling under skill “knowledge-architect-design” on one of two shapes: the re-entry point of a split
issue names the full-path design or planning of the next work that changes that code, and the
bounded path's search does not grade it `trigger-met`; or the bounded path weighs a split issue its
search grades `trigger-met`, in a change of its own, with decision “split-issue-reenters-at-planning”
argued again either way.
