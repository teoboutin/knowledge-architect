---
kind: design
---
# Which review brief defects remain possible with generated assignments?

## Summary

Compare past violations with generated assignment contracts and remaining free-form task text.

The examples below concern the old installation. References in excerpts are paraphrased.
For exact wording see this filename in the former agent-skills issue register before migration.

skill “knowledge-architect-review / review-invariants” bounds what a review's brief may say and what
the session may do around a reviewer. Four workflow files of the intake of seventy-nine
retrospective files of 2026-11-26 to 2026-12-07 name a slip against it, caught before the merge; two
are no older than the last change of where it is delivered, so the instruction recurs under
`design@knowledge-architect@received-caught-slips-tallied`.

## Details

### What

The instruction, among others of the section: "A brief must not assert what the tree contains." The
section is delivered by the review skill, loaded before a review.

The instances, one per line of a received workflow file of the intake of seventy-nine retrospective
files of 2026-11-26 to 2026-12-07, as its stem and the version it names. The files no older than the
last change of where the instruction is delivered, the commit "[agent-skills, worktree-pool] A test
of the Cargo configuration runs in a worktree outside the main checkout, never in a slot", carry
what their line says:

- 2026-11-27-knowledge-architect-changelog-checks-slice-klarch-workflow, v0.10.0-401-gedf879ce
- 2026-12-01-ventus-pin-move-0-11-klarch-workflow, 0.11.0
- 2026-12-05-knowledge-architect-six-issue-fixes-klarch-workflow, v0.11.0-190-g2c3e6b7a: a brief
  allowed a code-shape reviewer to run `cargo x mutate`, which that agent's definition forbids; the
  agent followed its definition
- 2026-12-06-knowledge-architect-scout-units-klarch-workflow, v0.11.0-390-g65a3caa8: the copy of
  each slot's target directory into the briefs was corrupted; every reviewer caught it

The other lines are older than that commit, and count for nothing under
`design@knowledge-architect@received-caught-slips-tallied`; they are kept as the history of the
slip.

The suspected mechanism, in one sentence: the briefs are written by hand, one per axis, from details
the session copies into each, and the invariants are checked by the reviewer that receives a brief
rather than by the session that writes it.

Re-entry point: a design discussion under skill “knowledge-architect-design” on where the
instruction is delivered, raised by the intake that receives the next instance of this lapse, whose
repair the lapse rule of skill “knowledge-architect-agent-configuration / admission-standard” moves to
the instruction's delivery, or earlier on the owner's word.

Source: the answers on caught slips of the files above, routed here, in place of
`issue@methodology@caught-slips-are-tallied-by-instruction`, by the intake of seventy-nine
retrospective files of 2026-11-26 to 2026-12-07, per
decision “caught-slips-named-by-instruction”.

### Why it matters

A brief that misstates the tree or the reviewer's bounds costs every reviewer that receives it a
round, and can mislead a review into a wrong verdict, against `goal@coherence-across-contributions`.
Under the lapse rule of skill “knowledge-architect-agent-configuration / admission-standard”, a lapse
that recurs at one point of delivery is repaired by moving where the instruction is delivered, and
this recurrence is its evidence, which `goal@the-workflow-improves-through-real-use` asks to reach
this repository.

### What would close it

The discussion decides whether the details a brief copies, such as a slot's path or the agent's
allowed commands, are given by a command or a template rather than by hand, or rules that none is
worth its cost; the decision is recorded and this entry closes.
