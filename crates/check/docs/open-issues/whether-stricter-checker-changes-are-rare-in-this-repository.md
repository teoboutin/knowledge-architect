---
kind: question
---
# Whether a branch that makes the checker stricter is rare in this repository

## Summary

`design@check@every-commit-judged-by-the-tip-checker` weighs its cost on the premise "Checker
changes are rare and land on branches of their own". The owner reported that this repository keeps
rewriting its checker, and a count over this repository's merged pull requests found 8 of 25
touching the checker's source. Whether the changes the premise means, those under which a tree that
passed before can fail, are rare here is not established.

## Details

### What

- The premise, in the head's paragraph on a branch that makes the checker stricter: such a branch
  puts that change in its first commit or is squashed before its review, and the cost is accepted
  since such branches are rare. Its rival, building each commit's own checker, costs one release
  build per commit on every branch.
- The owner's report, which the head `design@knowledge-architect@git-flow` carried as the reason a
  review repair is folded here, until a change brought that head to the rules and the report left
  it, since no decision rests on it: this repository keeps rewriting its checker, so a repair that changes what it
  judges is no rare case.
- The count, taken by a reviewer and recorded in the message of the commit "[review] Four reviewers
  read the retrospective's repairs: restatements of the repair rule found and repaired, the shipped
  rule gets its head": 8 of the last 25 merged pull requests touched the checker's source, with
  `gh pr list --state merged --limit 200 --json number,files`.
- **Not established:** how many of those changes made the checker stricter, under which a tree that
  passed before can fail. A change of the checker's source that adds no finding is outside the
  premise, so the count is an upper bound.

### Why it matters

Where branches that make the checker stricter are frequent here, the premise of
`design@check@every-commit-judged-by-the-tip-checker` is false for this repository, and its cost, a
history edit on each such branch, falls on many branches; the rival's cost would then be weighed
again.

### What would close it

A count, over this repository's merged pull requests, of those whose changes to the checker could
make a tree that passed before fail, read from their changelog entries of the class minor or major
in `check` and `model`, or from their diffs; then the premise kept, scoped to the case it holds, or
the decision reopened under `skill@knowledge-architect-design`.
