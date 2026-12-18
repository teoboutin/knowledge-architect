# Design behaviour and implementation architecture

Read the milestone `milestone@plans@project-foundations` first. Follow `spec@project-foundations@foundations-activity` and hand off to `spec@project-foundations@knowledge-recording`.
This is a checkpoint on the joint methodology and migration branch. Use the milestone
for cross-slice decisions, review and final reconciliation.

## Builds

1. Revise `path@methodology@src/guidance/design.txt` to establish the intended behaviour,
   interfaces, users, operating conditions and failure cases. Then examine representations,
   responsibilities, interactions, side effects and tests. Allow either examination to
   reopen the other. Resolve consequential choices early enough for an implementer to
   proceed. Preserve explicit uncertainty where only construction can settle a question.
2. Add the independently retrievable `implementation-architecture` reference. Give a
   method for modelling coherent states and invalid observations, constructing typed
   inputs, composing small pure operations at one conceptual level and rendering their
   outcomes for different audiences. Locate observation, external action and output at
   boundaries. Explain when explicit state, action, backend and event values help.
   Use actual examples from `design@model@contribution-is-data` and
   `design@work@dispatch-intent`. Show how to test the transition without executing
   the action and what still needs an integration test. Address test infrastructure
   across layers, construction cost, performance and when a simpler shape suffices.
   These responsibilities impose no crate layout.
3. Use activity guidance to require the architectural examination and offer this method.
   Reconcile `path@methodology@src/guidance/development.txt` and component placement
   guidance. Favour real filesystem and Git cases where practical. Explain the value
   of substitutes for unavailable, slow or costly interactions. Keep example code
   subordinate to verified interfaces and observed behaviour.
4. Update session and bounded-work authority. Compare the incumbent and alternatives
   under current knowledge, including the original reasoning. Then assess actual loss,
   transition effort and risk. Documentation cost may change scheduling. Preserve a
   better idea if that cost alone delays it. Retain scope limits, reporting and owner
   reservations while allowing ordinary technical decisions, ties and justified revisions.
   Challenge remaining permissions in project instructions explicitly before changing them.

## Claims

- During discussion, surface a possible principle while its rationale is fresh.
  Try another plausible use and identify the limit. The first occurrence can be
  enough. Avoid a compulsory ledger or a quota of candidates. Check what happens
  when a design description is stale versus a commitment the code violates.
  Open a discrepancy for judgement before deciding which side to repair.

- Deliver design in a project with no local additions. The activity must ask for testing
  architecture without requiring the optional example. Retrieve the example independently
  and verify it against the implementation. A generic injunction to write good code
  supplies no method for choosing a test boundary.
- Examine the first stage's applicability reading as a worked case. An invalid declaration
  and an established empty result must be distinguishable. Construct a reading for a
  selection test without invoking the parser, then trace which parser errors the test
  could never catch. Check recommendations against actual unit and integration coverage.
- Trace a reversal through design, session and bounded guidance. Reuse an old argument
  with no new consideration, then identify a previously overlooked consequence. Only the
  latter adds a reason for reconsideration. Recheck an explicit owner reservation,
  a technical tie, a consequential departure to report and the same irreversible
  correction inside and outside an explicit standing authorization. General
  discretion alone must leave the correction pending.

## Fixtures

Use the stage I applicability test cases and an actual orchestration transition. Inspect
the before and after guidance for the same project and role. Record delivered size and
which examples were retrieved separately.

## Audit subjects

Check `issue@methodology@texts-send-the-owner-more-than-the-closed-list`
across all surviving activities. Replace obsolete routing where necessary.
Confirm both delegation and reporting through review and audit before closure.

Inspect `design@methodology@structure-the-flow`, `design@methodology@fork-choice-in-weak-form`,
`design@methodology@bounded-path-in-design` and session authority. Check how a decision
reaches the owner when no approval prompt occurs. Identify handoffs to planning,
execution and review where old instructions would restore a blanket veto.

## Fails alone on

An implementer required to preserve every approved mechanism cannot exercise delegated
judgement. A session treating a technical preference as authority to change an owner
commitment exceeds its scope. A method prescribing one type or crate per responsibility
fails on the same small operation represented several ways.

## Premises that expire

Revisit examples when their source architecture changes. Reopen a proposed technical
choice if its premises fail during construction. Further testing-infrastructure material
and a change to implementation delegation remain separate work.

## What is already decided

Start the audit with these decisions. Recheck their current scope before relying on them.

- `design@methodology@bounded-path-in-design`
- `design@methodology@fork-choice-in-weak-form`
- `design@methodology@structure-the-flow`
- `design@model@contribution-is-data`
- `design@work@dispatch-intent`
