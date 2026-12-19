---
kind: question
---
# When should several implementation slices share one branch?

Use the executable methodology experiment to decide whether to offer
an execution method for refactors whose intermediate states are costly to make mergeable.

## Context

Use the project foundations work as a second experience report. Examine
how much advance planning helps, how small the units should be, what can
be harvested progressively, and when shared investigation or local fit checks
miss work. Consider broader planning and execution changes separately from the
choice of branch boundaries.

Compare targeted investigation, intermediate code and record review, periodic transcript
review and one final integration review with the usual slice process. Track actual handoffs,
deliberate inconsistencies and their lifetimes, review effort, findings that would have been
cheaper earlier, discarded compatibility work and failures to recover intent.

## Why it matters

Requiring coherent intermediate installations can consume most of a redesign. Deferring
checks can let assumptions drift across sessions. A branch-specific exception supplies
an opportunity to observe both costs.

## Possible resolution

Read the checkpoint and retrospective evidence at integration. Decide applicability,
owner involvement, intermediate evidence and the conditions for closing a refactor.
Distinguish changes justified for every plan from those specific to a coupled migration.

## Retrospective on the executable methodology branch

The owner approved one implementation branch for this experiment. Fourteen
slices shared a baseline and one integration point. Recover the specifications
and deliberation from the parent of the commit deleting the milestone under
docs/plans. The checkpoint messages and slice notes identify evidence and
deliberate gaps. The following observations inform a later decision.

- The new guidance ran alongside the old installation until adoption. The
  old suite could still guide development while the new operations acquired
  their callers. A separate baseline checkout passed its original check.
  We could remove the transition inventory and source printer together at
  cutover. We did not have to ship and support that intermediate arrangement.
  Historical interpretation still required a real compatibility path.
- At the search checkpoint a live run exposed report formatting failures.
  At mixed execution a refused repair left an unanswered question. Earlier
  reviews caught issues in replay, evidence and ownership before adoption
  depended on them. A fresh client recovered a private marker from local
  Work. An independent clone recovered the tracked rules and scope without
  the local operation. Local evidence alone would have lost the handoff.
- Switching readers required another pass over old issue text, scoped
  instructions, historical references and checker fixtures. A final reading
  still found stale package counts and references to removed installation
  APIs. Review also caught sibling progress stranding a worker report and
  an audit that assumed adopters had the producer's sources. An earlier
  consumer exercise and interleaving test could have exposed both.
- A per-slice merge would have forced earlier review of each cumulative
  range and a usable installation at every boundary. Here the integration
  diff alone exceeded 7.5 million bytes. Independent readings of selected
  subjects leave more work to reconcile at the end. See
  `issue@orchestration@review-input-can-exceed-a-workers-context`.
  No paired execution measured the net cost or defect rate.

For a later trial, require an explicit consumer exercise at each new
boundary, a recoverable list of inconsistencies with expiry points, and
a plan for dividing final coverage before the range becomes expensive.
The experiment does not decide when to waive the usual per-slice process.

## Experience from foundations and operations

We kept both migrations on one branch. Seven structural checkpoints were
folded together so the checker and surviving records crossed the transition
together. Later work kept the old delivery usable until a complete handbook
could replace it. Temporary compatibility for adopters survived even though
our project stopped using it. The working design also gave the owner a way
to revisit earlier answers during a long discussion.

Intermediate review isolated mistakes in publication, leasing and recovery.
Five integration assignments with at most three running exposed a different
problem. Several workers could read the source yet could not reach journal
evidence using the instructions they received. A subsequent sandbox trial
also found the first repair depended on visibility of the runner process.
Test the actual combination earlier when one new capability depends on another.

Compare the cost of overlapping investigations with the risk of carrying
obsolete explanations into integration. See
`issue@orchestration@a-record-search-misses-what-is-added-after-it`.
We did not measure a saving against separate branches or repeated searches.
