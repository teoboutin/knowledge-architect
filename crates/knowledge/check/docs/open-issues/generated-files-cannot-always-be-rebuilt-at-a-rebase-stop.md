---
kind: question
---
# How should contributors resolve a generated conflict when the model is incomplete?

When a rebase by hand stops on a conflict in a generated file, `path@agent-config@guide.md` says to repair the sources and run `generate`.
`generate` refuses a tree whose record cannot be read in full, under `design@check@a-writer-refuses-over-an-incomplete-model`. The
contributor then has to choose a side by hand, and can lose content without noticing.

That happened here on 5 December 2026. The commits of a branch cited entries that main had renamed or split. At the second stop
the generator refused with 78 findings. The session resolved a register index by hand and took the wrong side of its count, 29 entries where
26 were listed. `cargo klarch commits` found it afterwards, in eight commits. Today it would
find such a mistake only if the newest commit still has it. We no longer generate those indexes. The assembled changelog and the
lists of principles and assumptions can still conflict.

In another project four side branches were rebased, and a generated index conflicted at several commits. There the session regenerated it at each stop. It then ran
a second rebase whose `--exec` regenerated, staged and amended, so that every commit had a current file, and compared the results with
`git range-diff`.

## What remains open

`design@history@moving-or-folding-commits-writes-generated-files-again` explains which outputs a replay handles by itself. Before weakening
the refusal, try a current conflict and establish which inputs can be trusted. One case is settled. If the
replayed commit only cites a name that main has renamed, `generate` works, as
`design@check@a-writer-refuses-over-an-incomplete-model` records. A partial model can omit intended rows or include
conflicting ones. Handbooks need separate treatment, because a replay keeps the edition a contributor saw. See
`design@check@history-gets-generated-files-from-the-checker`.
