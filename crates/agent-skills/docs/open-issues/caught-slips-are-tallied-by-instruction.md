---
kind: deferred
---
# The slips that reviews, checks and sessions catch before the merge are tallied by instruction until one recurs

## Summary

A slip caught before the merge is no finding of a retrospective: the retrospective names each such
slip in one line of its answer on caught slips, which names the instruction alone, per
`design@agent-skills@caught-slips-named-by-instruction`. This entry holds the rows of the installed
instructions, one per line of a received workflow file, until an instruction's rows show it
recurs; the intake then moves them to an issue on that instruction's delivery.

## Details

### What

The rows reach this repository in the answers of received workflow files, and
`skill@klarch-retrospective-intake@received-analysis` says how a row arrives and how it leaves:

- each line of an answer on caught slips, verified against its file, is added as a row here, with
  the received file's stem and the version of knowledge-architect its file names, in the commit that
  writes the analysis; the row names the instruction by its reference where this tree holds that
  section, and in words otherwise;
- a line on an instruction whose delivery an issue already records, or whose act an issue collects
  instances of, goes to that issue as an instance, and not here;
- an instruction whose rows come from two received workflow files or more, each no older than the
  last change of where that instruction is delivered, recurs under the lapse rule of
  `skill@knowledge-architect-agent-configuration@admission-standard`: the intake opens an issue of
  kind `design` on the instruction's delivery and moves its rows there, in the same commit.

The rows, one bullet per instruction, its rows as bullets under it:

No row yet.

### Why it matters

Until an instruction recurs, its rows here are the only record of its caught slips, which the
retrospective no longer reports as findings. The recurrence of a lapse at one point of delivery is
the evidence the lapse rule reads to move an instruction's delivery, and the evidence
`goal@the-workflow-improves-through-real-use` asks to reach this repository, so that what real use
shows wrong in the workflow changes it. `design@agent-skills@caught-slips-named-by-instruction`
watches the delivery of those instructions through these rows.

### Trigger

The decision on a proposal to remove or reword the standing question on caught slips, or to change
when an instruction counts as recurring. The discussion that decides it reads the rows, and this
entry closes with the question, or is rewritten with the rule.
