---
kind: todo
---
# A record searcher fills its report by a script or a whole rewrite of its own

## Summary

`klarch worklist --out` writes each searcher a `report.md` with one line per entry, each to be
filled with a grade, a relation and a reason. No searcher of one search edited the lines one by
one: each wrote a script, or rewrote the whole file from a heredoc. Filling the report is a
mechanical task the installed workflow asks of every searcher, and no command does it.

## Details

### What

The instance: the search of the whole record at the grounding of the design discussion that wrote
`goal@tasks-a-tool-does-better-are-the-tool-s`, ten agents, each given 76 to 96 entries
to grade. Read in the reports the agents returned:

- five agents wrote a script that reads a table of grades they wrote first, a heredoc of tab-separated
  lines or a Python dictionary, and writes each grade into its line of `report.md`;
- five agents rewrote `report.md` whole from a heredoc holding every line;
- two of the five scripts failed on their first run and were repaired: one stopped on an entry its
  table lacked and wrote nothing, and one matched only the lines that carry a seed mark, so it left
  the other lines blank until a second run.

The report's line shape was then `- <reference> | grade: | relation: | reason:`, with a seed field
between the reference and the grade where the entry is or cites a seed. It is now
`- <reference> | verdict: | against: | action: | owner-question: | quote: | reason:`, after the
same seed field, per `design@query@worklist-writes-and-verifies-the-reports`, and still filled line
by line.

A further instance: the search at the design audit of the spec revising the rules for splitting a
project into Components, 19 agents. One wrote a script of its own, `grades.py`, and said so in its
report. Nine said that the harness refused an edit of their report; eight of them returned the filled
report as text, which the dispatching session wrote into the files by a script of its own.

Another: the search at the design audit of the slice that created the git Component, 19 agents.
Read in their reports: at least twelve rewrote `report.md` whole from a heredoc, and one of them said in
its report that this was a further instance of this entry; the others filled it by the edit tool.
The check `worklist --verify` passed on the second run, after two agents repaired a line each.

Further instances, from retrospective files received at the intake of 2026-11-07:

- the session that planned the development milestone, 2026-11-01: the searchers filled their
  reports by scripts of their own;
- the slice that created the `model` Component, 2026-11-04: most searchers wrote a script;
- the slice that put the `cli` Component on top, 2026-11-06: several of the 22 searchers said they
  wrote a fill script;
- a search in thaum, a project that installs the workflow, 2026-11-02: most of 14 searchers filled
  their report by a heredoc script from a list of grades they had decided first, and one script
  graded `unrelated` an entry its list had left out, which `--verify` then refused;
- another search in thaum, 2026-11-02: two searchers whose edit of their `report.md` the harness
  refused returned the report as text, and the session extracted the fenced report by a script
  before `--verify`.

Further instances, from retrospective files received at the intake of 2026-11-14:

- three sessions of this repository, 2026-11-11 and 2026-11-12, on trees from `v0.9.0-304` to
  `v0.9.0-360`: in one, every searcher filled its report by a script or a whole rewrite; in
  another, most searchers of its first search wrote a quotation checker of their own, and those of
  its second search, once `worklist --check` was built, looped on it and still filled their lines
  by scripts; in the third, several of 36 searchers wrote `fill.py`, `fix.py` or `fixq.py` to fill
  their report and to extend each quotation to whole words, the repair of
  `issue@query@a-quotation-cut-from-its-punctuation-is-refused-as-out-of-order`;
- a fourth session, 2026-11-11: one searcher's script overwrote the preamble of its report, which
  the check does not read, so nothing was refused.

The search at the design discussion on the gates on Windows and macOS, 2026-11-25, 23 agents: a script
of its own stands in the directory of each, named `fill.py` or `fill2.py` in 22 of them.

The search at the change of the retrospective intake's division of its items, 2026-11-25, 23 agents:
a script of the searcher's own, `fill.py`, stands in the directory of 21 of them, with a second,
`fix.py` or `ext.py`, in several, to extend quotations.

The two searches of the session that planned the milestone on the consumer interface and removed
the head on thread slugs, 2026-12-06, on a tree at `v0.11.0-190-g2c3e6b7a`, C2 of
2026-12-06-knowledge-architect-consumer-interface-and-thread-slug-klarch-workflow: 7 of 13
searchers, then 7 of 9, left a `fill.py` in their directories, one also a `fix.py`, counted with
`find <search> -name '*.py'` over the two search directories. Whether the others rewrote the file
whole is not established. Both searches passed `worklist --verify`.

The harness's edit tool replaces one exact string per call, so filling a report of 90 lines by it
costs 90 calls. Not established: whether another harness offers a cheaper edit.

### Why it matters

Each searcher builds the same tool again, and a script that misses a line leaves it blank, which
`worklist --verify` reports, at the cost of another dispatch. It is a task of the kind
`goal@tasks-a-tool-does-better-are-the-tool-s` gives the published checker.

### What would close it

A form in which a searcher records its grades without writing a script, read by
`worklist --verify` as the reports are today, with its shape argued under
`skill@knowledge-architect-design`: for instance a file of one line per graded entry that
`--verify` reads in place of the filled skeleton. Or the owner's ruling that the filling stays by
hand, recorded in the commit that deletes this entry.
