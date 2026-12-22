# Knowledge migration discussion report

## Starting points

- [Smoke study](smoke-test.md) covers the two changes to Git history.
  Review the differences between default delegation and the context
  a particular review needs before changing dispatch. Orchestration
  ownership stays parked.
- [Working agreement](migration-method.md) explains the scope, including
  following misplaced knowledge outside the five components.
- [Implementation gaps](implementation-gaps.md) records the assignment
  and implementer's choices. Independent review precedes integration.

## Progress

The [smoke study](smoke-test.md) has had an independent evidence check.
The five gap commits are now on this branch. Their combined tree matched
an independent Git merge calculation. The [code review](material/migration/gapcode.md)
and [record review](material/migration/gaprecord.md) examined the gap
branch before incorporation. The extra mutation runs did not complete.
The reviews established cases where even damage inside a selection
can pass unnoticed. See `issue@knowledge@validate-record-for-exploration`.

The [discussion recovery](material/migration/transcript.md) and
[root investigation](material/migration/roots.md) exposed conflicting
accounts of Model's role. Readers need to resolve relationships before
relying on them even while the implementation permits weaker checks.
The root now distinguishes that direction from the current phase boundary.
The owner clarified that a single Model function should establish
all conditions for exploration, independently of the query. The current
differences in refusal are gaps. Whether to combine Check and Model remains open. I would test the shared
validity boundary with separate crates first. Which clients would actually
benefit from depending on the remaining policy checks?

The [plan investigation](material/migration/plans.md) traces a question
across the reader, checker and handbook. Child component drafts are in
progress. The reports preserve earlier readings, including superseded
paths and recommendations. Treat them as evidence of what was examined.

## Reviewer resources

The owner identified memory pressure as a reason to keep permanent
reviewer slots. See `design@worktree-pool@slot-persistence` for the
distinction between cache reuse, running processes and storage.
During recovery we moved inactive scratch off tmpfs and limited
subsequent workers separately. A concurrent process failure is under
`issue@transcript@memory-during-transcript-discovery`. Neither the
move nor the kernel's choice of victim establishes a single cause.

## Plans and registers

The [register trials and consolidation map](material/migration/registers.md)
recover why a plan can be free to evolve while keeping one identity.
The goal citation question is resolved. A goal cannot cite a plan.
Plan items are narrower still. Only plan documents may cite them.
The checker can ignore a configuration file beside a design map.
See `issue@check@ignored-subject-settings`.

A plan recognises material/ only at its root. Subject registers
recognise it at any depth. I would keep the documented root location
for plans unless a real project needs nested archives. A silent
change could take an existing authored document out of checking.
For an agreed design that anticipates a new file, I would keep
planned paths in the undertaking and identify the intended behaviour
in design. A file name often changes while that agreement holds.
