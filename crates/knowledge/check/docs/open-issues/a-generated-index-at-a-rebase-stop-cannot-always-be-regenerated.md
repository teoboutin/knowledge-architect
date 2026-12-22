---
kind: question
---
# How should contributors resolve a generated conflict when the model is incomplete?

`path@agent-config@guide.md` now distinguishes replay from hand
resolution. The old register indexes have retired. The remaining
risk is that `generate` can refuse a conflicted revision and a manual
choice can silently lose content. See
`design@check@a-writer-refuses-over-an-incomplete-model`.

## Context

The instances, from the retrospective files received at the intake of seventy-nine files:

- this repository, the branch of the history milestone, 2026-12-05 (C1 of
  2026-12-05-knowledge-architect-history-milestone-plan-klarch-workflow, P1 of its project file):
  the branch's commits cite entries that main, under them, had renamed or split. At the rebase's
  second stop `cargo klarch index` refused, "the model is incomplete: phase 3: 78 finding(s) ...
  Nothing was written." The session resolved the conflicted register index by hand, took the wrong
  side of its count line, 29 entries where 26 were listed, and `cargo klarch commits` over the
  branch found it, in eight commits, which a script then repaired. Not established: which phase-3
  findings the 78 were;
- a project that uses the workflow, checker 0.10.0 (C5 of
  2026-11-27-thaum-cost-parts-klarch-workflow): four side branches, made so that agents could commit
  in parallel, were rebased; a generated index conflicted at several commits of two of the rebases.
  The session regenerated it at each stop, then ran a second rebase with
  `git rebase --exec 'cargo klarch index …; git add …; git commit --amend --no-edit'`, so every
  commit carried a current index, and checked each result with `git range-diff`.

## What remains open

`design@history@generated-files-regenerated-through-a-hook` explains
which outputs a replay handles today. Before weakening the refusal,
try a current conflict and establish which inputs can be trusted.
A partial model can omit intended rows or include conflicting ones.
Historical handbooks need separate treatment because replay keeps
the edition a contributor saw. See
`design@check@check-publishes-the-generated-files-of-a-commit`.
