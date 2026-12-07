---
kind: question
---
# Whether the design skill's premortem trigger on the bounded path reads the project's consumer interface

## Summary

On the design skill's bounded path, the premortem runs when a later reversal of the decision would
touch one of four things, one of them "an interface other code or other people already consume".
Entry test 1 reads its own words, "an interface others consume", as the project's consumer
interface, so an interface between two internal Components earns no head by it. Whether the premortem trigger should read its
interface member the same way, so that such an interface no longer calls for a premortem, is open.

## Details

### What

- The trigger is in `skill@knowledge-architect-design@decision-authority`. The primer, which every
  design session holds, hosts the head-entry-tests fragment, which defines "an interface others consume" as the consumer
  interface for entry test 1; the trigger's wording, "other code or other people", is its own.
- `design@agent-skills@entry-test-1-reads-the-consumer-interface` argues that the reversal of an
  interface between two internal Components is a mechanical migration made in the same change,
  which no consumer adapts to. That argument is about entry test 1; the milestone of the consumer
  interface, whose deliberation gives it as its argument 17, keeps the design skill's contract test
  on "other Component" and decides nothing about the premortem trigger.
- A review repair of the slice "the rule in the installed text" of that milestone narrowed the
  trigger to the consumer interface, with a Workflow changelog entry. The decision-record reviews
  before the merge found that no thread of the plan decided it, that it relaxes when a procedure
  runs for every target project, and that it changed a statement of
  `design@agent-skills@bounded-path-records-in-the-commit-message` outside the design skill. The
  narrowing was reverted before the merge, and the trigger reads as it did before.

The question: does the premortem's interface member read the consumer interface, by the reason
entry test 1 reads it, or does a reversal of an interface between internal Components still call
for a premortem, the premortem judging the risk of a decision rather than what a consumer is
promised? It is decided under `skill@knowledge-architect-design`, against the trigger's reason,
depth proportionate to the cost of being wrong, which its `%%` line gives.

### Why it matters

Read as it stands, the trigger runs a premortem for a decision whose reversal is a migration inside
one change, which entry test 1 admits no head for, so two near-identical phrasings in one installed
text read two ways, a divergence that, if unintended, works against
`goal@agents-work-without-drift`. Narrowed without an
argument, it would drop a check for every target project with no ground in the record.

### What would close it

A decision under `skill@knowledge-architect-design` on the trigger's interface member: the design
skill's trigger and its `%%` line brought to it, with a Workflow changelog entry where the trigger
changes, or the trigger kept with its reason stated beside it.

### Leads

- `issue@agent-skills@the-bounded-path-s-reply-rule-and-its-premortem-kinds-are-not-argued`, on
  whether the four kinds are a closed set, which the same discussion may answer.
