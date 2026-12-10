---
kind: design
---
# The rejected entries a selected head cites yield few act verdicts, and stay in the selection on their small size

## Summary

The selection attaches to every selected design head the `rejected` entries it cites, per
`design@query@seeded-selection`. Over the record searches of this repository read on 2026-12-10,
the neighbouring `rejected` entries were 985 of the entries graded in 29 design searches, for 3 act
verdicts, and 525 in 7 design audits, for 4; they cost about 5% of the words graded, since each
averages about 105 words against 360 to 400 for an entry graded. They stay in the selection, the
session's default; the owner reported that such entries are much smaller than the others, and the
word count confirms it.

## Details

### What

The corpus: every run of the saved workflow `knowledge-architect-record-search` whose run file the
harness keeps under `~/.claude/projects/` on the owner's machine, read on 2026-12-10, whose search
directory still held `shown.md` and its verdict files, intakes set aside: 29 design searches and 7
design audits. A neighbour is an entry graded that is neither a seed nor a pull-in; words are those
of the entry's text in `shown.md`, from its `===` line to its `referenced at:` line.

| occasion | kind of entry | graded | act verdicts | words | share of words graded |
| --- | --- | --- | --- | --- | --- |
| design | seed | 501 | 170 | 185,745 | 8.8% |
| design | pull-in | 755 | 96 | 317,005 | 15.0% |
| design | neighbouring head | 1,445 | 36 | 510,115 | 24.1% |
| design | neighbouring issue | 1,475 | 28 | 976,399 | 46.2% |
| design | neighbouring `rejected` entry | 985 | 3 | 104,916 | 5.0% |
| design | neighbouring tripwire | 101 | 1 | 19,137 | 0.9% |
| audit | neighbouring `rejected` entry | 525 | 4 | 54,683 | 5.4% |

Every act verdict on a neighbouring `rejected` entry was `new-argument-needed`. The scripts,
`neighw.py` and `r5.py`, are kept in the message of the commit "[agent-skills, query, cli] The
record search is run by the session, with one seed reviewer and a workflow of one step"; where the
run files are gone, rebuild them on this assumption: read each run file's `args.scratch`, take
`search/shown.md` for the seed, pull-in and text of each entry, and each
`search/agent-*/report.md` line for its verdict and action.

The suspected mechanism, in one sentence: a `rejected` entry bears on a piece of work only where
the work proposes the design it names again, which a head's reading already shows the searcher.

Re-entry point: the next design discussion that changes what `design@query@seeded-selection`
attaches to a selected head.

### Why it matters

Under `goal@agents-work-without-drift` the search's cost follows the work's scope, and
`design@query@seeded-selection` attaches these entries to every selected head that cites one: a
kind of neighbour that yields 3 act verdicts in 985 graded at the design searches, and 4 in 525 at
the audits, costs every search its words. The session ranked the act verdicts their removal would
lose above the words they cost, on their small size, which no goal ranks; the
neighbouring issues, which cost nine times their words, are a larger share of the same question.

### What would close it

A discussion under `skill@knowledge-architect-design`, at the re-entry point, that keeps the
attached `rejected` entries with these figures stated in `design@query@seeded-selection`, or
removes them, weighing the act verdicts lost against the words saved.
