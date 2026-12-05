---
kind: todo
---
# The workflow shapes no branch's work for a person's review

## Summary

`goal@branch-work-shaped-for-review` has the workflow lead agents to shape the whole work of a
branch, and the way the project's history records it, so that a person who reads that work finds it
easier to review and to follow. No installed text asks for any shaping today, and no plan document
schedules the design of one. One head of the record stands against the goal:
`design@agent-skills@review-repair-appended-or-folded`, whose rule exists to avoid history edits.

## Details

### What

- **The missing work**: the design of what makes a branch's work easier to review and to follow,
  when the shaping is done, and the installed text that asks for it. The owner left all three to
  that design, and gave none of them to the session that drafted the goal.
- **The history commands are a means, not this work.** The owner reported that the commands of the
  planned history crate, `issue@knowledge-architect@no-published-command-rewrites-a-branch-s-history`,
  are generic tools an agent applies to reach the shapes an installed text asks for, that the goal
  does not constrain their function, and that they cannot shape a history well alone, since that
  needs judgement a mechanical tool does not have.
- **The head in conflict**: `design@agent-skills@review-repair-appended-or-folded` has a review
  repair appended, folded only where appending leaves an earlier commit failing, and states that
  "the rule exists to avoid history edits, not to keep a repair apart from what it repairs, which
  is the owner's reason for it". The goal leads toward history edits made for review. The owner
  ruled that the head reopens later, not in the session that drafted the goal.
- **The premise of that head, as the owner reported it**: history edits were avoided because
  agents kept failing them, often losing commits, and recovering from the reflog was itself
  painful. The owner reported that once worked methods and tools for history edits ship, the
  premise no longer holds.
- **A competition no goal ranks**: the commits a branch drops in a shaping can carry the reason an
  approach was dropped, which `goal@design-is-recorded-with-its-arguments` records in the message
  of its commit. The owner ruled that no ranking is written, judging a case where both goals cannot
  be met implausible, and that one is drafted if such a case is shown. The goal reviewer found no
  such case: a reason can always move into a message the shaping keeps.
- Bearing on it: `issue@knowledge-architect@the-workflow-has-no-skill-for-branch-work-or-releasing`,
  the skill such an instruction would most likely live in.

### Why it matters

`goal@branch-work-shaped-for-review` is unmet while no installed text asks for a shaping, and
`design@agent-skills@review-repair-appended-or-folded` keeps steering repairs away from the history
edits the goal leads toward.

### What would close it

A design discussion, under `skill@knowledge-architect-design`, that decides what shaping the
workflow asks for and when, reopens `design@agent-skills@review-repair-appended-or-folded` against
the goal, and lands the installed text that asks for the shaping. Its re-entry point is the
landing of the history commands, after which the premise the owner reported for the head in
conflict no longer holds.
