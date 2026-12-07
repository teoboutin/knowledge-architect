# 2026-12-04-ventus-shared-service-rescope-klarch-workflow

- **Received file**: 2026-12-04-ventus-shared-service-rescope-klarch-workflow.md, the workflow file of a retrospective of a project that installs the workflow.
- **Version used**: "knowledge-architect pinned at checker version 0.11.0.".
- **Analysed against**: main at `v0.11.0-412-g5c7aed39`.
- **The search's verdicts on the sections this file holds**:

  - `design@agent-skills@goal-finding-grades` (seed): conflicts, check-reversal.
  - `design@agent-skills@goal-standard-rules`: constrains, respect.
  - `design@agent-skills@a-goal-is-a-purpose-the-project-exists-for`: constrains, respect.
  - `design@agent-skills@goal-one-meaning-any-breadth`: constrains, respect.
  - `design@agent-skills@what-shows-a-goal-met-is-design`: constrains, respect.
  - `design@agent-skills@goal-reviewer-agent`: constrains, respect.
  - `design@agent-skills@shipped-text-cites-no-entry`: constrains, respect.
  - `goal@design-with-agents-as-counterparts`: constrains, respect.
  - `design@agent-skills@confirmed-finding-never-left-to-judgement` (seed): constrains, respect.
  - `design@agent-skills@requires-admits-rules-out`: constrains, respect.
  - `design@agent-skills@ranking-only-where-no-state-meets-both` (seed): constrains, respect.
  - `design@agent-skills@installed-text-is-the-crate-s-consumer-interface`: constrains, respect.
  - `design@agent-skills@shared-text-fragment`: constrains, respect.
  - `design@agent-skills@instruction-record-is-minimal`: constrains, respect.
  - `design@agent-skills@no-two-installed-instructions-contradict`: constrains, respect.
  - `design@agent-skills@questions-go-to-their-authority`: constrains, respect.
  - `design@agent-skills@expectation-set-bounds-scope`: constrains, respect.
  - `goal@serves-one-kind-of-project`: constrains, respect.
  - `goal@adoption-is-easy`: constrains, respect.
  - `goal@the-owner-decides`: constrains, respect.
  - `principle@installed-text-works-with-what-an-installing-project-holds`: constrains, respect.
  - `principle@ask-by-reliance` (seed): constrains, respect.
  - `principle@workflow-designed-within-expectations`: constrains, respect.
  - `principle@owner-present-at-setup`: constrains, respect.
  - `issue@agent-skills@the-labels-head-and-the-primer-differ-on-a-label-in-a-branch-s-messages` (pull-in): trigger-met, rule-before-work.
  - `design@agent-skills@ruled-items-labelled` (seed): constrains, respect.
  - `issue@query@no-command-lists-the-numbers-in-use-in-a-plan-across-its-history` (pull-in): touches, respect.
  - `goal@documentation-stays-consistent`: constrains, respect.

## goal-review-findings-design-route: goal-review findings a design could answer grew the goals into procedures

Members: 2026-12-04-ventus-shared-service-rescope-klarch-workflow W1.

- **a. What it says.** Over six draft rounds of a goal-setting batch, each goal-review finding was
  put to the owner with a default that added a goal sentence, and the goals grew into procedures;
  after the merge reviews the owner judged them too precise, and they were slimmed to outcomes.
  The file blames the goal reviewer's routes, `settled`, `intent` and `contradiction`, none of
  which says a design can meet every goal a finding names; step 4 of
  `skill@knowledge-architect-goal-setting@drawing-out-intent`, which gives no route to design; and
  contradiction (b), which graded `blocks` the removal of defaults the owner had approved.
  Proposals (net +2): a `design` grade not counted by the stop rule, a `design` finding becoming a
  lead of the work that designs it, and an approved default read as no statement of goal content.
- **b. Whether it still applies.** No: repaired on main after `v0.11.0`, the version the file
  pinned, on the bounded path, by 8d58ac30 (`v0.11.0-188`), "[agent-skills] A goal default answers
  a case by its layer alone, rule 6 asks a ranking only where no state meets both, and an approved
  default is no statement of the owner", with its review repairs 25cbe672 and 2c3e6b7a. Its message
  names this finding, "Finding W1 of the ventus retrospective's workflow file of 2026-12-04". On
  main, `path@agent-skills@content/skills/goal-setting/SKILL.md` line 156: "**A goal's wording
  answers a case by its layer alone.**"; `path@agent-skills@content/agents/goal-reviewer.md` lines
  35 to 38: "an approval of a default is no ground ... a draft that drops or relaxes them is no
  contradiction of (b). Report it as a departure from words the owner approved, for the owner to
  rule." Neither sentence is in the files at `v0.11.0`.
- **c. Whether it is already recorded.** The `design` grade the file proposes is the thread
  #design-meetable-case of 8d58ac30's message, "ruled out on the owner's agreement and on its
  argument": its test does not reach a rule-4 finding on one goal, where the ventus growth came
  from, and its rule-6 half is the kept clause on rule 6. That recorded reason covers the proposal,
  so it is not proposed again. The act verdict on `design@agent-skills@goal-finding-grades`
  (`conflicts`, `check-reversal`) bears on that grade alone, which no outcome here proposes.
- **h. The proposal.** No change: the act that wrote each later defect, a default answering how a
  case is handled, and the reading of approved defaults, are repaired, and the grade lost on a
  recorded argument. Held by the session.

Default: no change, already repaired.
Outcome: decided by the session: no change, already repaired by 8d58ac30, with 25cbe672 and 2c3e6b7a. Ground: the commit carries the finding's outcome on the bounded path of `skill@knowledge-architect-design`, and its message's thread #design-meetable-case records the reason the proposed grade lost.

## goal-rule-6-reach: rule 6 of the goal standard was read as asking a ranking for purposes that could compete

Members: 2026-12-04-ventus-shared-service-rescope-klarch-workflow W2.

- **a. What it says.** The goal reviewer graded several cases under rule 6 where one design meets
  both goals. Rule 6's last clause, "including two that can both be met except under a condition
  the project or its use makes possible, a ranking states which comes first", was read as reaching
  any condition a design can avoid. Proposal: "a condition that no state of the project avoids"
  (net 0).
- **b. Whether it still applies.** No: repaired by 8d58ac30 (`v0.11.0-188`), the same commit as
  the cluster goal-review-findings-design-route, thread #rule-six-condition, "from the
  retrospective (W2)". At `v0.11.0`, the goal standard's fragment, lines 88 and 89:
  "including two that can both be met except under a condition the project or its use makes
  possible, a ranking states which comes first." On main,
  `path@agent-skills@fragments/goal-standard.md` lines 91 and 92: "including two that can both be
  met except under a condition the project or its use makes possible, under which no state of the
  project meets both, a ranking states which comes first." The commit rewrote
  `design@agent-skills@requires-admits-rules-out` in place (`constrains`, `respect` in this
  search), and `design@agent-skills@ranking-only-where-no-state-meets-both` records the ranking's
  reach.
- **h. The proposal.** No change. Held by the session.

Default: no change, already repaired.
Outcome: decided by the session: no change, already repaired by 8d58ac30. Ground: rule 6 on main asks a ranking only where no state of the project meets both purposes, the reading the file proposes, per `design@agent-skills@requires-admits-rules-out`.

## owner-reserved-actions-unasked: nothing asks a project which actions it reserves to its owner

Members: 2026-12-04-ventus-shared-service-rescope-klarch-workflow W3,
2026-12-04-ventus-shared-service-rescope-klarch-workflow its answer on tools set up.

- **a. What it says.** `primer@question-authority` leaves to the project "Which further actions a
  project reserves to its owner, such as a merge". The project had stated none; the owner reported
  that earlier sessions stopped after a merge without pushing, since the harness pushes only when
  asked, and had the session add a merge procedure to the project's root `CLAUDE.md`: merge and
  push without asking when nothing waits for the owner's word. The answer on tools set up names
  that procedure, its generic part the standing request to merge and push and its condition.
  Proposal: `skill@knowledge-architect-setup` asks the owner at adoption which actions after a
  review (merge, push, release) the project reserves, and the root `CLAUDE.md` records the answer
  (adds 1). Rival named: each project notices for itself.
- **b. Whether it still applies.** Yes. The primer's sentence, at `v0.11.0` lines 39 and 40 and on main,
  `path@agent-skills@content/PRIMER.md` lines 47 and 48: "Which further actions a project reserves to its
  owner, such as a merge, is the project's to state." No sentence of
  `path@agent-skills@content/skills/setup/SKILL.md` asks it: its section on the root `CLAUDE.md`,
  lines 266 to 295 on main, lists what the file holds, the primer's import line, the project's rows
  of the knowledge table and the skill prefix, then the slug each level-two heading ends with, and
  nothing on reserved actions; a search of the skill for "reserve" returns nothing. A second instance, in this repository: f643c9f7 (`v0.11.0-276`), "[knowledge-architect]
  The root CLAUDE.md authorizes the review and the merge of a finished branch once nothing waits on
  the owner's word", whose message says "The owner reported that sessions pause before the review
  and the merge to ask" and that "this repository stated none for the review and the merge". Two
  projects, the stop in two places: after a merge, before a review and a merge.
- **c. Whether it is already recorded.** No issue records it. The record bounds the fix:
  `design@agent-skills@questions-go-to-their-authority` (`constrains`), "Which further actions a
  project reserves to its owner is the project's to state", which a question at setup keeps;
  `goal@the-owner-decides` (`constrains`), "A push to the project's repository is not among the
  actions that cannot be undone the owner decides", so a push is no action the workflow reserves;
  `principle@owner-present-at-setup` (`constrains`), the owner present to rule during a setup;
  `principle@ask-by-reliance` (`constrains`), a question put at setup asks nothing of the project;
  `principle@workflow-designed-within-expectations`,
  `design@agent-skills@expectation-set-bounds-scope`, `goal@serves-one-kind-of-project`,
  `goal@adoption-is-easy`, `principle@installed-text-works-with-what-an-installing-project-holds`,
  `design@agent-skills@installed-text-is-the-crate-s-consumer-interface` and
  `design@agent-skills@shipped-text-cites-no-entry` (`constrains`, `respect`).
- **d. Its kind.** A defect of the text, missing: the primer gives the project a statement to make
  and no installed step asks for it, so a project learns of it when a session stops short, twice
  in two projects on the owners' reports. No expectation rules the situation out.
- **e. Its scope.** The installed text, the setup skill, and the primer's sentence it serves. The
  answer on tools set up asks a procedure taken in, which `goal@the-owner-decides` leaves to the
  owner: "whether and when it takes in the generic part of a tool or a procedure"; the question at
  setup is the smaller fix and takes in no procedure.
- **f. A better fix.** The file's question at setup reaches a project at adoption only; a project
  already set up meets it only through a Migration entry, whose shape, and whether it is owed for a
  question that changes no rule a record meets, is a decision of its own. Which acts the question
  names is a second open point: the file names merge, push and release, where the goal excludes a
  push from what the owner must decide and the harness asks before an act the project has not
  authorized. Rival: no change, each project noticing, which the two instances defeat on cost: each
  stop cost the owner an intervention. The fix is small but its two open points need a discussion.
- **g. Its route.** A decision on installed text: an issue, kind `todo`, in agent-skills, the
  discussion under `skill@knowledge-architect-design` when the work is taken up.
- **h. The proposal.** Open the issue `issue@agent-skills@the-setup-asks-no-action-the-project-reserves-to-its-owner`
  in the agent-skills issue home. The answer on tools set up: no change beyond the issue, the
  procedure itself not proposed as taken in. Held by the session.

Default: open an issue.
Outcome: decided by the session: open an issue, `issue@agent-skills@the-setup-asks-no-action-the-project-reserves-to-its-owner`, kind todo, in agent-skills; the tool answer no change. Ground: a missing step shown in two projects, whose fix keeps `design@agent-skills@questions-go-to-their-authority` but leaves open how an already set-up project meets it and which acts it names, against `goal@the-owner-decides` on a push.

## question-label-collisions: labels put to the owner collided in a milestone and in a branch's messages

Members: 2026-12-04-ventus-shared-service-rescope-klarch-workflow C1,
2026-12-05-knowledge-architect-permanent-worktree-slots-klarch-workflow W2.

- **a. What it says.** In ventus (C1), a new `Q1` was written into a milestone that already used
  `Q1` and `Q2` for other questions; only the self-consistency reviewer caught it. Proposal: a check
  in `cargo klarch check` and `cargo klarch commits` reporting a label `Q<n>` or `D<n>` defined
  twice within one record (adds 0). In this repository (W2), the session put seven questions as Q1
  to Q7 while the spec held its own Q1 to Q3, carried by the branch's messages; a reviewer caught
  one collision, and two reached the main branch. Proposal: settle under the design skill the open
  entry on labels in a branch's messages, with this as its second instance (adds 0 here).
- **b. Whether it still applies.** Yes. `primer@labelled-items` is the same at `v0.11.0`, line 68,
  and on main, `path@agent-skills@content/PRIMER.md` line 76 (the section compared whole, no
  difference): "takes the next number of its prefix in the record the label reaches, from 1, and
  that number is never reused there. That record is a plan document, a milestone's documents
  counting as one; a file; or the commit messages of one branch, counting as one." The collisions on
  main are checked: `git log --format='%h%n%B' 4d339962..d97939b3`, a range main holds, shows "under
  the owner's rulings Q4 and Q5 of this session" and, in the same message, "the session's ranking
  over Q1 (b)" of the spec, and another message's "the Q1 ruling" for the session's Q1. No check
  reads a label's number.
- **c. Whether it is already recorded.** Both halves:
  `issue@agent-skills@the-labels-head-and-the-primer-differ-on-a-label-in-a-branch-s-messages`
  (`trigger-met`, `rule-before-work`), a design entry whose re-entry point is met, in the section
  below; `issue@query@no-command-lists-the-numbers-in-use-in-a-plan-across-its-history` (`touches`,
  `respect`), a todo whose closing condition names as a rival "`check` reporting a label number
  reused in a plan", the ventus proposal for a plan. `design@agent-skills@ruled-items-labelled` and
  `goal@documentation-stays-consistent` (`constrains`, `respect`) bound the fix.
- **d. Its kind.** Ventus: a lapse of a clear instruction, the number reused in a milestone, caught
  by review; the check it asks is the recorded todo. This repository: an instance of the recorded
  design defect, two homes, the first to reach the main branch.
- **e. Its scope.** The installed text, the primer and the labels head, and the query or check
  Component for a check.
- **f. A better fix.** The recorded entries already hold every fix the files name. W2's rival, a
  label qualified in every message, failed in its own branch, where "Q4 of this session" sat beside
  the spec's unqualified "Q1 (b)": evidence for the design entry's discussion. One fix per entry,
  none new.
- **g. Its route.** An issue only: each entry is work for a branch of its own.
- **h. The proposal.** Add each instance to its entry. Held by the session.

Default: open an issue, the instances added to the two entries.
Outcome: decided by the session: open an issue, the ventus instance added to `issue@query@no-command-lists-the-numbers-in-use-in-a-plan-across-its-history` and this repository's to `issue@agent-skills@the-labels-head-and-the-primer-differ-on-a-label-in-a-branch-s-messages`. Ground: both entries record the defect and the fixes the files propose, so neither file holds a new finding, per `design@knowledge-architect@workflow-findings-stay-here`.

## question-label-collisions: the re-entry point of `issue@agent-skills@the-labels-head-and-the-primer-differ-on-a-label-in-a-branch-s-messages`

Members: the act verdict of the search on that issue against this subject, `trigger-met`,
`rule-before-work`.

- **The entry.** Its re-entry point: "the next change to `design@agent-skills@ruled-items-labelled`
  or to `primer@labelled-items`, or the next review that reports a `Q` label in a commit message."
- **Whether it is met.** Yes. W2 of the permanent worktree slots reports that the spec-conformity
  reviewer caught a collision of "Q2" in one message of the branch, a review reporting a `Q` label
  in a commit message, on a branch that began at `v0.11.0-117`. The entry's last change predates
  that review, and no later change of the head or of the primer's section reached main: the section
  is the same at `v0.11.0` and on main, as the section above says.
- **Its response.** The entry is a `design` issue: its re-entry point raises the discussion its
  "What would close it" names, a decision under `skill@knowledge-architect-design` on whether a
  question whose label reaches only a branch's commit messages keeps `Q`. That discussion is work of
  its own branch, which the intake schedules nothing for; the entry holds the instance, so the next
  session that takes it up reads it.

Default: the re-entry point met; the instance added to the entry, and its discussion left to a branch of its own.
Outcome: decided by the session: the re-entry point is met, the instance is added to the entry, and the entry stays open for its design discussion. Ground: the review of the permanent worktree slots reported a `Q` label in a commit message, the entry's re-entry point, and a design decision runs under `skill@knowledge-architect-design`, not inside an intake.

## reword-has-no-command: rewording an older commit's message is carried by a hand-written script

Members in this file: S-scripts. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice.

## installed-file-change-answers: the answers on an installed file changed

Members in this file: S-installed-file-changed. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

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

## agent-unfinished-answers: the answers on an agent that came back unfinished

Members in this file: S-agent-unfinished. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## conclusion-wrong-answers: the answers on a returned conclusion that proved wrong

Members in this file: S-wrong-conclusion. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## review-cost-answers: the review-cost counts of every received workflow file

Members in this file: S-review-cost. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## light-verdict-understates-conflict: a light verdict given to an entry the work contradicted

Members in this file: S-missed-entry. The cluster is analysed in the analysis of 2026-12-01-knowledge-architect-version-lockstep-kept-klarch-workflow.
