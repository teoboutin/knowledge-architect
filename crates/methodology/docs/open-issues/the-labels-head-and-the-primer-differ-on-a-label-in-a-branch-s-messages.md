---
kind: design
---
# Which labels must survive in commit messages?

## Summary

Compare label persistence in surviving messages, plans and conversations against current guidance.

The examples below concern the old installation. References in excerpts are paraphrased.
For exact wording see this filename in the former agent-skills issue register before migration.

decision “ruled-items-labelled” gives a label that reaches a committed document a prefix
of its own kind, and reserves `Q` for a label that stays in the conversation. primer “labelled-items”
counts the commit messages of one branch as a record a label reaches, and admits `Q<n>` there. A
question put to the owner during a branch's work and recorded in its commit messages takes `Q` by
the primer and a prefix of its own kind by the head, which lists none for it.

## Details

### What

The instance: the branch that triaged the issue record put nineteen questions to the owner as
`Q1` to `Q19`, in the conversation, and its commit messages record each ruling by its label, "Q1 of
this branch's questions". The design-conformance reviewer of its review before the merge reported
the conflict: the head's table gives `Q` the committed document "none", and one of that branch's
commits argued against a rival on that very reading, while the primer's text admits the label.

- The head, in register “design”: "A label that reaches a committed document, even one
  that leaves later, such as a plan document, takes a prefix of its own kind, distinct across the
  installed workflow. A label used only in the conversation reuses the common prefix `Q`."
- The primer, primer “labelled-items”: an item "under a label, `Q<n>` or the prefix a skill gives
  it, takes the next number of its prefix in the record the label reaches", where that record is "a
  plan document, …; a file; or the commit messages of one branch, counting as one".
- skill “knowledge-architect-review / what-review-leaves” puts several review items to the owner as
  `Q<n>` and has the record of the review name each item by its content, not by the label.
- skill “knowledge-architect-plan-execution”, at a gap a slice's design audit puts to the owner: "each
  under a label, `Q<n>`, since each is written in place as a thread with its slug". The milestone
  of split guidelines and plan directories wrote such a label, `Q16`, into its documents and into
  the messages of its second slice's branch, where the head's table gives `Q` no committed
  document, though the skill's reason implies the label need not reach the document. No review
  reported it; the intake of forty-seven retrospective files found it.
- W2 of the workflow file 2026-12-05-knowledge-architect-permanent-worktree-slots-klarch-workflow,
  on a branch begun at `v0.11.0-117`: the session put seven questions to the owner as `Q1` to `Q7`
  while the branch's spec held its own `Q1` to `Q3`, which the branch's messages also carried, such
  as "Q1 (b)" and "Q3 (A)". The spec-conformity reviewer reported one collision, "Q2", in one
  message, which a reword removed; this meets the re-entry point below. Two others reached the main
  branch: one merged message names "the owner's rulings Q4 and Q5 of this session" and, in the same
  message, the spec's "Q1 (b)"; the message of the last review repair names "the Q1 ruling" for the
  session's `Q1`, while three other messages of the branch use `Q1` for the spec's item. Checked by
  `git log --format=%B` over the commits of that branch on the main branch. A label qualified in a
  message, "Q4 of this session", still sat beside the spec's unqualified "Q1 (b)".

Suspected mechanism: the primer's list of records was written for the numbering, which needs every
record a label reaches, and the head's split of prefixes was written before the commit messages of a
branch counted as one.

The re-entry point: the next change to decision “ruled-items-labelled” or to
primer “labelled-items”, or the next review that reports a `Q` label in a commit message.

### Why it matters

decision “no-two-installed-instructions-contradict” has each installed instruction say
what it requires plainly enough to follow. A session recording the owner's rulings in its commit
messages meets two answers, and two branches may label the same kind of question two ways, against
the reason the head gives, that the owner tells a kind of item by its label.

### What would close it

A design decision, under skill “knowledge-architect-design”, on whether a question whose label
reaches only a branch's commit messages keeps `Q`, the head's table then giving `Q` that record, or
takes a prefix of its own, the primer's sentence and the skills that put such questions then naming
it.
