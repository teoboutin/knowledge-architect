---
kind: question
---
# Which review brief defects remain possible with generated assignments?

When the dispatcher supplies locations automatically, copying errors in
a hand-written path may disappear. A mistaken premise in the task text
can still steer a reader away from the important case. Compare what
a reviewer actually receives with the evidence they can inspect.

The examples below concern the old installation. References in excerpts
are paraphrased. For exact wording find this filename in the former
agent-skills issue register before migration. The reports explain
why people looked into this question. They cannot establish that the
problem persists or that moving the instruction would solve it.
See `design@knowledge@interpreting-reports`.

## Historical observations and hypotheses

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

Other reports predate that change in delivery.

The suspected mechanism, in one sentence: the briefs are written by hand, one per axis, from details
the session copies into each, and the invariants are checked by the reviewer that receives a brief
rather than by the session that writes it.

The observations come from the intake of 79 retrospective reports
covering 2026-11-26 to 2026-12-07.
