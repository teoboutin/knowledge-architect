---
kind: design
---
# Heads written under the one-decision rule were split, or judged, as holding two decisions, so the premise test reads two ways

## Summary

The examples below concern the old installation. References in excerpts are paraphrased.
For exact wording see this filename in the former agent-skills issue register before migration.

decision “one-decision-per-head” rests on the premise that two sessions applying its
test to one head agree on what counts as a premise the head's argument states. The commit "Step 2
of the spec of structured findings: the touched heads conform" split two heads that their writers
had written under that decision as one decision each, on the auditor's verdict that each holds two.
The tripwire that watched this premise fired, and was deleted in the commit that opens this entry.
The review before the merge of the same branch then kept two of its new heads whole against a
reviewer's verdict that each holds two decisions, under the writer's reading.

## Details

### What

The instances. The first two are heads written after the commit "The harvest of the head-rules
work: the decisions are recorded, the tripwires written, the issue closed, and the spec leaves"
recorded the decision, and split by step 2; the last two were kept whole:

- `design@worktree-pool@feature-worktree-verb`, written by the commit "The harvest of feature
  worktrees: the heads of the verb, the session's worktree, its entry and exit, and the copies it
  keeps". Its title joined the verb and what a failed run removes; the split moved the second into
  `design@worktree-pool@a-failed-feature-run-leaves-nothing-of-its-own`.
- `design@transcript@transcript-query-verbs`, whose slug the commit "The spec of the transcript
  command: list, show and search over Claude Code's sessions" introduced. The split moved how
  `--branch` finds a branch's sessions into
  `design@transcript@branch-sessions-by-git-branch-or-worktree`.
- `design@knowledge-architect@an-extension-builds-only-custom`, kept as one head by the review
  before the merge of the structured findings. Its decision-record re-reviewer judged that keeping
  `Display` on `Finding` and `ModelFinding` is a decision apart, since its rival falls to a
  consumer's tests and not to the head's ranking; the writer read it as a member of "their
  methods", which the head's rule names.
- `design@knowledge-architect@a-finding-is-an-enum-of-kinds`, kept as one head by the same review.
  The re-reviewer judged that the rule that the crate holding a variant builds its text is a
  decision apart, since its rival, one renderer, falls to `design@model@cause-words-in-the-resolver`
  and to a dependency cycle, premises the enum's own argument does not state; the writer read the
  rule as part of the enum's shape.

In each case the writer's session judged the head one decision, and a later reader of the
decision record judged that the defeat of one choice's rival needed a premise the head's argument
did not state. The suspected mechanism: the test asks whether a premise is "stated" by the
argument, and a writer counts a premise the argument implies, where an auditor counts only one it
writes.

### Why it matters

decision “one-decision-per-head” is the test every head is written and judged by. A
test two sessions read two ways splits and merges heads back and forth across reviews and audits,
and each move is a commit that changes no decision.

### What would close it

That discussion's outcome: the test reworded so that the instances above read one way, or a
ruling that both readings are admitted, recorded in the head.

### Re-entry point

The design discussion that reopens decision “one-decision-per-head”, with the definition
of a premise the head's argument states among what is argued, as the deleted tripwire's response
said; raised at the next design-record pass of a project audit, or at the next change of the test
of one decision in the partition step of skill “knowledge-architect-decision-recording”, a change
of the step's moment alone not meeting it, whichever comes first.
