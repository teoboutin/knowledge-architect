**Verdict:** the repairs resolve the consequential parts of findings 1, 2, 3 and 5 from my previous review. I found no new blocking risk. Two smaller gaps remain, both about finding a plan or review version later.

## The repairs

| Concern | Result |
| --- | --- |
| Handoff | **Resolved for a known successor.** `methods/plan.md:314` onward says to commit the plan, name its branch or revision and check access. It also explains why a worktree created from main cannot see the plan. |
| Authority | **Resolved.** Planning now asks about review quota, integration and release before the owner leaves. Checking standing permissions first avoids needless approval requests. |
| Preview | **Resolved in guidance.** Review now says to commit before the launch command and that staged and unstaged edits are excluded. The commit changes no tool code, so I don't expect the preview itself to warn about uncommitted edits. |
| Branch coverage | **Sound.** Planning asks how to divide the final reading and who examines interactions "before the range grows large". It sets no size threshold and keeps the long branch optional. |
| Additions | **Resolved.** The handbook reference asks authors to try the task that should lead to an addition. It uses the documentation-only case and suggests rechecking after upgrades. |

## Remaining risks

### 1. An unknown successor may still miss the plan
**Credible risk, low to medium.** `methods/plan.md`, "Hand work over and pick it up again"

- **Case:** the plan is committed on a feature branch, and an unassigned session starts from main tomorrow. The author has named the branch in the plan or in a finished conversation, and the new session sees neither. Its plan inventory is still empty.
- **Gap:** the text says to name the location, but not to put that pointer somewhere the successor will look. Merging the plan separately is already offered a few lines earlier, but not connected to this case.
- **Limit:** a direct handoff works.

### 2. A named revision can disappear when working history is rewritten
**Credible risk, low to medium.** `methods/plan.md`, same section; `methods/review.md`, "Dispatching managed workers"

- **Case:** a handoff names a commit, then the author reorganises the checkpoints as Review now allows. The successor's pointer may no longer lead to the contribution's history.
- **Related loss:** if a report is added in one commit and removed in another, combining them can erase it from the proposed history. Comparing only the final trees would not show this.
- **What helps:** Review says to keep the versions needed for recovery, and Planning's retirement section covers squashing. Neither gives a check to use when rewriting checkpoints.
- **Knowledge at risk:** the useful test, retrieving the plan and report from the proposed history, appears only in `docs/plans/engineering-knowledge/managed-review.md`. That plan defers the procedure until work returns to Contribute, so this is known unfinished work. Carry the test over before the plan retires.

## Other checks

- **Published text:** a fresh adopter project received the same Planning, Design, Review and handbook-reference text, apart from the command name and this repository's own addition.
- **Audit evidence:** commits `13bbd7041` and `7c1002ab0` support the new grounding entry. It also says that the evidence cannot show how often full audits repay their cost. I did not check the thaum example.
- **Source pointers:** the archived reports and v0.12.0 files I checked exist and support the revised claims. These include the eleven findings, the five later failures and the 7.5 million byte diff.
- **Design discussion:** the new sentence about forms explains a risk without banning forms.
- **Record check:** `cargo klarch check` passed with no findings.

## Resuming

- My earlier checkout had been replaced, but the new paths were clear and my previous findings were still in context.
- The suggested transcript range, lines 1–100, still points to the start of a session whose relevant messages are near line 87974.
- The default worker listing ended at observation 1446 and did not show my previous report. A fresh reviewer would need that report supplied.
- `inputs/` and `supplements/` were again absent from scratch.

## Coverage

I read the full handbook diff and the surrounding passages. I also read the design, grounding and plan changes, but I did not reproduce the new transcript-tool issue. The handoff cases are reasoned from the text and my earlier worktree trial. I did not repeat that trial, run the full gates or launch any workers. The checkout has no source changes, and nothing I started is still running.
