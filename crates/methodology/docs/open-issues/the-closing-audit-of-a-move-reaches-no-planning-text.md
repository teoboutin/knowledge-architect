---
kind: question
---
# The audit that ends the move of an adopting project's documents is stated where the move's sessions do not read

## Summary

Setup and audit require the closing design audit. Decide how planning captures the final obligation on the move.

The examples below concern the old installation. References in excerpts are paraphrased.
For exact wording see this filename in the former agent-skills issue register before migration.

The setup skill says the work that moves an adopting project's existing documents ends by
running the design-record axis of the project audit. That obligation is written in the setup skill
and in the audit skill's description. The `todo` issue the setup opens for the move holds the
inventory and the rulings, not the audit, and neither the planning skill nor the plan-execution skill names the audit to run at the move's end. A
session that lands the move's last slice under the plan-execution skill may delete the move's last plan document with no audit
run. This is a prediction about agent behaviour: no real session has shown it.

## Details

### What

Texts read, in the installed set at the commit the first agentic-workflow audit ran on:

- skill “knowledge-architect-setup / existing-documentation”: "Open one `todo` issue for the move, in
  the root Component, holding the inventory and the rulings" and that the move's work ends by
  running the design-record axis.
- skill “knowledge-architect-planning” and skill “knowledge-architect-plan-execution”: their
  sections, the procedure of a slice and the deletion of a plan document name no project audit to
  run at the move's end.
- skill “knowledge-architect-project-audit”: its description and
  skill “knowledge-architect-project-audit / when-an-audit-runs” name the occasion.

Reported by the L2 activity walk of setup, pin move, goal setting and agent configuration, in the
first run of the agentic-workflow axis, as a predicted gap.

### Why it matters

decision “audit-triggers” names the end of an adopting project's move as an occasion of
the design-record axis. Move work that lands without that run leaves the project's record
under rules it was never brought to, against `goal@documentation-stays-consistent`.

### What would close it

A real session that lands the move's work, read by its retrospective: either it ran the audit,
and the entry closes, or it did not, and the setup's `todo` issue then carries the closing audit as
the move's last step, so that the planning of the move writes it into the move's last plan
document.
