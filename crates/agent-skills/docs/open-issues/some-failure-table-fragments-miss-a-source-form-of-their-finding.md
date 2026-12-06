---
kind: defect
---
# Some fragments of the routing and standing-state reviewers' failure tables miss a source form of the finding their row describes

## Summary

A row of the failure table of `agent@knowledge-architect-routing-reviewer` or of
`agent@knowledge-architect-standing-state-reviewer` maps a finding of the checker to its repair by
quoted fragments of the finding's words. For five rows, the checker produces the row's failure in
at least one wording that none of the row's fragments matches, so a reviewer reading that finding
does not reach the row.

## Details

### What

Read at the commit that made every quoted fragment asserted by a test, the review before the merge
of slice 2 of the milestone of the consumer interface, over the tables' source in
`path@agent-skills@content/agents/` and the checker's source:

1. Routing row `heading` … `home carries no slug`: the form at `path@model@src/entity.rs`,
   `Entities::unslugged_headings`, holds `home`; two forms of the same failure do not, "the
   level-3 heading "{text}" under {} carries no slug", an item heading of a plan, and "the
   level-2 heading "{text}" of {file} carries no slug", a section of a skill, an agent, the primer
   or the root `CLAUDE.md`. The fragment `heading` … `carries no slug` matches all three.
2. Routing row `is referenced and` … `defines no`: the forms `NoOwner` and `NoNamed` of
   `path@model@src/resolver.rs` read "is referenced and no {kind} is named", a dangling skill or
   agent reference, whose repair differs for a name the installer owns.
3. Routing row `names` … `which is no anchor of this project`, or `which carries no` …
   `register`: `RegisterEveryNotAll` ("names `*`, and not every component carries a {id}
   register"), `RegisterAtEscape` ("names `elsewhere`, which serves the path kind alone") and
   `RegisterEveryAttached` of `path@model@src/resolver.rs` state the row's failure and match no
   fragment.
4. Routing row `does not exist, at`; `claims a directory …`; `claims a file …`: `RequiredKind`
   ("claims the wrong kind for a required document") and `InNoComponent` ("resolves in no
   component") of `path@model@src/resolver.rs` state the row's failure and match no fragment.
5. Standing-state row `this` … `entry carries no` … `after the ones before it`; `declares no`; `is
   no accepted value`: "this {} entry carries no frontmatter and the register declares {list}", in
   `path@check@src/check/registers.rs`, is the row's missing `kind` when the entry has no
   frontmatter, and matches none of the alternatives.

Whether each form is the row's failure is the reading of the agent that built the corpus; the
wording of each is read from the source.

### Why it matters

A reviewer that meets one of these findings finds no row, and repairs it without the table's
repair, or reports it as unmapped, against `goal@agents-get-a-complete-workflow`. Each fragment a
row gains must also be asserted by a test, per
`design@knowledge-architect@cause-text-by-fragment-unless-absence`.

### What would close it

Each row's fragments match every source form of its failure, or the row names the forms it leaves
out, in the agents' source, with a test asserting each new fragment; the near-miss forms judged to
be another failure are left out with that reason.
