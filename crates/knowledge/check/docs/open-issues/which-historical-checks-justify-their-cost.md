---
kind: question
---
# Which checks of a branch's history should every target project run?

Should checking every intermediate tree remain part of the default merge gate? Separate the
value of checking the final project, checking messages against the history they describe and
checking the meaning of claims that a project extension can verify.

## Context

Under `design@check@every-commit-judged-by-the-tip-checker`, the checker built at the tip
judges each commit's tree and message. A stricter rule at the tip can require moving a change
to the beginning of a branch or combining otherwise reviewable commits. A message can refer
to a record removed in its commit through `design@check@message-references-resolve-in-either-tree`.
Decide which historical guarantees justify their cost and whether projects should choose them.

## Why it matters

The owner doubts the check, and more so here than elsewhere.

- On 17 December 2026: "Passing the history checker is never very valuable, it is not a very good ground of "correctness"." It came from
  Thaum, "where it was much more useful, as there it was also checking that verbatim citations were correct".
- On 21 December: "this is a check that makes little sense to enforce overall, especially onto ourselves, where it is often more
  problematic than truly useful". They named a defect, that "it does not show the same behavior once on main than on the brannch". In another project
  it makes more sense to them, because there it passes for every commit between two versions of our tools.

A citation that resolves in a past tree shows that a reader could find its target, and nothing about the claim. Intermediate documents that can be
followed do help someone who reads a branch. Rewriting history only to satisfy a later checker can also hide that work. Weigh both against
`goal@branch-work-shaped-for-review`.

## Possible resolution

Compare actual branches with and without extension checks, including a change to the checker
itself. For findings unique to the historical run, identify the mistake caught, the reader it
would affect and the work required to correct it. Count the cost of rewriting otherwise useful
commits. Compare checking the final tree alone, adding message checks, also checking selected
historical contracts and checking every tree in full. Account for what a message check still
needs to read from each tree and its parent. Decide the default, whether a project can choose
another policy and what the command, gates and CI should promise. Record the reasons.

This repository omits the range gate under
`design@xtask@checking-contribution-history`. That local decision leaves
the consumer default open for investigation.
