---
kind: opportunity
---
# Can Git guidance drift from the decisions it puts into practice?

Check the Git section of `path@agent-config@guide.md`. A contributor
following a command there could rely on an outdated condition even when
the link to the governing decision resolves. No specific divergence has
been established. The old primer limited handwritten repetition to one
sentence. Length alone cannot establish whether an edit will be missed.

## Context

Earlier candidates, identified by topic because the guide can move
instructions between sections:

- point 1, the bullet on pushing after `cargo klarch commits`, whose home is
  `design@knowledge-architect@push-after-the-commits-check`;
- point 1, the bullet on pushing a branch once it holds a first commit, which restates
  `design@knowledge-architect@ci-trigger-shape` and `design@knowledge-architect@no-operation-loses-content`;
- point 2, the bullet "While uncommitted changes exist in the tree", which restates
  `design@knowledge-architect@history-edited-only-with-a-clean-tree`;
- point 1, the bullet on what a rebase merge gives main, which restates
  `design@knowledge-architect@no-branch-sha-is-cited` and
  `design@knowledge-architect@a-record-rides-on-a-commit-that-changes-a-file`.

Distinguish the premise taken from a decision from the local procedure
that applies it, such as a command and its options.

## Why it matters

A reader needs enough context to choose the right command. A maintainer
changing the conditions for that command needs to find the advice that
depends on them. Try changing the push policy separately from changing
the command used to follow it. See `design@knowledge@shared-premises`
for how these changes can affect different explanations.

## Possible resolution

Compare the current instructions with the cited decisions. Try a change
to a condition for pushing or rewriting history. Would the editor find
every affected instruction? Would a contributor following the guidance
alone still know when to stop? Keep necessary qualifications, connect them
to their source and remove details that can drift independently.
