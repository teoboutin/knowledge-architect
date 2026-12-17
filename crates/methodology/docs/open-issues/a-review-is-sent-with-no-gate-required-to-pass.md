---
kind: todo
---
# Which gates must pass before dispatching reviewers?

## Summary

Compare review's gate verification instruction against which checks must actually pass before paid dispatch.

The examples below concern the old installation. References in excerpts are paraphrased.
For exact wording see this filename in the former agent-skills issue register before migration.

skill “knowledge-architect-review” says how reviewers are dispatched, and states no precondition
on the tree they read: no line asks that `cargo klarch check`, or the project's gates, pass on the
commit under review before the reviewers are sent. The owner reported never having seen a session
send a review over a tree that fails the checker; the installed text does not ask for it.

## Details

### What

A search of the installed review skill for "gate" returns one line, which names a gate met before
the merge as the occasion of a repair; none asks for one before the dispatch:
`grep -n -i 'gate' .claude/skills/knowledge-architect-review/SKILL.md`, run on 2026-12-07.

decision “reviewers-carry-no-table-of-finding-texts” keeps from the installed reviewers
any table that tells a reviewer what a finding of the checker means and how it is repaired: such a
row restates the finding's own repair, and matches a text that is internal. It names a tree that
fails the checker as a slip the gates before the merge catch, which no rule of the installed text
asks to happen before the dispatch. In a project that adopts the workflow, a session that sends a
review over a failing tree leaves its reviewers reading each finding's own repair.

### Why it matters

A reviewer that meets a finding of the checker spends its run on what a gate reports for nothing,
or reports it as a finding of its own axis.

### What would close it

The review skill states that the project's gates pass on the commit under review before any
reviewer is sent, the gates named as the setup skill names them; or a decision, recorded in
register “design”, that the review needs no such precondition, with its argument.
