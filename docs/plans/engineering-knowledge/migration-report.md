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

The study and independent evidence checks are in progress. The earlier
decisions on file reading, observing effects and owner participation
are in the shipped sources on this branch. Current work is testing
whether useful engineering practice can survive retiring its paperwork.

## Reviewer resources

The owner identified memory pressure as a reason to keep permanent
reviewer slots. See `design@worktree-pool@slot-persistence` for the
distinction between cache reuse, running processes and storage.
During recovery we moved inactive scratch off tmpfs and limited
subsequent workers separately. A concurrent process failure is under
`issue@transcript@memory-during-transcript-discovery`. Neither the
move nor the kernel's choice of victim establishes a single cause.
