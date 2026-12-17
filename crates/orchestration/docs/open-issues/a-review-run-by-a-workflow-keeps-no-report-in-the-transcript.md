---
kind: todo
---
# Do transcript reviewers see all independent reports and dispositions?

## Summary

Check that reports and dispositions reach the closing reader even across interruptions. See `design@methodology@review-axes`.

The examples below concern the old installation. References in excerpts are paraphrased.
For exact wording see this filename in the former agent-skills issue register before migration.

decision “reviewer-returns-its-report-whole” has a reviewer return its report whole as
text so that the session's transcript holds the other axes' findings for the transcript reviewer.
A review whose reviewers a workflow dispatches returns their text to the workflow's script, not to
the session, and the script's own return, or the notice that carries it, is what the transcript
holds. The installed review skill says nothing of a review run so.

## Details

### What

The owner took in automated review dispatch at intake of the forty-seven files.
The session of 2026-11-13 ran eleven axes in separate worktrees. A later manual
dispatch (2026-12-06, code-split scout, C1) replaced TARGET inside CARGO_TARGET_DIR
while preparing seven briefs. All seven reviewers repaired their exports. Verify
that structured dispatch preserves both assignment data and the reports that
manual sessions could read in their own transcripts.

The instance: the review before the merge of the branch that gave reviewers their own report files
ran its ten axes, then the eight a repair owed, each as one workflow whose script returned
`{axis, returned: 'yes'}` per axis. The completion notices held those lists alone; the session read
each reviewer's report from its file, a tool result, which `klarch transcript show` drops unless
given `--tools`. The transcript reviewer found it, reading the extraction with `--tools`.

A related case: a workflow whose script returns the reviewers' texts joined can reach the session
cut, its notice ending "truncated <n> chars", as the record search of the same branch returned.

The premise it defeats in that branch's record: the ground of a premortem cause dropped on the
doubt's weight, "the owner sees each report returned in the session".

A second instance, from the other side: at a review before the merge of 12 axes in a project that
uses the workflow, every reviewer returned its whole report as text beside its file, at roughly
1 000 to 3 000 words each, and the dispatching session needed one line per finding; the transcript
reviewer read the report files as well as the transcript (W2 of
2026-11-13-thaum-long-draw-klarch-workflow). Its proposal, that a reviewer return its verdict line,
its finding count and the report's path while the transcript reviewer's brief lists the report
files, is the rival decision “reviewer-returns-its-report-whole” defeated, with this
issue's second closing shape added: closing the issue by that shape would also decide whether a
reviewer still returns its report whole, and weigh the context the returned reports fill.

A third instance, in this repository: the branch on the gates for Windows and macOS, 2026-11-25,
returned 23 reports whole, about 316 KB, which the session read and the repairing fork read again;
its proposal is the same rival, the reviewer returning its path, its finding count and its two
closing sections while the transcript reviewer reads the files (W5 of
2026-11-25-knowledge-architect-windows-and-macos-gates-klarch-workflow). The intakes of forty-seven
files, 2026-11-14, and of the items divided by judgement, 2026-11-25, report the same weight: the
first for agents other than reviewers, 18 searchers' and 20 checking and verifying agents' reports
relayed through the session; the second for six reviewers' reports, which the session reconciled
itself, and the search's light lines, about 30,000 tokens, which it read (the standing answers of
2026-11-15-knowledge-architect-intake-forty-seven-files-klarch-workflow and
2026-11-25-knowledge-architect-intake-items-divided-klarch-workflow).

A fourth instance, through a workflow in a project that uses the workflow: a record search of five
agents and a review batch of seven axes ran through the harness's workflow tool, and their reports
reached the session through a journal file, which `transcript show` does not print; the transcript
reviewer read the reviewers' report files and the commit messages instead, and said it could not
check their outcomes against the transcript (C2 of
2026-12-01-ventus-setup-to-protocol-design-klarch-workflow). Its proposal: `transcript` reads a
saved workflow's journal, or says in its header that such reports are not shown.

The same loss by another path, an agent dispatched by a subagent: in the first slice of the per-crate
changelogs, 2026-11-26, three dispatched agents each dispatched a checking auditor, as
skill “knowledge-architect-planning / cutting-steps-and-slices” asks of a step that creates or
retitles a head; the auditors' reports reached only their dispatchers, whose own reports summarised
the verdicts, one leaving a verdict to the session, and the transcript reviewer reported that it
could not review them (W3 of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow).
Its proposal: an agent that dispatches a checking auditor includes the auditor's report whole in its
own report; one instruction added. Its nearest rival, the transcript reviewer reading the subagents'
transcripts, it judged unavailable, while `transcript show --subagents` prints each subagent file
attached to the session, and the reader places an agent dispatched from another subagent's file
among the session's subagents, per its comment in `path@transcript@src/reader/corpus.rs`; no run over that
session shows it. The transcript reviewer's extraction, as its agent states it, passes `--full` and
no `--subagents`.

Four sessions of this repository report the same weight, in their answers on work an agent could
have carried, from the retrospective files received at the intake of seventy-nine files:

- the branch that made a slip caught before the merge no finding, 2026-11-30: about 30 reports of
  reviewers, auditors, searchers, an assembler, three repairers and an implementer, each received
  whole as a message and read to route its items, which spent most of the session's context
  (2026-11-30-knowledge-architect-retrospective-slips-klarch-workflow);
- the branch of `transcript show --redact`, 2026-11-30: the reports of eighteen reviewers, "each
  returned whole as the review skill asks", filled most of the session's context
  (2026-11-30-knowledge-architect-transcript-redact-klarch-workflow);
- the branch of six issue fixes, 2026-12-05: the nine round-1 reports took the largest share of the
  session's context (2026-12-05-knowledge-architect-six-issue-fixes-klarch-workflow);
- the branch of four small issues, 2026-12-06: four rounds of re-review reports passed through the
  main context, which cost context the exchange with the owner did not need
  (2026-12-06-knowledge-architect-four-small-issues-klarch-workflow).

None of the four proposes a change.

### Why it matters

The transcript reviewer is the one axis that can see whether the other axes' findings were acted on,
per decision “transcript-review-last-before-merge”, and it reads them as messages of the
transcript. A review run by a workflow leaves it the files alone, which a later session may not
have kept.

### What would close it

The review skill states how a review dispatched by a workflow, and a report that reaches only a
dispatching subagent, deliver each report to the transcript; or the transcript reviewer's brief
names the report files and its definition reads them; or the transcript reviewer extracts the
subagents' files with `--subagents`, or `transcript` prints a workflow's journal; chosen under
skill “knowledge-architect-design”.
