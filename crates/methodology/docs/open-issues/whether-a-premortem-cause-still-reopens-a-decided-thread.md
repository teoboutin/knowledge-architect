---
kind: question
---
# Whether a premortem cause still reopens a decided thread, which is why the premortem runs before convergence

## Summary

The examples below concern the old installation. References in excerpts are paraphrased.
For exact wording see this filename in the former agent-skills issue register before migration.

The design skill runs the premortem before a discussion converges, and on the bounded path before
anything of the decision is committed, on the ground that a cause can surface a material finding
that reopens a decided thread. The owner reported thinking that a premortem cause no longer
reopens a thread at all, and that it did when the design skill was less thorough. Not established:
no measurement over recent design discussions was taken.

## Details

### What

The ground, in the `%%` comment of the design skill's section
skill “knowledge-architect-design / bounded-work”: "a premortem can surface a material finding that
reopens a thread, and work committed before it would then be undone". Step 7 of
skill “knowledge-architect-design / discussion-loop” states the same case: "it is possible for a new
MATERIAL finding to surface against a decided thread", after which convergence cannot hold.

The owner's report, attributed: a premortem cause reopened threads when the design skill was less
thorough, and the owner thinks it no longer does.

The question: since the design skill reached its present thoroughness, has any premortem's cause
reopened a decided thread? The reading that answers it: the premortem of each plan document's
deliberation, in the deleted plan documents that `git log --diff-filter=D --name-only -- docs/plans/`
lists, and of each bounded path's commit message, over a period the reader names, each read for a
thread its premortem reopened.

### Why it matters

Where no cause reopens a thread, the premortem's place before convergence costs each design
discussion a step that changes no decision, and its causes could be named where their outcomes are
ruled, at the end of the work, which decision “tripwire-admission-test” already places
there. Where causes still reopen threads, the place stands, and this entry closes with the count.

### What would close it

The reading above, its count and its period recorded here or in the design discussion it opens:
none reopened, which sends the premortem's place to skill “knowledge-architect-design”; or some did,
which closes this entry with the instances.
