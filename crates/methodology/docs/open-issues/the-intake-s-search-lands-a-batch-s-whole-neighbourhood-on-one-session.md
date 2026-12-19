---
kind: design
---
# A retrospective intake handles many unrelated findings at once, so its grounding may still load one session beyond one reading

## Summary

The examples below concern the old installation. References in excerpts are paraphrased.
For exact wording see this filename in the former agent-skills issue register before migration.

A retrospective intake receives a batch of files, each holding findings on unrelated subjects, and
grounds them in one record search. The owner reported doubting that one verdict file per cluster
of findings, which the former query decision `occasion-shaped-output` states, is enough, and that the intake may
need a different procedure with more steps to partition its work. The discussion
waits for the first intake run under a text that lets agents establish any item.

## Details

### What

The instances, measured before the verdict shape, as the analyses of the commit "[intake] The
analyses of forty received retrospective files, three outcomes for the owner" record them: the
intake of seventeen files graded 200 entries `bears` and 164 `may-bear`; the intake of forty files 333
and 249, which nine checking subagents read in parts, as
`rejected@methodology@relevance-grades-read-by-the-session` also states; and an intake of thirteen
files, whose session read 64 standing entries whole, about 167 KB, as
decision “one-record-searcher” stated in the tree of the commit "[intake] The analyses of
forty received retrospective files, three outcomes for the owner".

The owner reported, in the design discussion of the record search, that the search suits the design
skill better than the design audit and the intake; the intake may have a deeper problem, since its
nature has it handle many unrelated small problems, so it often ends up covering the whole design
record; one verdict file per subject of the work may not fully solve it, and a significantly
different procedure, with more steps to partition the work, might be needed; the scope of that
discussion stayed limited, to see how the situation improves at the next intake.

The intake of forty-seven files, 2026-11-14, the first run on one verdict file per cluster, as the
commit "[intake] The analyses of forty-seven received retrospective files, five outcomes for the
owner" records it: 184 findings in 120 subjects, and 18 searchers. Several searchers read the files
through an inventory and the findings bearing on their entries rather than whole, so an `unrelated`
verdict rests on that reading. Nine checking agents established items a to h by group of subjects,
against the text of the time, which kept d to h to the session; ten verified and repaired their
drafts; the session decided each outcome. Its workflow file,
2026-11-15-knowledge-architect-intake-forty-seven-files-klarch-workflow, adds that the received files
held 46,922 words, above the search's default bound of 40,000, which the session raised to 90,000,
and that the session's context bore every agent's report.

The partition that the intake's text gives: agents may establish any of the items a to h of
skill “knowledge-architect-retrospective-intake / what-to-establish”, briefed as
skill “knowledge-architect-retrospective-intake / intake-subagents” says, on the session's judgement of
decision “session-carries-its-own-work”, and the session decides each outcome, per
decision “intake-outcome-authority”. The two intakes run under that text, its brief
included, are below. The search itself is not partitioned: every received file is the work of every
searcher.

The intake of twenty files, 2026-11-26, the first run under that text: an inventory and one record
search, then analysts per group of files and fresh verifiers per group, 199 sections; the verifiers
changed four outcomes the analysts drafted; the session carried the cherry-picks of five agents'
branches, one conflict and the owner's rulings into `Outcome` lines, at a context cost its file
calls moderate, each step relying on details the session held from its exchange with the owner (the
workflow file 2026-11-26-knowledge-architect-intake-twenty-files-klarch-workflow, its first
paragraph and its standing answers). Not measured: the context the session spent, in tokens or in
bytes.

The intake of seventy-nine files, 2026-12-07, the second run under that text: 79 received files,
879 items in 190 subjects; the record search read 928 of the record's 1586 entries with 21
searchers, under a bound raised to 150,000 words since the work held 106,014; 14 agents
established items a to h by group and 14 fresh agents verified them; the analyses were assembled
by a script of the session's; the session read every `Outcome` line and the verifiers' reports,
not every section whole. Not measured: the context the session spent.

The same intake's record search had for its work 80 files, the 79 received files of 597,614 bytes
and the cluster file of 118,806 bytes holding 190 subjects, given whole to each of 21 searchers.
Each of the 21 reported that it read the cluster file whole and the received files only at the
passages its entries reached, found by search, and that the search needs splitting, by cluster, by
group of clusters or by Component; so a verdict `unrelated` rests on a cluster summary or a search,
not on the received file. The seed review read the cluster file and the listing alone.

The suspected mechanism, in one sentence: an intake's work is the union of its findings'
neighbourhoods, so whatever the search's shape, everything the batch touches reaches the one session
that holds the batch, or the one work that every searcher reads.

Re-entry point: met at the intake of seventy-nine files, 2026-12-07, by the retrospective of the
intake of twenty files, the first run under the text that lets agents establish any item. The
discussion opens in a session of its own once that intake's branch merges, over a discussion inside
that intake: the owner's ranking of the moment, which no goal ranks.

### Why it matters

An intake whose session cannot carry its grounding judges outcomes on less than the record, against
`goal@coherence-across-contributions`, and spends the main session's context on reading the search exists
to carry in its agents.

### What would close it

A design discussion under skill “knowledge-architect-design”, at the re-entry point, that keeps the
intake's procedure, its items carried by the session or dispatched where it judges a piece runs better apart, with the measured load of that intake, or that
changes how the search, or the reading of its verdicts and of the agents' reports, is partitioned.
