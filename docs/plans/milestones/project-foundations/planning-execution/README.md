# Preserve deliberation and reconcile progressive recording

Read the milestone `milestone@plans@project-foundations` first. Follow `spec@project-foundations@knowledge-recording` and hand off to `spec@project-foundations@review-audit`.
This is a checkpoint on the joint methodology and migration branch. Use the milestone
for cross-slice decisions, review and final reconciliation.

## Builds

1. Revise `path@methodology@src/guidance/planning.txt` around what a later implementer
   needs to understand and what remains unsettled. Keep original discussion evidence
   and independent extraction at convergence. Allow lightweight notes during discussion.
   Recover significant alternatives, changes of mind, grounds, owner qualifications,
   uncertain points, useful discoveries and deferred ideas from original messages.
   Retain addressable threads and arguments, grouping substantive reasoning with its
   attribution. A conversation turn need not earn an id.
2. Preserve plan and deliberation sections and their existing order where compatible.
   In decided design explain coherent subjects. Losing alternatives holds significant
   comparisons only. Defaults identify outstanding reserved choices. Harvest identifies
   meaningful recording and migration obligations. Allow an explicit absence when
   appropriate. Retain the section supplying audit seeds. Avoid adding a checker rule
   that would require accounting for every thread or every possible implementation choice.
3. In `path@methodology@src/guidance/execution.txt` apply the revised discretion and
   recording method at implementation time. Write established knowledge progressively.
   Keep future behaviour in live plans across merges. A record edit may precede
   the code within one branch. Verify the claim before merging. For a discrepancy
   in an existing record open an issue to determine which side needs correction.
   Leave the original deliberation intact through technical revisions, except to correct
   errors of extraction. Record later developments separately and update affected work.
4. Reconcile plan, implementation, current knowledge, review evidence and outstanding work
   before removal. Ask what would disappear with the plan. Check unmet commitments,
   changes of intent and later dependencies. Review with the plan still available, then
   remove it separately. Preserve the handling of frozen slices and the bounded path.
   Recheck guidance for approval of revisions and distinguish owner direction from
   a mechanism previously approved by the owner.

## Claims

- Check a live plan with one independently cited argument covering several contributions
  and an unrelated implementation detail without its own row. Exercise plan checking,
  item resolution and audit seeding. A missing target must still fail. Requiring a
  one-to-one thread-to-head map fails the valid case.
- Follow an established survey result, an unimplemented capability and a contradicted
  existing claim through the same undertaking. Verify their distinct destinations at
  the first integration boundary and after reconciliation. An earlier documentation
  commit on the joint branch does not authorize an inaccurate merged state.
- Compare a technical revision with a change of owner commitment. Check that the
  technical revision does not rewrite deliberation, and that the changed commitment
  requires the owner's word. Verify later work does not retain the old prerequisite.

## Fixtures

Use a mock live plan with a milestone, a slice, a frozen predecessor and checked item
references. Verify the real deliberation of this milestone against the original exchange
as a separate test of preservation. Do not edit frozen predecessors as fixtures.

## Audit subjects

Inspect `design@methodology@plan-lifetime`, `design@methodology@late-execution-gap`,
`path@model@src/manifest.rs`, `path@check@src/check/registers.rs` and
`path@query@src/worklist/scope.rs`. Verify plan layout and search inputs with the actual
checker before proposing any schema change. Check guidance for every remaining demand
to reproduce the old partition test or re-approve a delegated decision.

## Fails alone on

A plan can pass structural checks and still omit an important qualification or expose
a future claim as a present guarantee. Transcript comparison and examination of actual
integration state must distinguish these failures.

## Premises that expire

This milestone's permission to combine slices is specific to its integration boundaries.
Carry experience and later planning questions into
`issue@knowledge-architect@when-should-a-refactor-share-one-branch`. Preserve
review and evidence questions in `issue@methodology@preserving-work-evidence-in-history`. Reopen
layout decisions if an existing required section prevents faithful recording.

## What is already decided

Start the audit with these decisions. Recheck their current scope before relying on them.

- `design@methodology@late-execution-gap`
- `design@methodology@plan-lifetime`
- `design@methodology@spec-and-milestone`
