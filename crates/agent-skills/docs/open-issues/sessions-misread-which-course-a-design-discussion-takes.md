---
kind: design
---
# Sessions misread when a spec on the full path merges apart from its work

## Summary

On the full path with one spec and one branch, a session merged the spec alone before building its
work. The installed text that decides it is the merge rule of
`skill@knowledge-architect-planning@plan-reviews`. The owner asked that the rule be discussed again
and clarified; the leads below are input to that discussion, not its conclusions. The misreadings of
which path a design discussion takes, which this entry also recorded, are answered by the bounded
path, chosen by the test on the scope of the change,
`design@agent-skills@bounded-path-in-design` and
`design@agent-skills@bounded-path-records-in-the-commit-message`.

## Details

### What

**Instances seen.**

1. **A spec merged alone on the full path with one branch**, on the owner's report: the session's
   next act after writing the spec was to merge it alone, as a milestone document is, instead of
   building its work on the same branch. Not established: whether that work's first commit changed
   what the per-commit gate checks, in which case the planning skill's rule did require the spec to
   merge first.
2. **A spec written after its work, on the owner's direction, in this repository.** After the
   session of the discussion that made a plan document keep one transcript per discussion took the
   in-change path, since rejected, for work nobody had started, the owner directed that the spec be written,
   reviewed, and the implementation reviewed against it. The plan reviews then read a document whose
   work existed, and the cold implementer's completeness findings had nothing to change. No
   installed text covers a spec written after its work, per W3 of the retrospective file
   `2026-11-16-knowledge-architect-committed-transcripts-klarch-workflow`.

**Leads in the text:**

- `skill@knowledge-architect-planning@plan-reviews` says a plan document "may be merged on its own,
  whatever the time of its work", and must be merged before its work where that work's first commit
  changes what the per-commit gate checks. The default for a spec built at once, on its work's
  branch, is stated only in the section on the work of a spec, which does not say the spec stays on
  the branch. The rule would have applied to the branch of instance 2: its first commit changes what
  the per-commit gate checks, since the checker then refuses a `transcript.txt` it accepted before,
  so on the full path its spec would have had to merge alone, before its work.
- `skill@knowledge-architect-planning@spec-or-milestone` defines a spec as "the plan document of
  work done in one branch and one PR", while a milestone document merges alone, so "merge the plan
  first" reads as the milestone's rule applied to a spec.

### Why it matters

A spec merged alone sends its work to a later branch and a later session, which needs a design audit
the work did not need. It strains `design@agent-skills@design-hands-off-to-planning`, and threatens
`goal@agents-get-a-complete-workflow`, since a session that cannot tell which procedure applies
follows the wrong one.

### What would close it

A design discussion on when a spec merges apart from its work, which the owner asked to hold, the
rule stated where a session chooses. It closes when that discussion's change lands, or when the
discussion finds the text clear and names what else produced the instances.

### Re-entry point

That discussion, when the owner opens it; and any change to the merge rule of
`skill@knowledge-architect-planning@plan-reviews`, which reads this entry before it is written.
