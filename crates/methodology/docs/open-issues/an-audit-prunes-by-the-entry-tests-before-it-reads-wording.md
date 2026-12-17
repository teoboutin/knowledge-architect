---
kind: todo
---
# A design-record audit could prune by the record gate before it reads wording

## Summary

Compare two-stage pruning and its calibration costs with the current audit plan.

The examples below concern the old installation. References in excerpts are paraphrased.
For exact wording see this filename in the former agent-skills issue register before migration.

The design-record axis of skill “knowledge-architect-project-audit” judges every entry against every
rule in one pass. The owner reported proposing that its default method first judge every head and
`rejected` entry against the entry tests and the recording tests alone, removing what passes none,
and only then read the remaining entries for wording, titles and splits.

## Details

### What

Today decision “design-record-axis” re-applies every rule on design heads, principles and
`rejected` entries to every entry, and its auditors read each entry whole for all of them at once.
The proposed method has two steps: a pruning step, which judges only whether each entry passes an
entry test or a recording test, as decision “entry-test-1-reads-function-and-contract”
and decision “losing-alternatives-filter” read them, and removes the entries that pass
none, as decision “audit-outcomes” lets the session remove them; then the present pass,
over what remains. The owner reported the plan to run the pruning step first on this repository, on
a branch of its own, as `issue@methodology@this-repository-s-heads-await-the-design-record-axis`
records.

### What the pruning of this repository showed

The pruning ran on the branch that also wrote the record gate of decision “record-gate”.
Its measures and its setbacks, read from its commits:

- **Measure.** The first pass, two independent passes of seven agents each, removed 18 heads and
  116 `rejected` entries, in the commit "[all] The pruning removes the design heads and the
  `rejected` entries that fail every entry or recording test". The second pass read 1157 heads and
  `rejected` entries again: both passes found 25 failing every test, an agent briefed to refute each
  removal refuted 3, 3 more were held for the owner because their history showed the owner's ruling
  or argument, and 19 were removed, in the commit "[all] The second pruning pass removes the
  design heads and the `rejected` entries that fail every entry or recording test as the repaired
  tests read them".
- **The tests decided placement, not need.** A removed head's reason moved beside its code or its
  instruction, so the pruning moved text more than it removed it; the record gate now asks whether a
  developer needs the reason at all, and
  `issue@methodology@reasons-the-pruning-moved-into-code-are-not-judged-by-the-record-gate` holds
  the reasons moved.
- **The judges read the tests two ways**: a prohibition as an absence, "cost work" as any count, a
  head restating a decision as its second site. Each disagreement was a defect of the tests, repaired
  before the second pass, which a pass under the first wording could not have shown.
- **Partial `**Relies on:**` lists hid sites from test 2**: the second pass needed a backfill first,
  the commit "[all] The `Relies on` lists gain each item that two independent passes both found a
  premise of its entry's argument", which added 262 items to 206 entries.
- **One rule sent an owner's report and an owner's ranking alike to the owner**: 74 entries went to
  the owner, now judged again under
  `issue@methodology@entries-sent-to-the-owner-await-the-record-gate`; 46 entries kept
  by one judge on a restatement as a second site, under
  `issue@methodology@test-2-counts-restatements-not-yet-judged`.
- **Judges weighed a removal as permanent** until the rules said that the history keeps the entry.
- **Ordering the tests by the first that passes made the judges argue over the costliest one**,
  test 2, whose sites are counted across the record; the gate judged first, then the placement
  tests, gives each judge the cheaper question first.
- **`rg` skips `.claude/` unless given `--hidden`**, so a judge that searched for a statement's
  other sites with it missed the installed copies; a judge's brief names the flag.
- **The verdict that flags the owner's ranking ran only on entries failing otherwise**: heads that
  passed the tests while their text carried a ranking of the owner went unreported.

The shape these suggest: the pruning step judges the record gate first, then the placement tests;
the `**Relies on:**` lists are complete before it; the entries both passes fail go to one agent
briefed to refute each removal; a disagreement between the passes is read first as a possible
defect of the tests. The gate applied again at each update of a statement, per
decision “record-gate”, may make the pruning step needed less often.

### Why it matters

Every entry the pruning step removes is one the costlier step does not read for its wording, its
title or its split: a judgement of one question per entry against a reading of every rule. The
saving against the single pass is not measured: the pruning of this repository measured what it
removed, not what a single pass would have cost.

### What would close it

A decision under skill “knowledge-architect-design” on the axis's method, recorded in
decision “design-record-axis” and the project-audit skill: the pruning step, by the record
gate then the placement tests, made the first step of the default pass, with its rule for an entry
the two readings disagree on, or the single pass kept, with the reason; informed by the lessons
above.
