---
kind: design
---
# A caught slip is still reported under a finding's id, in a workflow file whose version ships the slip rule

## Summary

The move to activity guidance asks who caught the slip. Keep the one
observed instance below. A catcher belongs on the answer line and gives
no reason for a separate numbered finding. Keep the existing observation
period and reconsider on another instance.

The examples below concern the old installation. References in excerpts are paraphrased.
For exact wording see this filename in the former agent-skills issue register before migration.

decision “caught-slip-is-no-finding” makes a slip caught before the merge no finding, and
decision “caught-slips-named-by-instruction” names each such slip in one line under the
standing question on caught slips, and nowhere else. A workflow file of the intake of seventy-nine
retrospective files of 2026-11-26 to 2026-12-07, whose version ships that rule, still reports its
caught slips under a finding's id, so the tripwire that guarded
decision “caught-slip-is-no-finding” against that case fired, and this entry replaces it.

## Details

### What

The rule entered in the commit "[agent-skills] A slip caught before the merge is no finding of a
retrospective, and a one-line answer naming its instruction replaces the question on the primer";
the instance's version is later.

- The instance: W2 of 2026-12-07-knowledge-architect-feature-worktree-entry-by-cd-klarch-workflow,
  v0.11.0-385-gb10326fb, a section with an id under its findings, titled "Caught slips of this
  session; an observation, not a finding". It notes that the rule caught most often was the claim
  check, six claims wider than their measurement, "recorded because the count may matter to a later
  finding", proposes nothing, and lists the slips under the standing question as the rule asks.

The suspected mechanism, in one sentence: the standing question names each slip in one line and
gives no place to an observation across the slips, such as a count by instruction, so the session
wrote one as a finding while labelling it none.

Re-entry point: the intake of a retrospective workflow file under `path@agent-config@intake.md`,
where a second instance joins this entry; and the decision on a proposal to reword the standing
question on caught slips, which `issue@methodology@caught-slips-are-tallied-by-instruction` names
as its trigger.

### Why it matters

A section with an id is read by the intake as a finding: it is analysed, given an outcome and
recorded, which is the reading volume the slip rule exists to remove, and the count it carries is
the tally's work, done in `issue@methodology@caught-slips-are-tallied-by-instruction`.
`goal@the-workflow-improves-through-real-use` asks what real use shows wrong in the workflow to
reach this repository, and a slip reported twice reaches it at the cost of the intake's reading.

### What would close it

A second instance makes the delivery of the slip rule a design question, decided under
design guidance: the standing question gives an observation across the slips a
place of its own, or the retrospective's read-back refuses a finding on caught slips; or three
commits on the main branch that add an analysis under
`path@knowledge-architect@docs/retrospective-reports/` of a workflow file whose version ships the
slip rule, counted from the commit that opens this entry, pass with no second instance, which closes
it as a single slip.
