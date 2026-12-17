---
kind: question
---
# A slice audit's work may stay above half the bound of `worklist` once the milestone holds only what crosses slices

## Summary

Repeat the audit size measurements with current execution inputs and subject notices.

The examples below concern the old installation. References in excerpts are paraphrased.
For exact wording see this filename in the former agent-skills issue register before migration.

Once a milestone's README holds only what crosses slices, and what a slice built leaves it at the
move of the slice's spec under `harvested/`, does the work a slice's design audit gives the record
search, the milestone's `README.md` and the slice's, stay at or under 20000 words?

## Details

### What

decision “milestone-split-by-lifetime” puts in a slice's spec what concerns that slice
alone, and decision “slice-built-design-leaves-the-milestone” deletes from the
milestone's README what a landed slice built. Both were written to reduce the work a slice's design
audit hands every agent of its record search. On the milestone of the history commands, brought to
both rules, the work of its next audit, the milestone's README and the spec of the slice that
replays and gathers, holds 15330 words, by `cat README.md replay-and-gather/README.md | wc -w` in
the directory of `milestone@plans@history-commands`, at the commit "[plans] The milestone of the history
commands brought to the planning rules: history and slice 1's landed design deleted, the round
table replaced by transcript lines, each slice's rows in its spec". No audit has yet run under the
rules, and no milestone has yet been written under them from its start.

`klarch worklist` prints the work's word count under `--out` at every audit, so the measurement is taken at no cost;
nothing reports a count above the bound below as a defect.

The first audit under the rules, that of the slice that replays and gathers, gave its record search
a work of 15034 words, as `klarch worklist --out` printed it, at the commit "[plans] The history
milestone's own harvest row removes the triocfd clones from the machine-local file": at or under
the bound. One audit remains to close it.

### Why it matters

The bound is half the 40000 words of `design@query@worklist-bound-is-40000-words`: a work of 21879
words, which left each agent 18121 words of entries, about doubled the searchers a slice's audit
needed. Above it, each audit costs more agents, and every agent reads the work whole. It strains
decision “milestone-split-by-lifetime”, whose argument is that the split keeps that
work from growing with every slice.

### What would close it

The word count of the two files at the parent of each of the next two slice design audits, of
milestones written or brought to both rules, the audits found with
`git log --grep='design audit'`. Both at or under 20000 words closes it as answered. One above it
reopens decision “milestone-split-by-lifetime”, weighing again the slice's spec alone as
the audit's work, the milestone's subsections the slice cites extracted by `klarch worklist`, and an
extract of the two files in the session's scratch space, weighed against
`rejected@methodology@work-statement-written-for-the-search`.

### Re-entry

Each slice's design audit, whose seed review reads this line, until two have run. The check that
would report a count above the bound at the audit itself is
`issue@query@worklist-reports-no-slice-audit-work-above-half-its-bound`.
