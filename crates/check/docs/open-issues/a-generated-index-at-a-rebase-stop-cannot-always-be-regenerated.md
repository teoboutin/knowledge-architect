---
kind: design
---
# A generated index that conflicts at a rebase stop cannot always be regenerated

## Summary

The root `CLAUDE.md`, point 3 of `instructions@git-workflow`, resolves a rebase's conflict in a
generated file by regenerating it with `cargo klarch index`. Where the rebased commit's model is
incomplete, `index` writes nothing, per `design@knowledge-architect@a-writer-refuses-over-an-incomplete-model`, so the procedure
cannot run and the conflict is resolved by hand. Where it can run, a session still regenerates and
amends at each stop by a script of its own.

## Details

### What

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

The rebase onto a moved main is now `klarch history move-commits --onto <base>`, which writes the
generated files of each replayed commit again and resolves a conflict confined to them, per
`design@history@generated-files-regenerated-through-a-hook`. Its hook still refuses a commit whose
model is incomplete, so the first instance would still stop, as a refusal of the plan with no ref
moved; the second would run with no stop. A hand rebase still meets both.

The suspected mechanism, in one sentence: an index is a function of the tree a commit holds, while
`index` refuses over any model phase 3 finds incomplete, and nothing runs it at each commit a rebase
replays.

The shapes the files propose, each with what it changes:

- `index` writes each generated file whose inputs are complete once phases 1 and 2 pass, and refuses
  only those that read resolution: it reverses
  `design@knowledge-architect@a-writer-refuses-over-an-incomplete-model` for `index`, and, for the generated files of a `--fix` run,
  the statement of `design@check@fixes-after-a-full-check` that a stopped run writes nothing; it must meet the first head's argument, that an index generated over such a
  model "lists rows nobody asked for", such as for an id defined twice; it keeps phase 2 as a whole
  gate, so the per-document gate, the rival `design@knowledge-architect@phases-gate-the-report`
  states, stays out;
- a form usable as a rebase step or a merge driver, such as an `index` that regenerates, stages and
  amends where the file changed, named in one sentence of the primer: a new printed form and
  instruction; it still refuses over the model the history branch met, and it must keep the stopped
  commit's message, per `design@knowledge-architect@a-stopped-rebase-keeps-its-message`;
- a fallback in point 3 of the root instructions, taking a side and then running
  `cargo klarch commits` over the branch, one instruction for a case the per-commit gate already
  catches.

Re-entry point: the next rebase that stops on a generated file whose `index` refuses, or the owner's
word, for a design discussion under `skill@knowledge-architect-design`.

### Why it matters

A conflict whose resolution follows from the tree is resolved by hand, and a hand resolution took a
wrong count that only the per-commit gate found, after the rebase. It strains
`design@knowledge-architect@a-writer-refuses-over-an-incomplete-model`, and `goal@tasks-a-tool-does-better-are-the-tool-s` where the
regeneration at each stop recurs.

### What would close it

A discussion under `skill@knowledge-architect-design` that picks a shape above, or keeps the refusal
with a stated answer to the two instances, built under the development skills with a test that
rebases a branch over a commit that renames an entry its commits cite; and point 3 of the root
instructions brought to the outcome.
