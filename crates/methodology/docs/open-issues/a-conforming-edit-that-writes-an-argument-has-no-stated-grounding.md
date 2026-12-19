---
kind: design
---
# A conforming edit that writes a new argument has no grounding an agent carrying it can run

## Summary

Decide when a new argument during execution reuses the audited search and when it needs new grounding.

The examples below concern the old installation. References in excerpts are paraphrased.
For exact wording see this filename in the former agent-skills issue register before migration.

The conforming step of skill “knowledge-architect-planning / cutting-steps-and-slices” sends an edit
that writes a new argument into a head to skill “knowledge-architect-design”, whose loop starts with
a record search. The slice's design audit has run a search over the same heads moments before. In
one slice, the agents carrying two such edits held no Workflow tool, ran no new search, and argued
the audit's search as their grounding, each flagging it as a departure.

## Details

### What

The texts, in file “fragments/plan-splits-and-heads.md”, which
skill “knowledge-architect-planning / cutting-steps-and-slices” and
skill “knowledge-architect-plan-execution / splits-and-heads” host: "An edit that must write what
the head's argument does not hold, a missing argument, the constraint it takes from a goal, or a
member or a citation its argument does not cover, is a decision: it goes to
skill “knowledge-architect-design”, and the step waits for it." The design skill runs its search at
loop step 1 "for a design question and for bounded work alike", per
decision “record-searched-before-the-work”, which also runs a second search "for a thread
that opens on a subject the first work did not cover" and says "No verdict of the first search
stands for the second". The steps of the record search, which the design skill hosts, send a
session that cannot run the workflow, "inside an agent, which holds no `Workflow` tool", to dispatch
its searchers by hand.

The instance: the conversion slice of the per-crate changelogs in this repository, 2026-11-29, W1 of
2026-11-29-knowledge-architect-per-crate-changelogs-conversion-klarch-workflow. Two conforming edits
wrote a new argument; the agents carrying them ran no new search and argued in the commit message
that the slice's design audit had already searched those heads. Later review repairs did the same,
each agent flagging it as a departure. Not established: whether those agents held a tool to dispatch
the search's steps by hand, and whether the audit's search, graded against the slice's `README.md`
files, gave each bearing entry a verdict against the argument the edits added.

The suspected mechanism, in one sentence: the conforming step sends the edit to a path whose first
step an agent dispatched to carry the step may not be able to run, and whose head says a first
search's verdicts do not stand for a new subject.

The shapes:

- the file's proposal, one sentence in the conforming step: the design audit's search is the
  grounding of such an edit, unless the edit writes into a subject the audit did not search; it
  narrows decision “record-searched-before-the-work”, whose reason, "an entry that bears
  only on the new subject may stand `unrelated` there", covers an argument the audit's work did not
  hold;
- a new search per such edit, run by the session, which holds the tool, the edit carried by the
  session or handed to an agent after the search;
- no change, the departure each agent flagged left to the review.

Re-entry point: the next slice whose conforming step writes a new argument, or the owner's word, for
a design discussion under skill “knowledge-architect-design”.

### Why it matters

A head's new argument is written either with no search of its own or against a text that sends the
carrying agent to a step it cannot run, and each agent reports a departure the reviews must judge,
against `goal@coherence-across-contributions`. It strains
decision “record-searched-before-the-work”.

### What would close it

A discussion under skill “knowledge-architect-design” that picks a shape above, recorded in
decision “record-searched-before-the-work” where it changes it, and the conforming step
worded so that the grounding of such an edit has one reading.
