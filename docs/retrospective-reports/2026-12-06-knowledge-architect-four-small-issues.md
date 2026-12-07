# 2026-12-06-knowledge-architect-four-small-issues

- **Received file**: 2026-12-06-knowledge-architect-four-small-issues.md, the project file of a retrospective of this repository.
- **Version used**: "knowledge-architect built from this repository's source: main at `1891a458` (`v0.11.0-270-g1891a458`), branch `fix-four-small-issues`, tree clean at the start." / "Project main commit at the start: `1891a458`, the same branch, tree clean.".
- **Analysed against**: main at `v0.11.0-412-g5c7aed39`.
- **The search's verdicts on the sections this file holds**:

  - `design@agent-skills@settled-means-recorded` (seed): conflicts, check-reversal.
  - `design@agent-skills@intent-through-goals-not-overrule`: conflicts, check-reversal.
  - `goal@the-owner-s-word-is-verified`: conflicts, goal-setting.
  - `principle@owner-brings-a-design-question`: conflicts, check-reversal.
  - `design@agent-skills@no-search-before-other-work` (seed): constrains, respect.
  - `design@agent-skills@primer-limit`: constrains, respect.
  - `design@agent-skills@code-change-reads-its-record`: constrains, respect.
  - `rejected@agent-skills@trigger-judges-settled-design`: constrains, respect.
  - `design@agent-skills@review-judges-additions`: constrains, respect.
  - `design@agent-skills@expectation-set-bounds-scope`: constrains, respect.
  - `design@agent-skills@admission-rules-home`: constrains, respect.
  - `principle@workflow-designed-within-expectations`: constrains, respect.

## owner-dictated-instruction-grounded: an instruction the owner dictated for the root CLAUDE.md was sent to a design grounding

Members: 2026-12-06-knowledge-architect-four-small-issues P1, 2026-12-06-knowledge-architect-four-small-issues-klarch-workflow W1.

- **a. What it says.** The owner dictated a standing instruction for the root `CLAUDE.md`, to go on
  to the review and the merge once nothing waits on the owner's word. The session read it as "a
  change the owner asks for", under `primer@installed-skills`, and started a design grounding and a
  record search. The owner stopped it, in the words the project file attributes: "no design, no
  record. This is an instruction from me, standing in the project, in root CLAUDE.md. there is no
  need for any of that". W1 blames the primer's trigger, "before starting a change the owner asks
  for or proposes, unless ... or the change decides nothing", beside the design skill's expectation,
  "The owner brings a design question, or a requested change for the skill to ground, not a task
  order to execute unexamined", as two homes for one moment, and proposes an exception in the
  trigger, "or the owner dictates the text of an instruction for the project's own agent-facing
  text", the record check of `skill@knowledge-architect-agent-configuration@admission-standard`
  still running; 0 instructions added. P1 proposes the same, or, failing that, one sentence in
  `instructions@repository-skills`.
- **b. Whether it still applies.** At `v0.11.0-270-g1891a458`, line 611 of
  `path@agent-skills@content/PRIMER.md`, and on main, line 617, hold the trigger quoted above, word
  for word. The instruction itself is in the root `CLAUDE.md` on main, `instructions@git-workflow`
  point 4: "This bullet is this file's own: the owner's standing instruction for every branch." The
  finding applies.
- **c. Whether it is already recorded.** The search gives four act verdicts against the proposal:
  `design@agent-skills@settled-means-recorded` `check-reversal`, "A request or a proposal of the
  owner does not by itself settle a design", with an owner question on whether a dictated standing
  instruction is a proposal the agent challenges or a text written on the owner's word;
  `design@agent-skills@intent-through-goals-not-overrule` `check-reversal`, "No word of the owner
  decides against an argument without one:"; `principle@owner-brings-a-design-question`
  `check-reversal`, "Covering the order would need a second mode of the skill that executes without
  grounding, which is the drift"; and `goal@the-owner-s-word-is-verified` `goal-setting`, "Before
  acting on a word other than a goal, it checks what the word assumes against the project's goals,
  its record, its code and its measurements", with an owner question on whether a dictated
  instruction is still checked against the record before it is written.
  `rejected@agent-skills@trigger-judges-settled-design` is `constrains, respect`: an exception stays
  out of it only where the session sees the case, the owner dictating the text.
- **d. Its kind.** A defect of the text, unclear, as W1 says, or a word of the owner against the
  record: the trigger and the principle send a dictated instruction to the grounding, and the
  owner's words reject that for an instruction of the owner's own. Under the expectation "The owner
  changes a decision through a goal, a fact or an argument", a word that sets the record aside is
  ruled as a goal or argued.
- **e. Its scope.** The installed primer and design skill, and the root `CLAUDE.md` for P1. The
  proposal reverses `design@agent-skills@settled-means-recorded` in part and departs from
  `principle@owner-brings-a-design-question`; the goal check of `goal@the-owner-s-word-is-verified`
  stays met only if the record check still runs, which W1 keeps.
- **f. A better fix.** Rival 1, W1's exception in the primer's trigger: one home, the record check
  kept. Rival 2, P1's sentence in this repository's root `CLAUDE.md`: no installed change, the
  departure local to the project that met it. Rival 3, no change: the principle names the order
  executed without grounding as the drift, and a bounded-path grounding of a one-sentence
  instruction costs one message. The fact that decides between them is the owner's: whether an
  instruction the owner dictates for the project's own text is a proposal the agent tests or a text
  written on the owner's word is the reading of `goal@the-owner-s-word-is-verified` and the scope of
  `principle@owner-brings-a-design-question`, which no argument of the record ranks.
- **g. Its route.** A goal or a principle to change goes to `skill@knowledge-architect-goal-setting`
  and `skill@knowledge-architect-decision-recording`; a text edit after it under
  `path@agent-skills@CLAUDE.md`, "Editing an installed skill or agent".
- **h. The proposal.** Put to the owner: rival 1, 2 or 3. Default: no change, since the principle
  names the shape the proposal builds as the drift, and the instruction the owner dictated has
  landed.

Default: no change: `principle@owner-brings-a-design-question` and `design@agent-skills@settled-means-recorded` stand, and a dictated instruction keeps its grounding on the bounded path.
Outcome: for the owner (a reading of `goal@the-owner-s-word-is-verified` and the scope of `principle@owner-brings-a-design-question`, which no argument of the record ranks): no change: `principle@owner-brings-a-design-question` and `design@agent-skills@settled-means-recorded` stand, and a dictated instruction keeps its grounding on the bounded path. The owner: "Agreed on the others."

## caught-slips-tally: the answers on caught slips of the received files, tallied by instruction

Members in this file: S-caught-slips. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.
