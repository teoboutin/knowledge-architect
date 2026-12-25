---
kind: question
---
# When should several slices of a refactor share one branch?

Usually each slice merges on its own. For some refactors a usable state at every merge costs more than the work itself. A long branch
avoids that, and lets assumptions drift. Our methods say little about when to choose it.

## Three times we did it

| Branch | What it gained | What it cost |
| --- | --- | --- |
| The executable methodology, fourteen slices, approved by the owner as an experiment | The old installation guided the work until the new one had its callers. Nothing had to be shipped in between. | The difference to review at the end exceeded 7.5 million bytes. A last reading still found old counts and references to removed interfaces. Two defects would have shown earlier if someone had tried the result as a user. |
| The project foundations and the handbook | The checker and the record crossed the change together. The owner could go back to earlier answers. | Several reviewers could not reach evidence with the instructions they had. A combination of two features failed that each worked alone. |
| The migration of our record in December 2026 | Each part was read by someone else soon after it was written. | `check` failed until the end, and generated files conflicted between parts. We had agreed to merge one commit per part and merged about 40, so those in the middle still fail `check` on main. The comparison with the owner's words was left out for a day, since the work never seemed to conclude. |

We measured no saving against separate branches. All three are in Git history, from the parent of the commits that deleted their plans.

## What to try before advising it

- Use the result as an adopter would at each new boundary, and try new features together early.
- Keep a list of what is inconsistent on purpose, with the moment it ends.
- Decide how to divide the last review before the branch is too large for it. See
  `issue@methodology@review-input-can-exceed-a-workers-context`.
- Weigh overlapping investigations against old explanations that reach the end, per
  `grounding@methodology@searches-overtaken-by-the-work`.

## Possible resolution

Say when such a branch applies, what the owner takes part in, and what a contributor must be able to show on the way.
