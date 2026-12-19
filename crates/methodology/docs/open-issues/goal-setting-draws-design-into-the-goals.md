---
kind: design
---
# Drawing out the owner's intent lets argued design into a goal's wording

## Summary

The examples below concern the old installation. References in excerpts are paraphrased.
For exact wording see this filename in the former agent-skills issue register before migration.

skill “knowledge-architect-goal-setting / drawing-out-intent” refines the owner's words into a goal
and sends each draft to the goal reviewer, round after round, but no step asks which part of the
draft is the owner's intent and which part is a design argued from it. A draft that carries tests,
conditions and exceptions draws reviewer findings on each of them, every finding goes to the owner
as a question of intent, and the goal grows more specific at each round. The owner reported that a
discussion on drawing out intent had been considered and parked earlier, and asked for this entry
to hold it.

## Details

### What

The instance: the reword of `former goal only-what-a-developer-needs-is-written` and
`former goal design-is-recorded-with-its-arguments`, on the branch that added the record gate. The intent
was to stop recording what a developer does not need, on the argument that every statement
recorded costs each read, while the occasional reversal can derive a reason again itself.
The drafts carried, inside the goals, the whole test of the gate: that a developer will need the
statement, could not tell it by reading the files the work loads or requires, is likely to reverse
the choice, and could not tell why the rival loses; which rival, which files, how much effort, what
a commit message carries, and what a design not kept needs. Three draft-mode rounds of
agent “knowledge-architect-goal-reviewer” reported 9, then 13, then 6 findings, nearly all on those
details: 2 `blocks` in round 2, on the sense of "the nearest rival", and in round 3 a
`contradiction` between the two goals on when a design not kept is written. The owner ruled 5
questions on round 2's findings, was put 5 more on round 3's, and then judged that the goals had
grown too specific, most of what they bundled being argued design. The drafts were not committed.

The suspected mechanism, in one sentence: the goal standard asks a goal to state one direction
and to read one way, so a draft that states a mechanism draws a finding on every reading of that
mechanism, and no rule of the standard sends the mechanism out of the goal into a design head
before the rounds start.

Rule 1 and rule 2 of skill “knowledge-architect-goal-setting / goal-or-not” already say that a
statement that is no purpose, scope or ranking is design, and that a mechanism changed would leave
the project for the same purpose. Neither the drafter nor the reviewer applied them to the test of
the gate in this instance, since each part of the test passed rule 2's emptied-project reading.

### Why it matters

`former goal the-owner-decides` gives the owner the goals: each detail drawn into a goal is a question the
owner rules, which an argued head would settle on its argument. A goal that carries a test binds
outright, so a better argument cannot change the test without the owner, per primer “goals-bind”,
and every reviewer finding on it is a question of intent. The rounds of this instance spent the
owner's attention on questions of wording that a design discussion would have closed on their
arguments.

### What would close it

A design discussion, under skill “knowledge-architect-design”, on the drawing out of intent in
skill “knowledge-architect-goal-setting / drawing-out-intent”: a step that separates, in the owner's
words and in each draft, the outcome the owner intends from the means argued to reach it, and sends
the means to a design head that cites the goal; and whether the goal standard or the goal reviewer
needs a test that finds a mechanism inside a goal that rule 2 alone does not find. The entry closes
when that discussion's work lands.

### Re-entry point

The discussion the owner schedules on goal-setting; at the latest, the next goal-setting batch whose
draft-mode rounds reach a third round.
