# 2026-12-06-knowledge-architect-consumer-interface-and-thread-slug-klarch-workflow

- **Received file**: 2026-12-06-knowledge-architect-consumer-interface-and-thread-slug-klarch-workflow.md, the workflow file of a retrospective of this repository.
- **Version used**: "knowledge-architect built from its own source: main at `v0.11.0-190-g2c3e6b7a` when the work began; branches `consumer-interface`, then `thread-slug-uncoupled`; tree clean at the start.".
- **Analysed against**: main at `v0.11.0-412-g5c7aed39`.
- **The search's verdicts on the sections this file holds**:

  - `design@agent-skills@shared-text-fragment`: constrains, respect.
  - `design@agent-skills@rejected-citation-direction`: constrains, respect.
  - `design@agent-skills@entry-slug-unrelated-to-its-thread` (seed): constrains, respect.
  - `rejected@agent-skills@thread-slug-is-entry-id` (seed): constrains, respect.
  - `goal@agents-work-without-drift`: constrains, respect.
  - `design@agent-skills@report-written-through-the-shell` (seed): conflicts, check-reversal.
  - `design@query@worklist-writes-and-verifies-the-reports`: conflicts, check-reversal.
  - `goal@tasks-a-tool-does-better-are-the-tool-s`: constrains, respect.
  - `issue@query@a-searcher-fills-its-report-by-a-script-of-its-own` (seed): touches, respect.
  - `design@agent-skills@module-split-guidelines`: constrains, respect.
  - `design@agent-skills@code-split-scout` (seed): constrains, respect.
  - `goal@the-workflow-leads-to-better-code`: constrains, respect.
  - `goal@projects-are-split-into-modular-units`: constrains, respect.

## reversal-check-partial-rewrite: the reversal check is written for a head replaced whole

Members: 2026-12-06-knowledge-architect-consumer-interface-and-thread-slug-klarch-workflow W1.

- **a. What it says.** `skill@knowledge-architect-decision-recording@reversal-check` states what a
  reversal owes for one shape, a successor that replaces the incumbent. Occurrence 1: d9b0fb52, on
  main, rewrote in place the head now recorded as `rejected@agent-skills@thread-slug-is-entry-id`,
  "one thread to several entries", and kept the tie of a thread's slug to one entry, whose premise
  the rewrite had defeated; three passes of the decision-record axis passed it, and a later session
  removed the head on the owner's direction. Occurrence 2: a branch removed a head with nothing
  built in its place, and the session, its implementer and the session again cited the new
  `rejected` entry from a neighbouring head, until two reviewers pointed to
  `design@agent-skills@losing-shape-test` and a head of absence was written in a repair. The file
  proposes one sentence at the head of the check's list naming three shapes, whole, in part,
  removed: a kept statement is argued again against the defeated premise, and a removal's entry is
  cited by a head of absence; 1 instruction added, 0 removed.
- **b. Whether it still applies.** At `v0.11.0-190-g2c3e6b7a` and on main,
  `path@agent-skills@fragments/reversal-check.md` is the same text. Its second bullet, line 29 on
  main: "The incumbent's head now states something false, so the minimum is rewriting it, or
  replacing it by the successor's head where the successor goes to another Component." Its bullet on
  the `rejected` home, line 38, ends "and cite it from the new head." The bullet on dependants reads
  "A head or a principle whose `**Relies on:**` list names the incumbent stands on it: its argument
  is argued again against the successor, not only its reference re-pointed." Nothing asks the same
  of what a rewritten head keeps, and "cite it from the new head" names no citer where no head is
  built. It applies.
- **c. Whether it is already recorded.** No issue records it. The search gives
  `design@agent-skills@shared-text-fragment` `constrains, respect`: the edit is made once in the
  fragment; `design@agent-skills@rejected-citation-direction` `constrains, respect`: "A design
  rejected with nothing built in its place is cited by a head of absence, per
  `design@agent-skills@losing-shape-test`"; `goal@agents-work-without-drift` `constrains, respect`.
  The light verdict whose unanswered demand carried occurrence 2 is an instance of
  `issue@agent-skills@a-light-verdict-s-demand-can-be-left-unanswered`, analysed with that cluster.
- **d. Its kind.** Occurrence 1: a defect of the text, unclear: the second bullet's reason, a head
  that states something false, covers a kept statement whose premise is defeated, but its words,
  "the minimum is rewriting it", are met by a rewrite of any part, and three reviewer passes read
  them so. Occurrence 2: a defect of the text in its last clause, "cite it from the new head", which
  names a citer a removal does not have, while the table of
  `skill@knowledge-architect-decision-recording@losing-alternatives` gives the head of absence; the
  clause sent three writers to the nearest new head.
- **e. Its scope.** The installed fragment, hosted by the decision-recording skill and the
  decision-record reviewer. It reverses no head: the edits state what
  `design@agent-skills@rejected-citation-direction` and the bullet's own reason already decide.
- **f. A better fix.** The file's sentence adds an instruction at the head of the list. The nearer
  fix rewords the two clauses where each case is met: the second bullet states that the rewrite
  keeps no statement whose premise the successor defeats, which is its reason applied to the part,
  and the citation clause names the head of absence where nothing is built, a pointer to the table.
  0 instructions added, 0 removed. The file's rival, no change, loses on the file's own fact: in
  occurrence 1 three reviewer passes and in occurrence 2 three writers read the words one way.
- **g. Its route.** A text edit of the installed fragment, whose design is settled by
  `design@agent-skills@rejected-citation-direction` and the bullet's reason:
  `path@agent-skills@CLAUDE.md`, "Editing an installed skill or agent".
- **h. The proposal.** Handle now: the two rewordings in the fragment. The exact edit is in the
  edits file.

Default: handle now: the second bullet and the citation clause of the reversal check reworded in its fragment.
Outcome: decided by the session: handle now, two rewordings of `path@agent-skills@fragments/reversal-check.md`. Ground: the second bullet's reason, a head that states something false, already covers a kept statement whose premise fell, and `design@agent-skills@rejected-citation-direction` already gives a removal's entry a head of absence; the rewordings carry those intents into the words three reviewer passes and three writers read otherwise, adding no instruction.

## searcher-fills-report-by-script: record searchers fill their reports by scripts of their own

Members: 2026-12-06-knowledge-architect-consumer-interface-and-thread-slug-klarch-workflow C2.

- **a. What it says.** In two record searches of the session, 7 of 13 searchers, then 7 of 9, left a
  `fill.py` in their directories, one also a `fix.py`, counted with a `find` over the two search
  directories; whether the others rewrote the file whole is not established. Both searches passed
  `worklist --verify`. The file cites
  `issue@query@a-searcher-fills-its-report-by-a-script-of-its-own` and proposes the issue's own
  closing condition; 0 instructions.
- **c. Whether it is already recorded.**
  `issue@query@a-searcher-fills-its-report-by-a-script-of-its-own`, kind `todo`, records the
  behaviour with instances up to the intake of 2026-11-25; this session, on a tree at
  `v0.11.0-190-g2c3e6b7a`, is not among them. The search gives the issue `touches, respect`. It
  gives `design@agent-skills@report-written-through-the-shell` and
  `design@query@worklist-writes-and-verifies-the-reports` `check-reversal`, and
  `goal@tasks-a-tool-does-better-are-the-tool-s` an owner question on which recurring hand tasks the
  owner takes in; each bears on a fix, and this file proposes none beyond the issue's.
- **h. The proposal.** Add the instance to the issue. Whether the owner takes the task in is the
  issue's own closing condition, "Or the owner's ruling that the filling stays by hand", left to the
  design discussion it names.

Default: open an issue: the instance added to `issue@query@a-searcher-fills-its-report-by-a-script-of-its-own`.
Outcome: decided by the session: open an issue, the instance added to `issue@query@a-searcher-fills-its-report-by-a-script-of-its-own`. Ground: the behaviour is recorded there, and the file brings a new instance and no new proposal.

## scout-weighs-non-code-files: the code-split scout weighed a changelog and a skill's source as modules

Members: 2026-12-06-knowledge-architect-consumer-interface-and-thread-slug-klarch-workflow S-rule-too-strict, 2026-12-06-knowledge-architect-review-rounds-milestone-klarch-workflow S-rules-strict.

- **a. What it says.** Under the standing question on rules too strict: the code-split scout weighed
  the size of a changelog as a split signal, the owner ruled a changelog no subject of the scout,
  and the session opened an issue, "so no finding"; and the scout weighed a skill's source as a
  module, "recorded as an issue of the project". Neither proposes anything.
- **b. Whether it still applies.** Both issues were closed, and the scout repaired, by fd460e3c, on
  main, "[agent-skills] The code-split scout weighs Rust source files, Rust modules and crates, and
  no other file the work writes into", whose message says it closes the issue on the scout weighing
  the size of a changelog and the issue on the scout weighing a skill's source as a module, "deleted
  here". On main, `path@agent-skills@content/agents/code-split-scout.md` reads: "Every other file
  the work writes into, such as a document, a design home, a changelog, a skill, an agent or a
  manifest, is no unit: weigh none of them, and report none of them as a unit." The search gives
  `design@agent-skills@code-split-scout` `constrains, respect`, quoting "**No document is a
  unit.**".
- **h. The proposal.** No change: already repaired in fd460e3c.

Default: no change, already repaired in fd460e3c.
Outcome: decided by the session: no change, already repaired in fd460e3c. Ground: that commit states the scout's units in Rust terms, makes every other file no unit, and deletes the two issues the files opened.

## reword-has-no-command: rewording an older commit's message is carried by a hand-written script

Members in this file: S-mechanical-tasks. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice.

## installed-file-change-answers: the answers on an installed file changed

Members in this file: S-installed-file-changed. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## caught-slips-tally: the answers on caught slips of the received files, tallied by instruction

Members in this file: S-caught-slips. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## references-without-backticks-answers: the answers on a reference written without backticks

Members in this file: S-reference-no-checked-form. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## agent-could-carry-answers: the answers on work an agent could have carried

Members in this file: S-agent-could-carry. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## agent-unfinished-answers: the answers on an agent that came back unfinished

Members in this file: S-agent-unfinished. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## conclusion-wrong-answers: the answers on a returned conclusion that proved wrong

Members in this file: S-wrong-conclusion. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## review-cost-answers: the review-cost counts of every received workflow file

Members in this file: S-review-cost. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## tools-set-up-answers: the generic part of each tool or procedure the sessions set up

Members in this file: S-tool-procedure. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## transcript-unrecognised-record-types: the transcript reader names harness types it does not class

Members in this file: C1. The cluster is analysed in the analysis of 2026-11-26-thaum-casting-announced-costs-slice-klarch-workflow.

## light-verdict-demand-unanswered: a light verdict's demand is left unanswered until a review finds it

Members in this file: W2. The cluster is analysed in the analysis of 2026-11-27-knowledge-architect-cargo-reader-slice-klarch-workflow.

## seed-review-misses-outside-selection: entries outside the selection that the seed review did not pull in

Members in this file: S-missed-entry. The cluster is analysed in the analysis of 2026-12-05-knowledge-architect-local-instruction-file-klarch-workflow.

## rust-edit-without-development-skills: Rust edits made inside another task without the development skills

Members in this file: S-project-skill-missed. The cluster is analysed in the analysis of 2026-12-05-knowledge-architect-split-reach-rule.
