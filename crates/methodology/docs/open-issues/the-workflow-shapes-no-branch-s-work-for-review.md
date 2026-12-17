---
kind: todo
---
# The workflow shapes no branch's work for a person's review

## Summary

Branch readability remains distinct from passing per-commit checks and whole-branch review.

The examples below concern the old installation. References in excerpts are paraphrased.
For exact wording see this filename in the former agent-skills issue register before migration.

`goal@branch-work-shaped-for-review` has the workflow lead agents to shape the whole work of a
branch, and the way the project's history records it, so that a person who reads that work finds it
easier to review and to follow. No installed text asks for any shaping today, and no plan document
schedules the design of one. One head of the record stands against the goal:
decision “review-repair-appended-or-folded”, whose rule exists to avoid history edits.

## Details

### What

- **The missing work**: the design of what makes a branch's work easier to review and to follow,
  when the shaping is done, and the installed text that asks for it. The owner left all three to
  that design, and gave none of them to the session that drafted the goal.
- **The history commands are a means, not this work.** The owner reported that the commands of the
  history crate, `design@knowledge-architect@history-crate`, which
  `milestone@plans@history-commands` builds,
  are generic tools an agent applies to reach the shapes an installed text asks for, that the goal
  does not constrain their function, and that they cannot shape a history well alone, since that
  needs judgement a mechanical tool does not have.
- **The head in conflict**: decision “review-repair-appended-or-folded” has a review
  repair appended, folded only where appending leaves an earlier commit failing, and states that
  "the rule exists to avoid history edits, not to keep a repair apart from what it repairs". The
  goal leads toward history edits made for review. The owner ruled that the head reopens later, not
  in the session that drafted the goal.
- **The premise of that head**, which the head states as the owner's report: agents kept failing
  history edits, and the premise no longer holds once worked methods and tools for history edits
  ship. The history commands of `milestone@plans@history-commands` are such tools.
- **A competition no goal ranks**: the commits a branch drops in a shaping can carry the reason an
  approach was dropped, which decision “commit-carries-a-reason-the-files-cannot-tell”
  keeps in the message of its commit where the files cannot tell it; since that is a head, a case
  where both cannot be met is one the goal `goal@branch-work-shaped-for-review` wins, per
  primer “goals-bind”. On the owner's word, no ranking is written, and one is drafted if such a case is
  shown; the owner reported judging a case where both goals cannot be met implausible. The goal
  reviewer found no such case: a reason can always move into a message the shaping keeps.
- Bearing on it: `issue@knowledge-architect@the-workflow-has-no-skill-for-branch-work-or-releasing`,
  the skill such an instruction would most likely live in.

### Why it matters

`goal@branch-work-shaped-for-review` is unmet while no installed text asks for a shaping, and
decision “review-repair-appended-or-folded” keeps steering repairs away from the history
edits the goal leads toward.

### What would close it

A design discussion, under skill “knowledge-architect-design”, that decides what shaping the
workflow asks for and when, reopens decision “review-repair-appended-or-folded” against
the goal, and lands the installed text that asks for the shaping.
