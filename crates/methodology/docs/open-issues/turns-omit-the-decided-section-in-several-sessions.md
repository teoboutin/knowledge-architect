---
kind: design
---
# Turns omit the "Decided" section, or misstate what the owner was told, in several sessions

## Summary

Session still requires Decided.

The examples below concern the old installation. References in excerpts are paraphrased.
For exact wording see this filename in the former agent-skills issue register before migration.

primer “decided-section” asks a turn in which the session decided something the owner could have
decided to end with a "Decided" section. Five workflow files of the intake of seventy-nine
retrospective files of 2026-11-26 to 2026-12-07 name a slip against it, caught before the merge; all
five are no older than the last change of where it is delivered, so the instruction recurs under
`design@knowledge-architect@received-caught-slips-tallied`.

## Details

### What

The instruction: "A turn in which the session decided something the owner could have decided ends
with a section titled "Decided"", and a subagent's decisions are carried into the dispatching
session's section. The section is delivered by the primer, read at the session's start.

The instances, one per line of a received workflow file of the intake of seventy-nine retrospective
files of 2026-11-26 to 2026-12-07, as its stem and the version it names. The files no older than the
last change of where the instruction is delivered, the commit "[agent-skills] A decision that turns
on a reading of a goal is reported with the reading it took", carry what their line says:

- 2026-11-29-knowledge-architect-per-crate-changelogs-conversion-klarch-workflow,
  v0.10.0-444-g08c2804c: the session's turns carried no "Decided" section until its last report,
  while it closed threads and dropped premortem causes; the transcript reviewer caught it
- 2026-12-01-knowledge-architect-version-lockstep-kept-klarch-workflow, v0.10.0-536-gdeac2f29: a
  goal's ask stated as a fact about every project; two reviewers caught it
- 2026-12-04-ventus-shared-service-rescope-klarch-workflow, 0.11.0: one turn relayed a repairer's
  decisions without a "Decided" section
- 2026-12-05-knowledge-architect-split-reach-rule-klarch-workflow, v0.11.0-169-gd97939b3: a repair
  commit said the owner was told of a change made after approval when the owner had not been, and a
  second change was not reported; the transcript review caught it
- 2026-12-06-knowledge-architect-review-rounds-milestone-klarch-workflow, v0.11.0-316-g69d42514: no
  "Decided" section in the turns of the second slice until the report before its merge; the
  transcript reviewer caught it

The other lines are older than that commit, and count for nothing under
`design@knowledge-architect@received-caught-slips-tallied`; they are kept as the history of the
slip.

The suspected mechanism, in one sentence: the rule is read at the session's start and needed at the
end of each turn of a long session, where only the transcript reviewer, after the work, reads the
turns against it.

Re-entry point: a design discussion under skill “knowledge-architect-design” on where the
instruction is delivered, raised by the intake that receives the next instance of this lapse, whose
repair the lapse rule of skill “knowledge-architect-agent-configuration / admission-standard” moves to
the instruction's delivery, or earlier on the owner's word.

Source: the answers on caught slips of the files above, routed here, in place of
`issue@methodology@caught-slips-are-tallied-by-instruction`, by the intake of seventy-nine
retrospective files of 2026-11-26 to 2026-12-07, per
decision “caught-slips-named-by-instruction”.

### Why it matters

A decision the owner is not told of is a decision the owner cannot overrule before the merge,
against `goal@the-owner-decides`. Under the lapse rule of
skill “knowledge-architect-agent-configuration / admission-standard”, a lapse that recurs at one point
of delivery is repaired by moving where the instruction is delivered, and this recurrence is its
evidence, which `goal@the-workflow-improves-through-real-use` asks to reach this repository.

### What would close it

The discussion decides a delivery at the end of a turn, or rules that the transcript review is the
delivery and none is worth its cost; the decision is recorded and this entry closes.
