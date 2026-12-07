# 2026-12-04-knowledge-architect-scoped-record-search-klarch-workflow

- **Received file**: 2026-12-04-knowledge-architect-scoped-record-search-klarch-workflow.md, the workflow file of a retrospective of this repository.
- **Version used**: "knowledge-architect built from its own source: main at `v0.11.0-30-g3e0f52ab` when the work began, branches `scoped-record-search` (the spec) and `scoped-record-search-work` (the work), tree clean.".
- **Analysed against**: main at `v0.11.0-412-g5c7aed39`.
- **The search's verdicts on the sections this file holds**:

  - `design@agent-skills@synthetic-evidence-not-built` (seed): conflicts, check-reversal.
  - `design@agent-skills@confirmed-finding-never-left-to-judgement` (seed): constrains, respect.
  - `rejected@agent-skills@work-statement-written-for-the-search`: constrains, respect.
  - `rejected@agent-skills@two-readings-left-to-judgement`: constrains, respect.
  - `design@agent-skills@no-two-installed-instructions-contradict`: constrains, respect.
  - `goal@the-workflow-improves-through-real-use`: constrains, respect.
  - `principle@installed-text-works-with-what-an-installing-project-holds`: constrains, respect.
  - `design@agent-skills@fork-choice-names-whose-ranking-it-was` (seed): conflicts, check-reversal.
  - `design@agent-skills@one-home-for-head-rules`: constrains, respect.
  - `design@agent-skills@only-underivable-premise-attributed` (seed): constrains, respect.
  - `issue@knowledge-architect@design-heads-name-the-owner-as-the-source-of-an-argument`: touches, none.
  - `goal@design-is-recorded-with-its-arguments`: constrains, respect.
  - `issue@agent-skills@installed-text-assumes-pull-requests-and-ci`: worsens, respect.
  - `issue@agent-skills@a-spec-worked-without-its-design-audit-missed-a-critical-gap`: touches, respect.
  - `issue@agent-skills@sessions-misread-which-course-a-design-discussion-takes`: touches, none.
  - `design@agent-skills@instruction-record-is-minimal`: constrains, respect.
  - `goal@generic-tools-and-procedures-are-shipped`: constrains, respect.
  - `design@model@relies-on-list`: constrains, respect.

## synthetic-evidence-boundary: a run both done for the work and set up to compare reads two ways

Members: 2026-12-04-knowledge-architect-scoped-record-search-klarch-workflow W1.

- **a. What it says.** On the owner's word, the session ran one agent in the proposed seed review
  shape beside the design discussion's whole-record search; its picks were used in the design, and
  two of them changed it. The design-conformance reviewer of the spec refused the run's recall count
  as evidence, since the whole-record search had already done the reading the work needed, so the
  run was "built to observe whether an agent finds given entries"; the spec was repaired to report
  the count as a lead. The file blames `design@agent-skills@synthetic-evidence-not-built`: "Real use
  includes work done for a real piece of work in the shape of an instruction not yet installed ...:
  the run is done for the work, not built to produce evidence". It proposes one sentence stating
  which reading decides when a run is both; nearest rival, leave it to judgement.
- **b. Whether it still applies.** Yes. The head, in
  `path@agent-skills@docs/design/how-installed-text-changes.md`, holds the sentence above unchanged
  at line 102 on main; it entered with bccfb9a5, before the file's version. The head lists "whether
  a reviewer finds a given entry" among the refused runs, and admits as evidence "a misbehaviour
  observed in real use"; a recall count of a run done for the work, measured against what another
  run found, falls under both words. The installed text delivers the rule as "Evidence that the
  project's goals or design heads rule out is not built", in
  `skill@knowledge-architect-design@discussion-loop`, and its admission standard asks for
  "evidence from real use", "a behaviour seen in a real session", in
  `path@agent-skills@fragments/admission-evidence.md`; neither places a run done for the work, so
  the fix lands in the head, which the root
  `CLAUDE.md` restates in `instructions@verify-before-relying` by one sentence with its pointer.
- **c. Whether it is already recorded.** No issue. Verdicts: the head itself, `check-reversal`;
  `design@agent-skills@confirmed-finding-never-left-to-judgement`, `respect`: "an instruction that a
  reading confirms is read two ways is repaired, even where every act it allows is acceptable",
  which rules out the file's rival, leaving it to judgement, as
  `rejected@agent-skills@two-readings-left-to-judgement` records.
- **d. Its kind.** A defect of the text, unclear, confirmed by reading: the two quoted clauses each
  admit the count.
- **e. Its scope.** `goal@the-workflow-improves-through-real-use`, whose reading the head records.
  The owner of the fix is `agent-skills`. The head's parts stand on different grounds: the member
  "Real use includes work done for a real piece of work" was recorded by bccfb9a5 as "the session's
  member, which the head's argument ... covers"; the lead clause on a census is a choice at a fork,
  "The owner chose this reading of the goal, over admitting the census as real use and over refusing
  it outright", and its words name its member, a census of real text. A count drawn from a real-use
  run is a new member of that choice: by `primer@design-heads`, a member of a part whose words name
  its members, where the choice was the owner's, goes to the owner as one proposal.
- **f. A better fix.** Two readings survive the text. (A) A run whose output the work acts on is
  real use, and its count is evidence. (B) The run's output that the work acts on is real use; a
  count drawn from it against a set another run gave is a lead, as the census's count is. The head's
  own arguments lean to (B): "One run of an agent is a sample of one", and "a count reads an agent's
  silence on a statement as a verdict on it", both true of a recall count whatever the run's
  purpose. The rival "leave it to judgement" loses to
  `design@agent-skills@confirmed-finding-never-left-to-judgement`. The fix adds no instruction: one
  sentence placing the case under an existing clause.
- **g. Its route.** A sentence in a design head, under
  `skill@knowledge-architect-decision-recording`, on the owner's word.
- **h. The proposal.** Put the member to the owner with default (B), the sentence in this intake's
  edits file; on the owner's word it is written in the intake's branch.

Default: handle now: the head gains the sentence of reading (B), a count from a run done for the work being a lead.
Outcome: for the owner (a new member of a choice the owner made at a fork, whose words name its members): handle now: the head gains the sentence of reading (B), a count from a run done for the work being a lead. The owner: "Agreed on the others."

## attribution-conversion-test: converting an attribution's form against changing what it attributes

Members: 2026-12-04-knowledge-architect-scoped-record-search-klarch-workflow W2.

- **a. What it says.** At the harvest, the harvester left three attributions unconverted, judging
  that the conversion would change what is attributed to the owner; the decision-record reviewer
  judged each a plain conversion by the same rules, from the older plan documents; the session put
  the three to the owner, having said it would. The file blames `primer@design-heads`, which gives
  the forms but, it says, no test telling a change of form from a change of substance where the
  older record shows the owner approved a session's default that the head calls the owner's choice.
  It proposes one sentence: where the plan document shows the session's default approved, the head's
  attribution of a choice to the owner is a misattribution the conversion corrects; nearest rival,
  put every such correction to the owner.
- **b. Whether it still applies.** The text the file asks for is already there, at the file's
  version, 3e0f52ab, and on main, in `path@agent-skills@fragments/head-ground.md`, which the primer
  hosts. Lines 57 to 59 on main: "the ranking of a cost no goal ranks, which a fork's choice, a
  threshold set and a local cost accepted are: ... or "the session ranked"; a ranking of the session
  that the owner approved stays the session's". Lines 64 to 67: "a conversion of an older
  attribution writes "X over Y, which no goal ranks: the owner's ranking", or "the session's", after
  reading the head's history, `git log -L`, and the plan document that carried the fork". The same
  two sentences stand at lines 56 and 62 of that file at 3e0f52ab. The decision is
  `design@agent-skills@fork-choice-names-whose-ranking-it-was`: "the session's where the owner
  approved the session's default".
- **c. Whether it is already recorded.** The rule is recorded in that head (verdict
  `check-reversal`, for an addition to its conversion sentence).
  `issue@knowledge-architect@design-heads-name-the-owner-as-the-source-of-an-argument` collects
  heads that misattribute, and is touched only.
- **d. Its kind.** A lapse. The conversion sentence names the session's ranking as one of its two
  outcomes, chosen by reading the plan document, and the attribution bullet says an approved ranking
  "stays the session's": the words allow one act, which the reviewer took. Whose ranking a fork's
  choice was is answered by the record, so the question was the session's, per
  `primer@question-authority`, and putting it to the owner was the lapse.
- **f. A better fix.** The proposed sentence restates what the two sentences already say, in the
  same fragment: a duplicate inside one text fails the need test while its twin stays. No delivery
  move applies, since the instruction is delivered where the harvest reads it, the primer's
  fragment, and the lapse is one instance.
- **h. The proposal.** No change.

Default: no change, a lapse.
Outcome: decided by the session: no change, a lapse. Ground: `path@agent-skills@fragments/head-ground.md` already makes an approved default's ranking the session's and has the conversion write "the session's" from the plan document, per `design@agent-skills@fork-choice-names-whose-ranking-it-was`; a lapse is not repaired by adding text.

## spec-audit-other-commits: when a spec's work owes its design audit, read two ways

Members: 2026-12-04-knowledge-architect-scoped-record-search-klarch-workflow W3.

- **a. What it says.** The planning skill's point on the work of a spec runs the design audit "only
  when the work does not start in the session where the discussion converged, or when commits other
  than the spec's own have landed on the main branch since the spec was written". Two small commits
  of the spec's own pull request, a site list of an issue and a head's wording, landed after the
  spec's first commit; a reviewer read them as "commits other than the spec's own" and found the
  audit owed, and the session read them as the spec's own. The file proposes "commits of another
  pull request", a rewording.
- **b. Whether it still applies.** Yes. The clause stands at line 753 of
  `path@agent-skills@content/skills/planning/SKILL.md` at the file's version, 3e0f52ab, and at lines
  797 to 800 on main, unchanged.
- **c. Whether it is already recorded.** No issue records the two readings. Verdicts:
  `issue@agent-skills@installed-text-assumes-pull-requests-and-ci`, `worsens`, against the proposed
  wording; `issue@agent-skills@a-spec-worked-without-its-design-audit-missed-a-critical-gap`,
  `touches`, whose closing reopens this condition and which a rewording keeps open;
  `design@agent-skills@confirmed-finding-never-left-to-judgement`, which requires the repair.
- **d. Its kind.** A defect of the text, unclear: "the spec's own" reads as the commit that wrote
  the spec, or as every commit of the branch that wrote it.
- **e. Its scope.** The installed text, owned by `agent-skills`. The source comment above the point
  gives the condition's reason: the audit "recovers what a session that did not witness the
  discussion lacks", and an unmoved main branch "likely gives it nothing to find". Commits of the
  spec's own branch are written by the sessions that hold the discussion, so the reason reads "the
  spec's own" as the branch's commits; no head restates the condition, and none is reversed.
- **f. A better fix.** The file's wording names a pull request, which
  `design@agent-skills@installed-text-requires-no-ci-and-no-pull-request` forbids an installed
  instruction to assume outside an offered shape. The nearest rival that meets it: "commits other
  than those of the branch that wrote the spec". What decides: it states the reading the source
  comment's reason gives, with no pull request named. Instructions added 0, removed 0: a rewording,
  which earns no head, per `design@agent-skills@instruction-record-is-minimal`, and no changelog
  entry.
- **g. Its route.** A text edit of the installed text's source, as `path@agent-skills@CLAUDE.md`
  says.
- **h. The proposal.** Handle now, with the edit in this intake's edits file.

Default: handle now: reword the clause as "commits other than those of the branch that wrote the spec".
Outcome: decided by the session: handle now. Ground: two readings confirmed, repaired per `design@agent-skills@confirmed-finding-never-left-to-judgement`; the wording states the reading the source comment's reason gives and assumes no pull request, per `design@agent-skills@installed-text-requires-no-ci-and-no-pull-request`.

## relies-on-list-check: no command checks a diff that only adds `**Relies on:**` lists

Members: 2026-12-04-knowledge-architect-scoped-record-search-klarch-workflow C1,
2026-12-04-knowledge-architect-scoped-record-search-klarch-workflow S-scripts.

- **a. What it says.** The work's conformance pass added `**Relies on:**` lists over every design
  home, and needed a check that the staged diff only adds lists whose items the body already cites;
  it was a script in the session's scratch, run before the commit (C1, and the same script under
  S-scripts, which also names a title extraction since built as `worklist --titles`). It is one-time
  here, but a project adopting the list runs the same pass. The file proposes a mode of
  `check --staged` that judges a staged diff as list-only, or leaving it to the script, the rival it
  ranks first unless a second project runs the pass.
- **b. Whether it still applies.** Half of the script's check ships on main:
  `design@check@labelled-lists-checked` makes `check` report a `**Relies on:**` list "where the body
  does not cite an item", per `design@model@relies-on-list` ("each item is also cited in the body
  above it"). The other half, that a diff changes nothing but lists, is a property of one pass over
  a tree, which no check of a tree can judge.
- **c. Whether it is already recorded.** No issue. `goal@generic-tools-and-procedures-are-shipped`
  (verdict `constrains`) holds: "A part is taken in by that owner's choice, and not because it is
  generic", and `design@agent-skills@tool-report-moment` has the session report such a tool and not
  filter it.
- **d. Its kind.** A tool set up for a task with no judgement, reported for the owner to take in or
  not.
- **f. A better fix.** Rivals: (1) a list-only mode of `check --staged`, a new option of `klarch`,
  in the consumer interface; (2) nothing, the per-item check of
  `design@check@labelled-lists-checked` already catching an uncited item in any commit, and a pass's
  diff read by its own review. What decides between them is whether the owner takes in the part,
  which the goal reserves to the owner; the facts lean to (2), since the half a tree check can judge
  already ships and the pass runs once per project.
- **h. The proposal.** Put the take-in to the owner, with the default not to take it in.

Default: no change: the list-only diff check is not taken in, its per-item half already shipping.
Outcome: for the owner (a choice the goal reserves to the owner: whether to take in a tool's generic part): no change: the list-only diff check is not taken in, its per-item half already shipping. The owner: "Agreed on the others."

## installed-file-change-answers: the answers on an installed file changed

Members in this file: S-installed-files-changed. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## caught-slips-tally: the answers on caught slips of the received files, tallied by instruction

Members in this file: S-caught-slips. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## project-skill-missed-answers: the answers on a project skill's addition missed

Members in this file: S-project-skill-missed. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## references-without-backticks-answers: the answers on a reference written without backticks

Members in this file: S-references-without-backticks. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## code-rules-too-strict-answers: the answers on a rule about code, tests or splits too strict

Members in this file: S-rules-too-strict. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## agent-could-carry-answers: the answers on work an agent could have carried

Members in this file: S-work-an-agent-could-carry. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## conclusion-wrong-answers: the answers on a returned conclusion that proved wrong

Members in this file: S-wrong-conclusion. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## review-cost-answers: the review-cost counts of every received workflow file

Members in this file: S-review-cost. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## tools-set-up-answers: the generic part of each tool or procedure the sessions set up

Members in this file: S-tools-set-up. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## agent-returns-with-background-work: agents hand back while their background work runs

Members in this file: S-agent-unfinished. The cluster is analysed in the analysis of 2026-11-26-thaum-casting-announced-costs-slice-klarch-workflow.

## search-reads-entries-only: text that bore on the work and is no register entry

Members in this file: S-missed-entry. The cluster is analysed in the analysis of 2026-11-27-knowledge-architect-changelog-command-slice-klarch-workflow.
