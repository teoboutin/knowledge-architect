# 2026-12-01-thaum-invariant-checks-klarch-workflow

- **Received file**: 2026-12-01-thaum-invariant-checks-klarch-workflow.md, the workflow file of a retrospective of a project that installs the workflow.
- **Version used**: "knowledge-architect checker pinned at `0.10.0`.".
- **Analysed against**: main at `v0.11.0-412-g5c7aed39`.
- **The search's verdicts on the sections this file holds**:

  - `design@agent-skills@seeds-name-decisions`: conflicts, check-reversal.
  - `design@agent-skills@record-searched-before-the-work`: conflicts, check-reversal.
  - `rejected@agent-skills@slice-audit-seeded-by-the-milestone` (pull-in): brings-back, new-argument-needed.
  - `design@agent-skills@milestone-split-by-lifetime` (seed): conflicts, check-reversal.
  - `design@query@seeds-from-the-plan-s-decided-section` (seed): conflicts, check-reversal.
  - `rejected@agent-skills@milestone-holds-every-slice-design`: constrains, respect.
  - `design@transcript@cut-text-reported` (seed): conflicts, check-reversal.
  - `issue@transcript@a-persisted-tool-result-is-named-in-no-header` (pull-in): touches, respect.
  - `design@agent-skills@transcript-extraction-is-the-checker-s`: constrains, respect.
  - `design@agent-skills@agent-reports-relayed` (seed): constrains, respect.

## seeds-from-for-slice-audit: a slice's design audit seeded from a spec that held no decided section

Members: 2026-12-01-thaum-invariant-checks-klarch-workflow W2,
2026-12-01-thaum-invariant-checks-klarch-workflow C4,
2026-12-01-thaum-invariant-checks-klarch-workflow S-project-skill-missed,
2026-12-01-thaum-invariant-checks-klarch-workflow S-script-or-hand,
2026-12-01-ventus-protocol-slice-1-klarch-workflow W1, 2026-12-01-ventus-protocol-slice-1-klarch-workflow C1,
2026-12-02-thaum-invariant-checks-slice-2-klarch-workflow C1.

- **a. What it says.** Three sessions, in two projects, ran a slice's design audit with
  `--seeds-from` the slice's spec, as point 2 of
  `skill@knowledge-architect-planning@working-a-slice` said, and the option seeded nothing, or
  missed entries: a slice's spec owed the five sections of its entry and no "What is already
  decided", and the entries the milestone's discussion judged against several slices' threads lived
  in the milestone document. The sessions passed the seeds by hand or by a script parsing the
  milestone's table; one missed two entries, which its transcript review found. The proposals: point
  2 names the milestone document for a slice; `--seeds-from` given a slice's spec reads its
  milestone's section; or a new option seeds the milestone's rows that name given threads.
- **b. Whether it still applies.** Repaired on main, after the three files' version, 0.10.0. At
  `v0.10.0`, the planning skill read "A slice's spec owes the five sections of its entry instead",
  and point 2 "`--seeds-from` the slice's spec". On main,
  `path@agent-skills@content/skills/planning/SKILL.md` reads "A slice's `README.md` owes the five
  sections of its entry instead, and carries of the sections below only those its slice fills, "What
  is already decided" where the slice has entries to seed its audit's search", wording that entered
  with f93bc0d9, `v0.10.0-7`, released in 0.11.0. The landing of a slice also writes, since
  935c3562, `v0.11.0-388`, on main and not yet released, "to each later slice's spec, in its own
  "What is already decided", the heads it builds on that the spec does not cite yet, since that
  section seeds its audit". So the seeds a slice's audit needs, those of entries several slices
  share included, sit in the slice's own section, which `seedsFrom` reads.
- **c. Whether it is already recorded.** The search gives
  `rejected@agent-skills@slice-audit-seeded-by-the-milestone` as `brings-back, new-argument-needed`
  against the first proposal, seeding a slice's audit from its milestone's decided section, which
  lost on the entries it seeds with no element of the slice meeting them: about 110 of 125 in a
  slice of thaum. `design@query@seeds-from-the-plan-s-decided-section` reads "a slice's `README.md`
  holds a section of its own, so a slice's audit is seeded from its own decisions", and is given
  `conflicts, check-reversal`, as are `design@agent-skills@milestone-split-by-lifetime`,
  `design@agent-skills@seeds-name-decisions` and
  `design@agent-skills@record-searched-before-the-work`: no change is proposed here, so none is
  reversed.
- **h. The proposal.** No change: already repaired by f93bc0d9, with 935c3562 for the heads a later
  slice builds on. The option reading the milestone's rows by thread is not needed while each
  slice's own section holds its seeds.

Default: no change, already repaired.
Outcome: decided by the session: no change, already repaired by f93bc0d9 and 935c3562. Ground: on main a slice's `README.md` carries the "What is already decided" its audit is seeded from, per `design@query@seeds-from-the-plan-s-decided-section`, and the milestone's section as a seed source lost, per `rejected@agent-skills@slice-audit-seeded-by-the-milestone`.

## transcript-full-omits-cut-text: `transcript show --full` does not inline a result the harness cut

Members: 2026-12-01-thaum-invariant-checks-klarch-workflow C3.

- **a. What it says.** The header of `transcript show` listed three injected results the harness
  cut, each with the path of the task output that holds the whole; `show --full` does not inline
  them, so both transcript reviewers read those files by hand. The file proposes "`show --full`
  inlines the output file where it still exists, or prints its path at the cut point".
- **b. Whether it still applies.** As built, and as decided. At `v0.10.0`, the file's version, and
  on main, `design@transcript@cut-text-reported` has every header name each cut "with the file the
  harness names as holding it whole, which the reader does not read". The second proposal already
  holds: `print_entry` in `path@transcript@src/command.rs` prints every line of an entry under
  `--full`, and the harness writes its marker "on a line of its own, `... (truncated <N> chars)`,
  with `, full result in <path>` before the parenthesis closes", as the head quotes it, so the path
  is printed at the cut point, besides the header's line for it.
- **c. Whether it is already recorded.** Yes, as the rival the head rejects: "The nearest rival,
  `show` printing the file the path names, reads outside the transcript directory
  `design@transcript@transcript-directory-resolution` resolves, in the harness's temporary task
  directory, where the file may be gone when the reviewer reads; told of the cut and the path, the
  reviewer reads the file where it exists." The search gives the head `conflicts, check-reversal`.
  The file brings no new argument against that reason: its reviewers read the files where they
  existed, which is what the head intends.
  `issue@transcript@a-persisted-tool-result-is-named-in-no-header`, `touches, respect`, covers
  another form of cut, the persisted tool result, and records the same rival.
- **h. The proposal.** No change: the inline rival is rejected by the head on a reason the file does
  not defeat, and the path is already printed at the cut point.

Default: no change, already recorded.
Outcome: decided by the session: no change, already recorded in `design@transcript@cut-text-reported` as its rejected rival. Ground: the head's reason, a file outside the transcript directory that may be gone when read, stands undefeated by the file, and `show --full` prints the marker's line, which names the path.

## installed-file-change-answers: the answers on an installed file changed

Members in this file: S-installed-file-changed. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## caught-slips-tally: the answers on caught slips of the received files, tallied by instruction

Members in this file: S-primer-rule-absent. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## references-without-backticks-answers: the answers on a reference written without backticks

Members in this file: S-no-backticks. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## code-rules-too-strict-answers: the answers on a rule about code, tests or splits too strict

Members in this file: S-rule-too-strict. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## conclusion-wrong-answers: the answers on a returned conclusion that proved wrong

Members in this file: S-wrong-conclusion. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## review-cost-answers: the review-cost counts of every received workflow file

Members in this file: S-review-cost. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## search-misses-later-work: entries that bore on a part of the work added after the record search

Members in this file: S-missed-entry. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-intake-twenty-files-klarch-workflow.

## report-file-redirect-for-every-dispatch: the shell write of a report file reaches reviewers only

Members in this file: S-agent-unfinished. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-per-crate-changelogs-klarch-workflow.

## transcript-unrecognised-record-types: the transcript reader names harness types it does not class

Members in this file: C2. The cluster is analysed in the analysis of 2026-11-26-thaum-casting-announced-costs-slice-klarch-workflow.

## searcher-dispatch-shape: each session scripted the searchers' fan-out

Members in this file: W1, S-agent-could-carry, S-tools-set-up. The cluster is analysed in the analysis of 2026-11-26-thaum-casting-announced-costs-slice-klarch-workflow.

## proposal-net-counts: each file's net count of instructions its proposals add

Members in this file: N. The cluster is analysed in the analysis of 2026-11-26-thaum-casting-modes-slice-klarch-workflow.

## quotation-check-punctuation: quotations cut beside punctuation refused, and repaired by script

Members in this file: C1. The cluster is analysed in the analysis of 2026-11-27-thaum-cost-parts-klarch-workflow.
