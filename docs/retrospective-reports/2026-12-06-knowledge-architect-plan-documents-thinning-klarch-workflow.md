# 2026-12-06-knowledge-architect-plan-documents-thinning-klarch-workflow

- **Received file**: 2026-12-06-knowledge-architect-plan-documents-thinning-klarch-workflow.md, the workflow file of a retrospective of this repository.
- **Version used**: "knowledge-architect built from its own source, at main `v0.11.0-385-gb10326fb`; branch `plan-documents-hold-what-the-work-needs`; the tree held no uncommitted change when the work began.".
- **Analysed against**: main at `v0.11.0-412-g5c7aed39`.
- **The search's verdicts on the sections this file holds**:

  - `design@agent-skills@losing-alternatives-filter` (seed): conflicts, check-reversal.
  - `design@agent-skills@losing-shape-test` (seed): conflicts, check-reversal.
  - `design@agent-skills@shared-text-fragment`: constrains, respect.
  - `design@agent-skills@no-two-installed-instructions-contradict`: constrains, respect.
  - `goal@design-is-recorded-with-its-arguments`: constrains, respect.
  - `design@worktree-pool@no-timeout-frees-a-lease`: constrains, respect.
  - `design@worktree-pool@take-resets-slot` (seed): constrains, respect.
  - `design@worktree-pool@warnings-on-stderr` (seed): constrains, respect.
  - `design@agent-skills@dispatch-shape`: constrains, respect.
  - `design@knowledge-architect@printed-output-internal-unless-named` (seed): constrains, respect.
  - `design@agent-skills@plain-text-exceptions` (seed): conflicts, check-reversal.
  - `design@check@unanchored-path-first-segment-here`: conflicts, check-reversal.
  - `design@check@deepest-anchor-wins`: conflicts, check-reversal.
  - `design@model@plan-document-path-citation-refused` (seed): conflicts, check-reversal.
  - `design@model@plan-document-kinds`: conflicts, check-reversal.
  - `principle@plain-text-is-no-repair`: conflicts, check-reversal.
  - `design@agent-skills@retrospective-asks-about-pointers-without-backticks`: constrains, respect.
  - `design@model@an-unresolved-reference-is-reported`: constrains, respect.
  - `design@model@every-path-names-its-anchor`: constrains, respect.
  - `goal@documentation-stays-consistent`: constrains, respect.
  - `goal@documentation-has-a-structure-and-a-model`: constrains, respect.
  - `design@agent-skills@committed-transcript`: constrains, respect.
  - `design@model@one-entity-table`: constrains, respect.
  - `design@model@plan-document-directory`: constrains, respect.
  - `design@model@a-harvested-slice-is-frozen`: constrains, respect.

## rejected-table-vs-test-4: the last row of the candidates table and test 4 overlap on an open doubt

Members: 2026-12-06-knowledge-architect-plan-documents-thinning-klarch-workflow W1.

- **a. What it says.** A thread was ruled out, and a doubt remained that the kept design would meet
  its aim. The session opened an issue for the doubt, read the ruled-out shape under the last row of
  the candidates table of `skill@knowledge-architect-decision-recording@losing-alternatives`, "a
  shape that lost while the question stays open | the deliberation only, and the question is an
  issue", and wrote no entry. The decision-record re-review read it under test 4, "there is still
  some doubt that the design kept will achieve every goal of the project", since the thread's own
  question was answered by its ruling, and an entry was written. The file proposes that the row name
  its scope, "a shape that lost while the question it answers stays open", leaving a doubt about the
  kept design to test 4; 0 instructions added, 0 removed.
- **b. Whether it still applies.** At `v0.11.0-385-gb10326fb` and on main,
  `path@agent-skills@fragments/losing-alternatives.md` is the same text; line 20 on main is the row
  quoted above. It applies.
- **c. Whether it is already recorded.** No issue records it. The search gives
  `design@agent-skills@losing-shape-test` `conflicts, check-reversal`, quoting "So does a shape that
  lost while its question stays open, since the question is an issue.", and
  `design@agent-skills@losing-alternatives-filter` `conflicts, check-reversal`.
  `design@agent-skills@no-two-installed-instructions-contradict` and
  `design@agent-skills@shared-text-fragment` are `constrains, respect`.
- **d. Its kind.** A defect of the text, unclear: the session and a reviewer read the row two ways.
- **e. Its scope.** The installed fragment, hosted by the decision-recording skill and the
  decision-record reviewer. It reverses no head: `design@agent-skills@losing-shape-test` already
  says "its question", the question the losing shape answered, so the rewording brings the row to
  the head's words.
- **f. A better fix.** The file's rival is a sentence under test 4 sending such a doubt there, which
  adds a second statement. The fact that decides: the overlap sits in the row's words, "the
  question", which the head already narrows to the shape's own question; narrowing the row's words
  closes it with no statement added.
- **g. Its route.** A text edit of the installed fragment: `path@agent-skills@CLAUDE.md`, "Editing
  an installed skill or agent".
- **h. The proposal.** Handle now: the row reads "a shape that lost while the question it answers
  stays open". The exact edit is in the edits file.

Default: handle now: the last row of the candidates table names the question the shape answers.
Outcome: decided by the session: handle now, the row reworded in `path@agent-skills@fragments/losing-alternatives.md`. Ground: `design@agent-skills@losing-shape-test` already scopes the case to "its question", so the rewording brings the fragment to the head and adds no instruction, and `design@agent-skills@confirmed-finding-never-left-to-judgement` asks that a reading confirmed two ways be repaired.

## worktree-take-repeated-warnings: `worktree take` prints each skipped slot's warning once per agent

Members: 2026-12-06-knowledge-architect-plan-documents-thinning-klarch-workflow C1, 2026-12-06-knowledge-architect-scout-units-klarch-workflow C2.

- **a. What it says.** C1: a `take` of eight agents, with three slots holding uncommitted changes,
  printed each of the three warnings "slot <n> is skipped: its tracked files differ from its HEAD…"
  eight times, 24 lines for three facts. C2: with seven agents, `take` printed the warnings on three
  dirty slots seven times each, 21 lines, and the file says `take` and `list` repeat them. Both
  propose one warning per slot per run.
- **b. Whether it still applies.** On main, in `path@worktree-pool@src/take.rs`, the take leases its
  agents one by one; for each agent, `lease_one` walks every slot in `slot_order` and calls
  `reset_slot`, which, for a slot an earlier take made and that `unrecorded_work` judges to hold
  work, pushes "slot {n} is skipped: {why}" onto `warnings` and unlocks it. Nothing records that the
  slot was judged already, so the next agent judges it again and pushes the same warning. The count
  is the number of agents times the number of such slots, the figures both files report. It applies.
  For `list`, `path@worktree-pool@src/list.rs` pushes no warning, so the file's claim on `list` is
  not established.
- **c. Whether it is already recorded.** No issue records it. The search gives
  `design@worktree-pool@warnings-on-stderr` `constrains, respect`, "Every warning of `take`, a stale
  lease or a skipped slot, goes to stderr whether `--json` is given or not", and
  `design@worktree-pool@take-resets-slot` `constrains, respect`: the slot is skipped because a reset
  would lose work no commit holds. `design@knowledge-architect@printed-output-internal-unless-named`
  names, of `worktree take`, its take id and each agent's paths, not its warnings, so their count is
  internal.
- **d. Its kind.** A defect of the checker's tool: each warning states one fact of the run, and the
  run states it once per agent.
- **e. Its scope.** The `worktree-pool` Component; no head changes, the warnings staying on stderr.
- **f. A better fix.** Rival 1: deduplicate the warnings when they are printed. Rival 2: a slot
  skipped once in a take is not judged again by the take's later agents, which also spares the
  repeated judgement. Rival 3: no change. The fact that rules out rival 3: 21 and 24 lines for three
  facts precede the take's result in a brief's source. Between 1 and 2, the code decides, under
  `skill@klarch-development`, with a test of the claim; neither changes a head.
- **g. Its route.** A change to the Rust source, `skill@klarch-development`: it owes a claim, a test
  shown to discriminate by `cargo x mutate`, and the code axes of the review, work for a branch of
  its own rather than for the intake's, whose other outcomes are text.
- **h. The proposal.** Open an issue of kind `defect` in the `worktree-pool` Component. The whole
  entry is in the edits file.

Default: open an issue: a new entry of kind `defect` in `register@worktree-pool@issue`.
Outcome: decided by the session: open an issue, a new entry of kind `defect` in `register@worktree-pool@issue`. Ground: the repetition follows from `lease_one` judging every slot again for each agent, a defect no head decides; its fix is a Rust change with its own claim and test, work for a branch of its own.

## plan-file-path-form-missing: a pointer to a plan document's deliberation.md written in words

Members: 2026-12-06-knowledge-architect-plan-documents-thinning-klarch-workflow C2, 2026-12-06-knowledge-architect-plan-documents-thinning-klarch-workflow S-backticks.

- **a. What it says.** A Names row of a milestone pointed to the milestone's own `deliberation.md`.
  The checker refused a `path` reference at the milestone: "names the milestone … which carries no
  path kind", and its repair names only the forms for the plan document whole and for its items. The
  session wrote the pointer in words, "this milestone's `deliberation.md`", which no check judges,
  with no issue beside it; the standing answer on references without backticks reports the same
  pointer. The file asks for a path form for a file of a plan document's directory, or a refusal
  that names the form to write, or an issue recording the gap.
- **b. Whether it still applies.** The form exists, and existed at the file's version. At
  `v0.11.0-385-gb10326fb`, line 187 of `path@agent-skills@content/skills/planning/SKILL.md`, and on
  main, the same line, say: "**A `README.md` reaches the files beside it by relative navigation
  links**", giving as example a link whose text is "deliberation" and whose target is
  `deliberation.md`; the milestone's Names section is in its `README.md`, per the same skill. The
  refusal is unchanged on main: in `path@model@src/resolver.rs`, the repair of the case of a `path`
  at a milestone names three forms, the slice spec's, the milestone document's and, from inside
  the milestone, its items', and ends "a plan document has one name, so `show` finds every citation
  of it"; the case at a spec names the spec's form and its items'. Neither names the relative link.
- **c. Whether it is already recorded.** The form is decided:
  `design@model@plan-document-path-citation-refused`, "A plan's `README.md` reaches the files beside
  it by a relative navigation link, per `design@check@links-are-navigation-rows`". The search gives
  it, `design@model@plan-document-kinds`, `design@check@deepest-anchor-wins`,
  `design@agent-skills@plain-text-exceptions` and `principle@plain-text-is-no-repair`
  `conflicts, check-reversal`, each against a `path` form inside a plan, which the file's first
  proposal would bring. No issue records the repair's omission.
- **d. Its kind.** For the pointer, a lapse: the planning skill states the form, clearly, at the
  file's version. For the refusal, a defect of the checker's output, missing: "A finding names its
  repair", per `primer@checker-model`, and the repair the finding names omits the one form legal
  where the pointer stood, a relative link from the plan's own `README.md`.
- **e. Its scope.** The `model` Component's resolver; the repair's words are no named printed form,
  per `design@knowledge-architect@printed-output-internal-unless-named`, which names "each finding
  line by its shape, its location, its message and its repair as lines" and keeps the other words
  internal unless a reviewer's table quotes them. No head changes.
- **f. A better fix.** Rival 1, a path form inside a plan: reverses
  `design@model@plan-document-path-citation-refused` and the closed set of
  `principle@plain-text-is-no-repair`, with no new argument, since the relative link reaches the
  file. Rival 2, an issue recording a missing form: there is no missing form. Rival 3, the file's
  second proposal: the refusal's repair names the relative link from the plan's `README.md`. The
  fact that decides for rival 3: the finding is read at the moment the pointer is written, where the
  planning skill's sentence was read earlier; one clause in two repair strings delivers the form at
  that moment.
- **g. Its route.** A change to the Rust source, `skill@klarch-development`, with the two tests that
  read the message: an issue, since the change owes a claim, a test and the code axes, work for a
  branch of its own.
- **h. The proposal.** Two parts. The pointer in words still stands on main, in the Names table of
  `milestone@plans@history-commands`, the row of the plan review and the plan re-review, "in the
  opening of this milestone's `deliberation.md`": handle now, the words replaced by the relative
  link the planning skill gives, as two other lines of that `README.md` already link the file. And
  open an issue of kind `todo` in the `model` Component: the repairs of the two refusals name the
  relative link. Both are in the edits file.

Default: handle now: the pointer in `milestone@plans@history-commands` written as a relative link; open an issue: a new `todo` entry in `register@model@issue` for the refusal's repair; no change to the forms.
Outcome: decided by the session: handle now, the pointer written as a relative link; open an issue, a new `todo` entry in `register@model@issue` for the refusal's repair; no change to the forms. Ground: `design@model@plan-document-path-citation-refused` and line 187 of the planning skill give the relative link from the plan's `README.md`, so no form is missing and the pointer in words is a lapse, repaired in place as `primer@met-outside-the-task` row 2 repairs a stale pointer; the refusal's repair omits that form, which `primer@checker-model` asks a finding to name, a Rust change that owes a branch of its own.

## transcript-line-citations-unchecked: a citation "transcript n, Lm" in a plan document is checked by nobody

Members: 2026-12-06-knowledge-architect-plan-documents-thinning-klarch-workflow C3, 2026-12-06-knowledge-architect-plan-documents-thinning-klarch-workflow S-hand-tasks.

- **a. What it says.** The planning skill now cites an owner's message by the committed transcript
  and the line number `klarch transcript show` prints, as "transcript 1, L7". Whether that line is
  the header of an owner's message in the transcript follows from the tree. In this session, the
  conversion of 147 round citations of one milestone to that form, and its check, were carried by
  agents with a mapping table and a script, and the fidelity reviewer checked eleven pairs again by
  hand; the standing answer on hand tasks reports the same. The file proposes that the checker read
  the citation in a plan document and report one whose line is not an owner message's header.
- **b. Whether it still applies.** The form entered with that session's own branch: at
  `v0.11.0-385-gb10326fb`, `path@agent-skills@content/skills/planning/SKILL.md` holds no "transcript
  1, L7", and on main line 343 reads "the line number that `{{command}} transcript show` prints
  before the message, as "transcript 1, L7"". No check reads it:
  `design@model@a-harvested-slice-is-frozen`, in its table of the regime of each file of a plan
  document's directory, gives the `.txt` files of `search/` and of `transcripts/` as "never parsed".
- **c. Whether it is already recorded.** No issue records it. The search gives
  `design@agent-skills@committed-transcript` `constrains, respect`, which prescribes the citation
  and says "Being a `.txt` file, a transcript is never parsed", and `design@model@one-entity-table`
  `constrains, respect`, "A check that resolves a name of its own is the shape this refuses:", so a
  check of the citation goes through the one entity table. `goal@documentation-stays-consistent` is
  `constrains, respect`.
- **d. Its kind.** A task carried by hand whose result follows from the tree. The 147 conversions
  were the migration of one live milestone to a form the same branch introduced, a task done once;
  what recurs is the check of each new citation, beside the check of its attribution "against the
  words in the tree", per `design@agent-skills@committed-transcript`, which in this session a
  reviewer made by hand for eleven pairs.
- **e. Its scope.** The checker, `model` and `check`. A tool for a recurring task is built once the
  owner has taken the task in, per `goal@tasks-a-tool-does-better-are-the-tool-s`: "A task is taken
  in by a decision of knowledge-architect's owner, never because the workflow asks it." The search
  puts the same owner question on the other hand tasks the received files ask a command for.
- **f. A better fix.** Rival 1, the file's check, which parses the transcripts the model declares
  never parsed and gives the entity table a name it does not hold, a design discussion of its own.
  Rival 2, no tool: whoever checks an attribution against the transcript reads its line in the same
  act. The fact that decides is the owner's to give: whether the check of a citation's line is a
  task the owner takes in.
- **g. Its route.** If taken in, an issue of kind `todo` in `check`, for a design discussion under
  `skill@knowledge-architect-design`; otherwise nothing.
- **h. The proposal.** Put to the owner whether the task is taken in. Default: not taken in, no
  change, since the migration that produced the 147 conversions is done once, and a citation a plan
  document adds is read where its attribution is checked.

Default: no change: the task is not taken in, a citation's line being read where its attribution is checked.
Outcome: for the owner (whether the owner takes a task in, which `goal@tasks-a-tool-does-better-are-the-tool-s` reserves to the owner): no change: the task is not taken in, a citation's line being read where its attribution is checked. The owner: "Agreed on the others."

## installed-file-change-answers: the answers on an installed file changed

Members in this file: S-installed-change. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## caught-slips-tally: the answers on caught slips of the received files, tallied by instruction

Members in this file: S-caught-slips. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## project-skill-missed-answers: the answers on a project skill's addition missed

Members in this file: S-project-skill. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## code-rules-too-strict-answers: the answers on a rule about code, tests or splits too strict

Members in this file: S-rules-strict. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## conclusion-wrong-answers: the answers on a returned conclusion that proved wrong

Members in this file: S-wrong-conclusions. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## review-cost-answers: the review-cost counts of every received workflow file

Members in this file: S-review-cost. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## tools-set-up-answers: the generic part of each tool or procedure the sessions set up

Members in this file: S-tools. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## proposal-net-counts: each file's net count of instructions its proposals add

Members in this file: O-net. The cluster is analysed in the analysis of 2026-11-26-thaum-casting-modes-slice-klarch-workflow.

## tripwire-condition-1-check-unwritable: condition 1 of the tripwire standard gives no home to a check the work cannot write

Members in this file: W2. The cluster is analysed in the analysis of 2026-12-01-ventus-protocol-slice-2-klarch-workflow.

## seed-review-misses-outside-selection: entries outside the selection that the seed review did not pull in

Members in this file: S-search-missed. The cluster is analysed in the analysis of 2026-12-05-knowledge-architect-local-instruction-file-klarch-workflow.
