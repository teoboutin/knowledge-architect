---
kind: opportunity
---
# Improving performance has no dedicated activity

Performance regression checks still differ from an activity dedicated to optimization.

The examples below concern the old installation. References in excerpts are paraphrased.
For exact wording see this filename in the former agent-skills issue register before migration.

The development skill guards a declared performance-critical path against a regression, by a
measurement before and after a change, per decision “performance-opt-in”. Making code
faster, as a task of its own, has no installed skill, and the workflow ships no procedure for a
benchmark a project could run.

## Context

A project that wants a path faster has no installed procedure for it: how to choose the workload,
take a measurement that two runs agree on, and record the before and after as evidence. thaum keeps
such a procedure of its own, a bench tool with recorded runs and workload fingerprints. A
performance review axis was considered and withdrawn: a reviewer that judges speed by reading code
cannot reproduce its findings.

## Why it matters

Without a repeatable workload and measurement procedure, the next
contributor can struggle to verify a reported improvement. Whether
to support this activity across projects is a product scope decision
under `design@knowledge-architect@shared-product-scope`.

## Possible resolution

A design session, under skill “knowledge-architect-design”, on an installed activity for improving
performance and its benchmark procedure, taking thaum's bench tool as the case to generalise from,
and the work it plans.
