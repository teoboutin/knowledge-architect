---
kind: design
---
# No line of `generated-lines.md` tells an act verdict from a light one

## Summary

`klarch worklist --verify` writes `generated-lines.md` with one line per entry given a verdict other
than `unrelated`: its reference, its verdict and its action. Whether a verdict is act or light
depends on both values together, a rule stated in the steps of the record search that the design,
plan-execution and retrospective-intake skills host, and in the two headings of each verdict file,
never in the line. A session that counted act verdicts over the lines
by their action alone reported a wrong count to the owner twice.

## Details

### What

The instance: the design discussion that wrote the spec of the worktree pool, on a tree at
`v0.11.0-104-g8d389fd4`, C1 of 2026-12-05-knowledge-architect-worktree-pool-spec-klarch-workflow.
The session counted act verdicts over `generated-lines.md` by their action and took
`worsens, respect` as light. A light verdict is `constrains` or `touches` with the action `respect`
or `none` and an empty `owner-question`, per `design@query@verdicts-split-by-action`, so a
`worsens` verdict is act whatever its action. The session reported 10 act verdicts to the owner,
then confirmed 10 against a reviewer's 12; a repair agent showed 12 from the `## Act verdicts` parts
of the verdict files.

The line's shape, from the doc comment of the writer in `path@query@src/worklist/judge.rs`: a
backticked reference, then "(seed)" or "(pull-in)" where it applies, then the verdict and the
action. `design@query@occasion-shaped-output` lists the same content. The lines are internal, per
`design@knowledge-architect@printed-output-internal-unless-named`.

Shapes proposed or nearby:

- a mark `act` or `light` on each line, or the lines grouped under two headings, as the verdict
  files are, the file's proposal;
- no change: the verdict files already split the two, and the count was taken from the wrong file;
- one file of the act verdicts, deduplicated across subjects, which C1 of
  2026-11-26-knowledge-architect-per-crate-changelogs-klarch-workflow asks of `--verify`, and which
  `issue@query@worklist-verify-writes-no-compact-view-of-acts-or-gaps` holds, opened in the same
  commit; one design discussion weighs both changes of the output.

Suspected mechanism, in one sentence: the line shows two values and the rule that combines them is
stated in texts the counting session did not have open, so it counted by the value that reads as
the act. Not established beyond this one instance.

Re-entry point: the next design discussion that changes what `worklist --verify` writes.

### Why it matters

A wrong count of act verdicts given to the owner is a false claim the owner may rule on, against
`goal@agents-work-without-drift`; the lines are also what the design-conformance reviewer and the
commit message's later readers read, per `design@agent-skills@search-record-kept-per-occasion`.

### What would close it

A ruling at that design discussion, under `skill@knowledge-architect-design`: a mark or a grouping
in the generated lines, recorded as a member of `design@query@occasion-shaped-output`, or no change,
with the reason.
