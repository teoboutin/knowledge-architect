---
kind: question
---
# Which checks of a branch's history should every target project run?

## Summary

Should checking every intermediate tree remain part of the default merge gate? Separate the
value of checking the final project, checking messages against the history they describe and
checking the meaning of claims that a project extension can verify.

## Details

### What

Under `design@check@every-commit-judged-by-the-tip-checker`, the checker built at the tip
judges each commit's tree and message. A stricter rule at the tip can require moving a change
to the beginning of a branch or combining otherwise reviewable commits. A message can refer
to a record removed in its commit through `design@check@message-references-resolve-in-either-tree`.
Decide which historical guarantees justify their cost and whether projects should choose them.

### Why it matters

The owner traced the practice to Thaum, where checking verbatim quotations against the rules
could establish that a historical claim quoted its source accurately. A reference resolving in
a past tree establishes that a reader could find its target. It leaves the claim about that
target open. A passing range check alone tells little about the correctness of a refactor.

Keeping intermediate documents navigable can help a reader follow a branch. Rewriting history
solely to satisfy a later checker can also obscure that work. Weigh both effects against
`goal@branch-work-shaped-for-review`. The cost of preserving an old representation matters
especially when replacing installed instructions and the references they define.

### What would close it

Compare actual branches with and without extension checks, including a change to the checker
itself. For findings unique to the historical run, identify the mistake caught, the reader it
would affect and the work required to correct it. Count the cost of rewriting otherwise useful
commits. Compare checking the final tree alone, adding message checks, also checking selected
historical contracts and checking every tree in full. Account for what a message check still
needs to read from each tree and its parent. Decide the default, whether a project can choose
another policy and what the command, gates and CI should promise. Record the reasons.

For the workflow refactor, first try to keep the range passing with reasonable consolidation.
If that requires disproportionate work that will be discarded, revisit the integration rule
for that branch separately. This question leaves the present gate in force.
