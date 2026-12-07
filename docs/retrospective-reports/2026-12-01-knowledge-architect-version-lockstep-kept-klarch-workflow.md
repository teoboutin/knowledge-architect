# 2026-12-01-knowledge-architect-version-lockstep-kept-klarch-workflow

- **Received file**: 2026-12-01-knowledge-architect-version-lockstep-kept-klarch-workflow.md, the workflow file of a retrospective of this repository.
- **Version used**: "knowledge-architect built from its own source. The session's tree contained main at `v0.10.0-536-gdeac2f29` when its work began. Branch `version-lockstep-kept`; the tree was clean.".
- **Analysed against**: main at `v0.11.0-412-g5c7aed39`.
- **The search's verdicts on the sections this file holds**:

  - `design@agent-skills@behaviour-additions-need-real-use` (seed): conflicts, check-reversal.
  - `design@agent-skills@confirmed-finding-never-left-to-judgement` (seed): constrains, respect.
  - `design@agent-skills@review-judges-additions`: constrains, respect.
  - `rejected@agent-skills@two-readings-left-to-judgement`: constrains, respect.
  - `design@agent-skills@no-two-installed-instructions-contradict`: constrains, respect.
  - `design@agent-skills@admission-rules-home`: constrains, respect.
  - `issue@agent-skills@an-instruction-that-asks-for-a-code-change-may-owe-the-failures-it-can-cause`: touches, respect.
  - `design@agent-skills@intake-shares-the-admission-standard` (seed): constrains, respect.
  - `principle@installed-text-works-with-what-an-installing-project-holds`: constrains, respect.
  - `principle@reviews-judge-by-the-writer-s-criteria`: constrains, respect.
  - `design@agent-skills@session-acts-on-the-verdicts` (seed): conflicts, check-reversal.
  - `design@agent-skills@verdicts-reach-the-conformance-review`: conflicts, check-reversal.
  - `design@agent-skills@conformance-axis-owed-at-a-searched-merge`: constrains, respect.
  - `issue@agent-skills@a-searcher-misjudges-an-entry-the-work-contradicts` (pull-in): touches, respect.
  - `rejected@agent-skills@verdicts-verified-in-the-workflow`: constrains, respect.
  - `design@agent-skills@retrospective-asks-about-missed-entries`: constrains, respect.
  - `goal@records-reach-their-reader`: constrains, respect.

## behaviour-instruction-scope: whether a step a recorded decision adds is an instruction about how an agent behaves

Members: 2026-12-01-knowledge-architect-version-lockstep-kept-klarch-workflow W2.

- **a. What it says.** A branch added one step to a project skill, at each release to list the
  crates with no changelog section for the version, stated by a design decision the owner approved.
  The agent-facing-text reviewer and a searcher judged it no "instruction about how an agent
  behaves"; the design-conformance reviewer judged it one, "since design heads elsewhere argue
  exceptions for steps that add an act", and found the missing exception a conflict. The session
  argued an exception in the commit message. The file proposes to state in the rule's own text
  whether "a new step of a procedure, a new act decided by a recorded decision" falls under it,
  adding no instruction.
- **b. Whether it still applies.** It does. At `deac2f29`, the file's version, and on main,
  `path@agent-skills@fragments/admission-evidence.md` reads "**An instruction about how an agent
  behaves is added only on evidence from real use**, in the installed text and in a project's own
  text alike", and nothing in it says whether a step a decision adds is such an instruction. The
  agent-text reviewer's definition, in `path@agent-skills@content/agents/agent-text-reviewer.md`,
  asks "**For an instruction about how an agent behaves**, find its evidence in the diff's commit
  messages", with the same open scope. The two heads that argue exceptions,
  `design@agent-skills@staged-check-before-each-commit` and
  `design@agent-skills@installed-skill-takes-precedence`, read a new step as inside the rule.
- **c. Whether it is already recorded.** No entry records this question. The search gives
  `design@agent-skills@behaviour-additions-need-real-use` as `conflicts, check-reversal`, since any
  answer sets that head's scope one way; `rejected@agent-skills@two-readings-left-to-judgement` and
  `design@agent-skills@confirmed-finding-never-left-to-judgement` as `constrains, respect`, under
  which a confirmed reading of two acts is repaired, not left to judgement.
  `issue@agent-skills@an-instruction-that-asks-for-a-code-change-may-owe-the-failures-it-can-cause`
  is a neighbouring question on the same head, a new class of admission, and keeps its own entry.
- **d. Its kind.** A defect of the installed text, unclear: an instruction whose words allow two
  acts, shown by two installed reviewers' divergent verdicts over one step, a defect provable by
  reading.
- **e. Its scope.** The installed text, the admission standard and its head
  `design@agent-skills@behaviour-additions-need-real-use`. Either answer changes what the head
  covers, so the fix is a decision on that head, under `skill@knowledge-architect-design`.
- **f. A better fix.** The two readings each have an argument. The head scopes the rule "because its
  argument is that a predicted behaviour is unreliable evidence", which a step decided for its
  result, with its own argument, does not rest on; and the two exception heads, written under the
  other reading, would then argue nothing. The nearest rival to stating it in the rule, leaving it
  to judgement, is the rejected design above. Which reading the head takes, and what becomes of the
  two exception heads, is the question a design discussion settles; no text or measurement settles
  it here.
- **g. Its route.** A decision whose design is not settled: an issue, for a discussion under
  `skill@knowledge-architect-design`.
- **h. The proposal.** Open a `design` entry in `register@agent-skills@issue` with the instance, the
  two readings and their grounds, and the re-entry point: the next change to
  `design@agent-skills@behaviour-additions-need-real-use`, or the discussion of the neighbouring
  entry, whichever comes first.

Default: open an issue.
Outcome: decided by the session: open an issue. Ground: a reading of two acts confirmed by two installed reviewers is repaired, per `design@agent-skills@confirmed-finding-never-left-to-judgement`, and the repair sets the scope of `design@agent-skills@behaviour-additions-need-real-use` one of two ways that each have an argument, which needs a design discussion.

## light-verdict-understates-conflict: a light verdict given to an entry the work contradicted

Members: 2026-12-01-knowledge-architect-version-lockstep-kept-klarch-workflow S-missed-entry,
2026-12-02-knowledge-architect-dev-profile-and-ci-klarch-workflow S-missed-entry,
2026-12-04-ventus-shared-service-rescope-klarch-workflow S-missed-entry,
2026-12-05-knowledge-architect-goal-case-answer-by-layer-klarch-workflow S-search-missed,
2026-12-05-knowledge-architect-known-item-no-finding-klarch-workflow S-search-missed,
2026-12-05-knowledge-architect-permanent-worktree-slots-klarch-workflow S-search-missed,
2026-12-07-knowledge-architect-feature-worktree-entry-by-cd-klarch-workflow S-search-missed.

- **a. What it says.** Seven answers to the retrospective's question on missed entries report
  entries the search returned with a light verdict, `constrains` or `touches` with the action
  `respect` or `none`, where a later review found that the work contradicted the entry or had to
  rewrite it. Ten such entries: a goal on scope and the rule on additions about how an agent
  behaves, both `constrains, respect` (version-lockstep-kept); a goal whose words a reversed head's
  premise narrowed, graded `constrains` (dev-profile-and-ci); two entries of ventus graded
  `touches, none` that the work then had to rewrite (ventus-shared-service-rescope); two entries
  graded `constrains, respect` that collided with the shipped shape (goal-case-answer-by-layer); an
  issue graded `constrains, none` whose closing condition the first wording of the branch's clause
  would have forbidden (known-item-no-finding); the goal the file describes as reserving to the
  owner every action that cannot be undone, `constrains, respect` in both searches and judged
  against two deletions only, where a third deletion took a reading of it that the owner ruled
  (permanent-worktree-slots); and `principle@ask-by-reliance`, `constrains, respect`, read as
  satisfied where the shape created a reliance (feature-worktree-entry-by-cd). Design-conformance or
  self-consistency reviewers found each. Two files note that the question's causes do not name this
  case. No file proposes a fix; goal-case-answer-by-layer adds that the instruction to `show` a
  light verdict that looks like a downgrade was not applied. Three answers hold other items, sorted
  under item d.

- **b. Whether it still applies.** The verdicts a searcher gives are unchanged in substance: in
  `path@agent-skills@content/agents/record-searcher.md`, `constrains` is at v0.10.0-536-gdeac2f29,
  the oldest version among the seven, "a goal the work serves; a design entry or an entry of a
  declared register stating a rule the work's subject falls under", and on main the same with "a
  principle" added; `conflicts` is "a goal the work could strain or change, or an entry the work
  could contradict, widen or narrow" at both. The searcher's description still asks the session to
  run the command `show` "on a light verdict whose line looks like a downgrade".

- **c. Whether it is already recorded.** Recorded:
  `issue@agent-skills@a-searcher-misjudges-an-entry-the-work-contradicts` collects entries a
  searcher graded `unrelated` or `constrains` that the work contradicts, three of its instances
  `constrains, respect` refuted to `conflicts`, and says "An intake of a retrospective file that
  reports such a miss adds its instance here and is no re-entry point". The search graded it
  `touches` with `respect` against this cluster. `design@agent-skills@session-acts-on-the-verdicts`
  and `design@agent-skills@verdicts-reach-the-conformance-review` were graded `conflicts` against
  this cluster among others, but each verdict's reason names one proposal, W6 of
  2026-11-27-thaum-cost-parts-klarch-workflow, that the design-conformance reviewer read the
  `respect` lines against the diff, which light-verdict-demand-unanswered analyses and this cluster
  does not make.
  `rejected@agent-skills@verdicts-verified-in-the-workflow` rules out a refuting stage run on every
  search without a new argument, and
  `design@agent-skills@conformance-axis-owed-at-a-searched-merge`, which found these misses, must
  stay.

- **d. Its kind.** Evidence for a recorded design issue, no new defect: the issue's suspected
  mechanism, a searcher grading against the words of the draft, is the case these answers report.
  Goal-case-answer-by-layer's note is a lapse of a clear instruction, already delivered in the
  searcher's description that every dispatching session reads. Items of other causes in three
  answers: in version-lockstep-kept, two entries not returned that bore on parts written after the
  search, which go to `issue@agent-skills@a-record-search-misses-what-is-added-after-it` under
  search-misses-later-work; in feature-worktree-entry-by-cd, `design@git@failed-git-is-an-error`,
  graded `respect` with a warning in its reason that the session did not act on, a demand of a light
  verdict left unanswered that the same session's project file reports as its P2 and that the
  cluster light-verdict-demand-unanswered analyses, and
  `design@knowledge-architect@changelog-entries`, of unchecked cause, which that project file
  reports as a caught slip of the project's own instruction; in dev-profile-and-ci, an issue not
  returned, a searcher's grade analysed in searcher-misgrades-bearing-entry.

- **e. Its scope.** `goal@records-reach-their-reader`, which the issue names. The owner of any
  change is the searcher's grading in `agent@knowledge-architect-record-searcher`, at the issue's
  discussion. Adding instances reverses nothing.

- **f. A better fix.** No file proposes one. The rivals: a refuting stage,
  `rejected@agent-skills@verdicts-verified-in-the-workflow`, which needs a new argument; the
  design-conformance reviewer reading the `respect` lines, the proposal analysed in
  light-verdict-demand-unanswered; and the issue's discussion on the searcher's grading. The
  deciding fact is that the issue holds two instances and is read by no discussion yet: ten more
  give the discussion its measurement, and an edit of the grading now would be made on instances no
  one has weighed against the bound of `design@query@worklist-bound-is-40000-words` that the issue
  names.

- **g. Its route.** An issue only: the instances added to the existing entry in the commit that
  writes the analysis.

- **h. The proposal.** Add the ten entries of the seven answers as instances to
  `issue@agent-skills@a-searcher-misjudges-an-entry-the-work-contradicts`, the text in the edits
  file of this subject; the summary of the entry is rewritten once, in the edits file of
  searcher-misgrades-bearing-entry, to count both subjects' instances.

Default: open an issue: the ten entries added as instances to the existing entry.
Outcome: decided by the session: open an issue: ten entries of seven answers added as instances to `issue@agent-skills@a-searcher-misjudges-an-entry-the-work-contradicts`. Ground: that entry collects a searcher's grade below what an entry bore on the work and asks an intake to add each instance; no file proposes a fix, and a change of the grading is that entry's discussion.

## installed-file-change-answers: the answers on an installed file changed

Members in this file: S-installed-file-changed. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## caught-slips-tally: the answers on caught slips of the received files, tallied by instruction

Members in this file: S-caught-slips. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## project-skill-missed-answers: the answers on a project skill's addition missed

Members in this file: S-project-skill-missed. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## references-without-backticks-answers: the answers on a reference written without backticks

Members in this file: S-no-backticks. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## code-rules-too-strict-answers: the answers on a rule about code, tests or splits too strict

Members in this file: S-rule-too-strict. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## agent-could-carry-answers: the answers on work an agent could have carried

Members in this file: S-agent-could-carry. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## agent-unfinished-answers: the answers on an agent that came back unfinished

Members in this file: S-agent-unfinished. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## conclusion-wrong-answers: the answers on a returned conclusion that proved wrong

Members in this file: S-wrong-conclusion. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## review-cost-answers: the review-cost counts of every received workflow file

Members in this file: S-review-cost. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## tools-set-up-answers: the generic part of each tool or procedure the sessions set up

Members in this file: S-tools-set-up. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## approval-row-reading: the table of what the owner brings reads an approval two ways

Members in this file: W1. The cluster is analysed in the analysis of 2026-11-27-knowledge-architect-cargo-reader-slice-klarch-workflow.

## reviewer-worktrees-made-by-hand: each reviewer's worktree and scratch directory made by hand

Members in this file: S-script-or-hand. The cluster is analysed in the analysis of 2026-12-01-knowledge-architect-version-lockstep-kept.
