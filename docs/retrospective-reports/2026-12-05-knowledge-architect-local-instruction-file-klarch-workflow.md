# 2026-12-05-knowledge-architect-local-instruction-file-klarch-workflow

- **Received file**: 2026-12-05-knowledge-architect-local-instruction-file-klarch-workflow.md, the workflow file of a retrospective of this repository.
- **Version used**: "knowledge-architect is built from its own source. The session started from the main commit described as `v0.11.0-108-g9130c092`, worked on the branch `local-instruction-file`, and the tree held no uncommitted changes.".
- **Analysed against**: main at `v0.11.0-412-g5c7aed39`.
- **The search's verdicts on the sections this file holds**:

  - `rejected@agent-skills@head-split-by-different-nearest-rivals`: brings-back, new-argument-needed.
  - `issue@agent-skills@a-review-repair-writes-heads-unchecked-and-its-re-reviews-chain` (seed): trigger-met, rule-before-work.
  - `design@agent-skills@confirmed-finding-never-left-to-judgement` (seed): constrains, respect.
  - `design@agent-skills@one-home-for-head-rules`: constrains, respect.
  - `design@agent-skills@one-decision-per-head` (seed): constrains, respect.
  - `rejected@agent-skills@two-readings-left-to-judgement`: constrains, respect.
  - `design@agent-skills@shared-text-fragment`: constrains, respect.
  - `design@agent-skills@instruction-record-is-minimal`: constrains, respect.
  - `design@agent-skills@no-two-installed-instructions-contradict`: constrains, respect.
  - `goal@design-is-recorded-with-its-arguments`: constrains, respect.
  - `design@agent-skills@search-reads-a-selection` (seed): conflicts, check-reversal.
  - `design@agent-skills@seed-review` (seed): conflicts, check-reversal.
  - `rejected@agent-skills@whole-record-search` (pull-in): brings-back, new-argument-needed.
  - `design@agent-skills@conformance-axis-owed-at-a-searched-merge`: constrains, respect.
  - `design@agent-skills@retrospective-asks-about-missed-entries`: constrains, respect.
  - `design@query@seeded-selection`: constrains, respect.
  - `rejected@query@component-selection`: constrains, respect.
  - `issue@query@no-command-searches-the-entries-or-lists-an-audit-s-work`: touches, respect.
  - `goal@records-reach-their-reader`: constrains, respect.

## parameter-rival-split-reading: the clause on a parameter with a rival of its own read two ways

Members: 2026-12-05-knowledge-architect-local-instruction-file-klarch-workflow W1.

- **a. What it says.** Two fresh decision-record reviewers read one head on successive rounds; the
  first judged a parameter with its own measured rival worth decision lines in the commit message,
  "not a split", the second read the same sentence as requiring a split of three statements. The
  sentence: "A rule's exception, its parameter and its delivery belong to its head, since none
  means anything without the rule, unless one loses to a nearest rival of its own." It lifts the
  exception without saying what follows. Cost: one more review round, one repair commit, two heads.
  Proposal: add "it is then a decision of its own, by the next sentence" (a rewording, adds 0).
- **b. Whether it still applies.** No: the clause is gone. At the file's start, `v0.11.0-108`, the
  head shape fragment held it, line 82: "A rule's exception, its parameter and its delivery belong
  to its head, since none means anything without the rule, unless one loses to a nearest rival of
  its own." On main, the partition step of `path@agent-skills@fragments/decision-partition.md`,
  lines 8 to 10: "A rule's exception (a case the rule does not cover), its parameter (a value the
  rule takes) and its delivery (where the rule is stated or applied) belong to its head, since none
  means anything without the rule." A search for "unless one loses to a nearest rival" over
  `path@agent-skills@fragments/` and `path@agent-skills@content/`, each file's line breaks joined,
  returns nothing. The change is b5e7544b (`v0.11.0-361`), "[agent-skills] Step 4 of slice 1 of the
  milestone on review rounds: the test of one decision, stated once in the partition fragment",
  whose message says: "a rule's exception, parameter and delivery always with its head ... the
  clause "unless one loses to a nearest rival of its own" and "share no premise" are gone". The
  head the harvest 7c6232b5 (`v0.11.0-368`) rewrote, `design@agent-skills@one-decision-per-head`,
  names the defect: the replaced test's "words read two ways ... three of them over the exception
  clause, since every parameter has a rival value", and the new test "admits no reading under which
  a parameter splits from its rule", a clause the review repairs 6e40464b (`v0.11.0-369`) added.
- **c. Whether it is already recorded.** The verdicts on the file's proposal, `brings-back` on
  `rejected@agent-skills@head-split-by-different-nearest-rivals` and `trigger-met` on
  `issue@agent-skills@a-review-repair-writes-heads-unchecked-and-its-re-reviews-chain`, concern a
  rewording of the head rules that no outcome here writes; that issue's re-entry point takes its
  section in the cluster goal-owed-by-every-ground of this batch.
- **h. The proposal.** No change: the sentence that read two ways is replaced by a test with one
  reading. Held by the session.

Default: no change, already repaired.
Outcome: decided by the session: no change, already repaired by b5e7544b. Ground: the partition step on main keeps a rule's parameter in its head unconditionally, the clause both reviewers read is removed, and `design@agent-skills@one-decision-per-head` argues the defect this file reports.

## seed-review-misses-outside-selection: entries outside the selection that the seed review did not pull in

Members: 2026-12-05-knowledge-architect-local-instruction-file-klarch-workflow S-search-missed,
2026-12-05-knowledge-architect-one-bounded-path-klarch-workflow S-search-missed,
2026-12-05-knowledge-architect-six-issue-fixes-klarch-workflow S-missed-entry,
2026-12-05-knowledge-architect-worktree-pool-spec-klarch-workflow S-missed-entry,
2026-12-06-knowledge-architect-consumer-interface-and-thread-slug-klarch-workflow S-missed-entry,
2026-12-06-knowledge-architect-plan-documents-thinning-klarch-workflow S-search-missed.

- **a. What it says.** Six answers to the retrospective's question on entries the record search
  missed, all of this repository, from sessions whose search read a selection. They name eleven
  entries outside the search's selection that bore on the work and that the seed review did not pull
  in: the head on audit outcomes (local-instruction-file);
  `design@agent-skills@host-lists-are-the-session-s`, left out by all three searches of the branch
  (one-bounded-path); a model head stating that a cause's texts belong to the library that finds the
  cause, and the rejected design it cites (six-issue-fixes); an issue on a mutant's build left in
  the target directory, an issue on the publish order spelled by hand, and a head on where a printed
  path is spelled (worktree-pool-spec); the head then on a thread's slug given to a decision's
  entry, now `rejected@agent-skills@thread-slug-is-entry-id`, and the issue whose re-entry point
  named any design discussion that opens a thread on an existing head
  (consumer-interface-and-thread-slug); the root head naming which printed forms are in the consumer
  interface, and the transcript crate's head restating it (plan-documents-thinning). A
  design-conformance or decision-record reviewer found each, labelled "left out by the search" where
  the file says so. Two answers give the seed review's reading: six-issue-fixes says the seed review
  read both titles and the head's title named its first member, the resolver, while the work's
  subject was a refusal of the changelog check, and the finding reopened a thread whose shape was
  rebuilt; consumer-interface-and-thread-slug says the title listing showed the issue's re-entry
  point. No file proposes a fix.

- **b. Whether it still applies.** The seed review the six sessions ran is the current one:
  `git log --oneline v0.11.0-72-g1011661d..origin/main` on
  `path@agent-skills@content/agents/seed-reviewer.md`, the saved workflow of the search,
  `path@query@src/selection.rs` and the title listing's writer prints no commit,
  v0.11.0-72-g1011661d being the oldest version among the six. On main, the seed reviewer's scope
  reads: "An entry you leave out is met only at a later review, after the work exists, where it
  costs rework instead of a ruling, or never".

- **c. Whether it is already recorded.** No issue collects these instances:
  `issue@agent-skills@a-searcher-misjudges-an-entry-the-work-contradicts` holds a searcher's grade,
  `issue@agent-skills@a-record-search-misses-what-is-added-after-it` a part of the work added after
  the search. The verdicts name three entries this cluster meets.
  `design@agent-skills@search-reads-a-selection`, `conflicts` with `check-reversal`, ends: "labels
  "left out by the search" that recur on direction changes in the review records reopen the
  decision", and stands on the owner's ranking of a later review's rework below the cost of a
  whole-record reading. `design@agent-skills@seed-review`, `conflicts` with `check-reversal`: "The
  seed review's recall is judged in real use, by the label "left out by the search" in the review
  records and by the question of `design@agent-skills@retrospective-asks-about-missed-entries`".
  `rejected@agent-skills@whole-record-search`, `brings-back` with `new-argument-needed`, is "the
  candidate should those labels recur"; `rejected@query@component-selection` is the candidate
  "should the label "left out by the search" show the selection missing too much". The search put to
  the owner whether these are the small misses the owner expected or the recurrence the head names.

- **d. Its kind.** An observation for each answer, and together the evidence two heads name as their
  reopening signal and their measure of recall. Two kinds of miss are told apart by the files: a
  title that shows the subject of the head's first member and not the member the work met
  (six-issue-fixes, plan-documents-thinning), and a title or a re-entry point that showed the
  bearing and that the seed reviewer did not pull in (consumer-interface-and-thread-slug). The
  others do not say which.

- **e. Its scope.** `goal@records-reach-their-reader`, which asks that a recorded item reach the
  work it bears on; the search graded it `constrains`, so a remedy must not shrink what reaches the
  work. The owner of any change is the record search, its heads in `register@agent-skills@design`
  and the selection of `design@query@seeded-selection`. Collecting the instances reverses nothing;
  whether the reopening clause of `design@agent-skills@search-reads-a-selection` has fired is that
  head's discussion to judge, and choosing a wider selection again is the fork the head records in
  the weak form.

- **f. A better fix.** No file proposes one. The rivals are: no change, the labels left in the
  review records of the commit messages; deciding the reopening now; and an issue that collects the
  instances. No change loses on a fact: the head names the labels "in the review records" as its
  reopening signal, and those records are the messages of reviews' commits on main, which no entry
  assembles, so the recurrence the head names is read in no one place, the same reason
  `issue@agent-skills@a-searcher-misjudges-an-entry-the-work-contradicts` gives for its own cause.
  Deciding the reopening in an intake loses on its subject: it weighs the rework of misses against a
  selection's cost, a design question whose last choice was the owner's ranking, and two of the six
  answers report that the entry reopened a thread or turned an approved position (six-issue-fixes,
  local-instruction-file), with five more files of the same intake (split reach rule,
  thread-decisions-at-closure, history-slice-1, review-rounds-milestone, scout units) reporting no
  miss from searches that read a selection. An issue of kind `design` in agent-skills holds the
  instances, the two kinds of miss and the denominator, and names the reopening as its re-entry.

- **g. Its route.** An issue only: a new entry, kind `design`, in `register@agent-skills@issue`,
  written in the commit that writes the analysis.

- **h. The proposal.** Open `issue@agent-skills@the-seed-review-leaves-out-entries-that-bear-on-the-work`, the whole
  entry in the edits file of this subject. The question the search raised, the small misses expected
  or the recurrence the head names, is the discussion's to answer on these instances, and scheduling
  that discussion is the owner's, which this intake does not wait on.

Default: open an issue: a new design entry collecting the misses outside the selection.
Outcome: decided by the session: open an issue: `issue@agent-skills@the-seed-review-leaves-out-entries-that-bear-on-the-work`, kind `design`, in agent-skills. Ground: `design@agent-skills@search-reads-a-selection` and `design@agent-skills@seed-review` name the label "left out by the search" as their reopening signal and their measure of recall, and no entry assembles those labels; deciding the reopening is a design discussion, not an intake's outcome.

## installed-file-change-answers: the answers on an installed file changed

Members in this file: S-installed-change. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## caught-slips-tally: the answers on caught slips of the received files, tallied by instruction

Members in this file: S-caught-slips. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## project-skill-missed-answers: the answers on a project skill's addition missed

Members in this file: S-project-skill. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## references-without-backticks-answers: the answers on a reference written without backticks

Members in this file: S-backticks. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## code-rules-too-strict-answers: the answers on a rule about code, tests or splits too strict

Members in this file: S-rules-strict. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## agent-could-carry-answers: the answers on work an agent could have carried

Members in this file: S-agent-work. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## agent-unfinished-answers: the answers on an agent that came back unfinished

Members in this file: S-unfinished. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## conclusion-wrong-answers: the answers on a returned conclusion that proved wrong

Members in this file: S-wrong-conclusion. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## review-cost-answers: the review-cost counts of every received workflow file

Members in this file: S-review-cost. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## tools-set-up-answers: the generic part of each tool or procedure the sessions set up

Members in this file: S-tools. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## hand-work-answers: the answers on a task carried by script or by hand with no judgement

Members in this file: S-scripted. The cluster is analysed in the analysis of 2026-12-05-knowledge-architect-known-item-no-finding-klarch-workflow.
