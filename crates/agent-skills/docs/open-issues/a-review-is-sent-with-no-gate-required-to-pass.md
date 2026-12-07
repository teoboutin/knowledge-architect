---
kind: todo
---
# A review is sent with no requirement that the tree passes the project's gates first

## Summary

`skill@knowledge-architect-review` says how reviewers are dispatched, and states no precondition
on the tree they read: no line asks that `cargo klarch check`, or the project's gates, pass on the
commit under review before the reviewers are sent. The owner reported never having seen a session
send a review over a tree that fails the checker; the installed text does not ask for it.

## Details

### What

A search of the installed review skill for "gate" returns one line, which names a gate met before
the merge as the occasion of a repair; none asks for one before the dispatch:
`grep -n -i 'gate' .claude/skills/knowledge-architect-review/SKILL.md`, run on 2026-12-07.

`design@agent-skills@reviewers-carry-no-table-of-finding-texts` removes from the installed reviewers the tables that told a reviewer
what a finding of the checker means and how it is repaired, on the ground that a reviewer reads a
tree that passes the checker. That ground is the owner's report of practice, not a rule of the
installed text. In a project that adopts the workflow, a session that sends a review over a failing
tree leaves its reviewers with findings they have no table to read.

### Why it matters

A reviewer that meets a finding of the checker spends its run on what a gate reports for nothing,
or reports it as a finding of its own axis. The removal of the reviewers' tables is sound only where
the tree passes first.

### What would close it

The review skill states that the project's gates pass on the commit under review before any
reviewer is sent, the gates named as the setup skill names them; or a decision, recorded in
`register@agent-skills@design`, that the review needs no such precondition, with its argument.
