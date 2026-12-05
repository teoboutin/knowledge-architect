---
kind: design
---
# Decisions argued from a second agent harness, which the scope goal now asks against

## Summary

`goal@serves-one-kind-of-project` asks every target project's agents to run
under the `claude` harness, excludes a mode of the checker for another harness, and guarantees
knowledge-architect's working only as far as a project follows what knowledge-architect asks. Several decisions
defeated a rival, or keep a rejected design, on the ground that another harness would lack
something. That ground stands on no goal.

## Details

### What

The instances, found by the review before the merge of the branch that narrowed the goals:

- `design@agent-skills@audit-axis-runs-a-workflow`: the rival of a skill written for the Workflow
  tool alone lost on its failing in every other harness, and the head's title says the saved
  workflows are "their one home for any harness";
- `design@agent-skills@shared-text-fragment`: the rival of a harness hook delivering pointed
  sections lost on another harness lacking the hook;
- `design@agent-skills@workflow-axis-corpus`: its definition names the agent configuration
  directory by no provider's path, so it "holds for a second harness", one of its reasons; its
  member the machine-local instruction file is argued on the `claude` ask already;
- `rejected@agent-skills@head-rules-in-decision-recording`, kept because "another agent provider
  may not load the primer"; `rejected@check@session-start-hook-primer`, kept because "another
  context or harness might not follow it", whose other reason, that a hook needs the installer to
  edit the user's settings file, the Claude Code documentation on hooks
  (https://code.claude.com/docs/en/hooks) also weakens, since it lists a project's committed
  settings file as a scope a hook may be configured in;
  `rejected@model@agent-configuration-anchor`, whose second
  reason is a skill served to two harnesses;
- the `instructions` bullet of `design@model@harness-kinds-cited-without-anchor`, which names a
  second harness.

Mechanism, in one sentence: these were argued while no goal named one harness, and the batch that
made `claude` an ask re-pointed their references without arguing them again.

### Why it matters

Each defeat or retention now rests on a case no goal covers. A head whose rival stands undefeated
may be wrong, and a `rejected` entry whose recording test is gone is kept for nothing. The first two
heads bind every session that edits the audit's saved workflows or the shipped fragments.

### What would close it

Each instance argued again under `skill@knowledge-architect-design` on the `claude` ask: the head
kept on a ground that still holds, or reversed; each `rejected` entry kept on a recording test of
`skill@knowledge-architect-decision-recording`, or its removal put to the owner.

### Re-entry

For every instance but `design@agent-skills@shared-text-fragment`: the next design discussion that
changes one of the heads or `rejected` entries this entry lists, or a design-record audit pass,
whichever comes first: each is an occasion whose work reads those entries' ground.

For `design@agent-skills@shared-text-fragment`, whose rival is about how a fragment is delivered:
the next design discussion whose work changes how fragments are delivered to their hosts, or a
design-record audit pass, whichever comes first. A change to a fragment's host list does not meet
it, since its work reads no ground of the delivery.
