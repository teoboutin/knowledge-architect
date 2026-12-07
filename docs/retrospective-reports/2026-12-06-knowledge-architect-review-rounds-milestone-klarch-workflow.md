# 2026-12-06-knowledge-architect-review-rounds-milestone-klarch-workflow

- **Received file**: 2026-12-06-knowledge-architect-review-rounds-milestone-klarch-workflow.md, the workflow file of a retrospective of this repository.
- **Version used**: "knowledge-architect built from its own source: main at `v0.11.0-316-g69d42514` when the session's work began, on branch main, the tree clean; the branches worked on were the milestone's plan branch and one branch per slice.".
- **Analysed against**: main at `v0.11.0-412-g5c7aed39`.
- **The search's verdicts on the sections this file holds**:

  - `design@agent-skills@harvest-timing` (seed): conflicts, check-reversal.
  - `design@agent-skills@design-home-is-built-intent` (seed): constrains, respect.
  - `goal@agents-work-without-drift`: constrains, respect.
  - `design@agent-skills@a-past-sentence-is-rewritten` (seed): conflicts, check-reversal.
  - `design@agent-skills@spec-or-milestone-leaves-at-landing` (seed): constrains, respect.
  - `goal@agents-get-a-complete-workflow`: constrains, respect.
  - `principle@the-record-lives-in-the-repository`: constrains, respect.

## step-removes-head-before-harvest: a plan step removed a head before the harvest that writes its successor

Members: 2026-12-06-knowledge-architect-review-rounds-milestone-klarch-workflow W1.

- **a. What it says.** A slice's spec, cut under the planning skill, removed the incumbent head in
  step 4 and gave the successor to the harvest, step 6. The file reads point 6 of
  `skill@knowledge-architect-planning@working-a-slice`, "The harvest, per the harvest row of the
  slice's spec", against `skill@knowledge-architect-decision-recording@reversal-check`, "do all of
  the following, in the same change: ... the incumbent's head is removed from its home in this
  change, so no commit holds two homes for one question": followed as written, steps 4 and 5 would
  leave the section's behaviour with no head. The session wrote the successor in step 4 and argued
  the departure; the spec-conformity reviewer judged it justified. The file proposes that the
  planning skill's section on cutting steps say a step that removes a head also writes its
  successor, the harvest recording the mapping; 1 instruction added.
- **b. Whether it still applies.** At `v0.11.0-316-g69d42514` and on main,
  `path@agent-skills@fragments/reversal-check.md` reads "If something does, do all of the following,
  in the same change:", and point 6 is unchanged, line 757 of
  `path@agent-skills@content/skills/planning/SKILL.md` on main. No sentence of the cutting section
  places the removal of a reversed head. It applies.
- **c. Whether it is already recorded.** The search gives `design@agent-skills@harvest-timing`
  `conflicts, check-reversal`: "The decisions of a plan document are written into the design homes
  by one harvest", and its rival, "each head written in the commit of the step that builds its
  code", lost on a fork the owner ranked: "the owner ranked a decision written once ... above the
  review of the work seeing the heads". `design@agent-skills@design-home-is-built-intent` is
  `constrains, respect`.
- **d. Its kind.** A defect of the text, unclear: "in the same change" of the reversal check reads
  as the step's commit, where the bullet speaks of "no commit", or as the change that lands the
  work, where `skill@knowledge-architect-decision-recording@when-recording-happens` says writing a
  plan's decisions into the design homes "is the **harvest**, and it happens in the change that
  lands the work". The session and the spec-conformity reviewer took the first reading, and wrote
  the successor in step 4. Under either reading the spec's cut departed from the installed text: a
  removal in step 4 splits the reversal over two commits under the first, and writes into a design
  home before the harvest under the second, against that section and
  `design@agent-skills@harvest-timing`.
- **e. Its scope.** The installed fragment, hosted by the decision-recording skill and the
  decision-record reviewer. The file's fix writes a head in a step's commit, the rival
  `design@agent-skills@harvest-timing` keeps out on the owner's ranking; it would reverse that head,
  and the file brings no argument that ranks the shapes, only the moment the reversal check is read.
- **f. A better fix.** Rival 1, the file's: the successor in the step that removes the incumbent;
  reverses `design@agent-skills@harvest-timing`. Rival 2: a sentence in the cutting section that no
  step changes a head the work reverses, the harvest removing it with its successor; 1 instruction
  added, and a second statement of what `skill@knowledge-architect-decision-recording@when-recording-happens` and the planning skill's points 4
  to 7 already place at the harvest. Rival 3: the reversal check's "in the same change" names, for
  a decision a plan document carries, its harvest, with a pointer to `skill@knowledge-architect-decision-recording@when-recording-happens`; 0
  instructions added, since it states which change the existing instruction means. The fact that
  decides for rival 3: the two readings sit in the words "the same change", and naming the change
  removes the reading the session took, while removal and successor then land together in the
  harvest, which meets the reversal check and keeps one harvest; rival 2 adds an instruction where
  this rewording closes the cause, per
  `skill@knowledge-architect-retrospective-intake@admission-rules`, "The shape of a repair".
- **g. Its route.** A text edit of the installed fragment, whose design is settled by
  `design@agent-skills@harvest-timing` and the reversal check: `path@agent-skills@CLAUDE.md`,
  "Editing an installed skill or agent".
- **h. The proposal.** Handle now: the reversal check names the harvest as the change of a planned
  decision. The exact edit is in the edits file.

Default: handle now: the reversal check's "in the same change" names, for a decision a plan document carries, its harvest.
Outcome: decided by the session: handle now, a rewording of `path@agent-skills@fragments/reversal-check.md`, 0 instructions added. Ground: `design@agent-skills@harvest-timing` keeps heads out of the steps on the owner's ranking, which the file's fix would reverse with no argument that ranks the shapes; `skill@knowledge-architect-decision-recording@when-recording-happens` already places the harvest in the change that lands the work, so naming that change in the reversal check removes the reading the session took and adds no instruction, and `design@agent-skills@confirmed-finding-never-left-to-judgement` asks that a reading confirmed two ways be repaired.

## past-sentence-kind-change: a past sentence naming a head moved into rejected under its own slug

Members: 2026-12-06-knowledge-architect-review-rounds-milestone-klarch-workflow W2.

- **a. What it says.** An issue's list of past instances named a design head that the branch
  reversed into the `rejected` home under its own slug. The session re-pointed the reference to the
  `rejected` kind with "a head then"; the decision-record reviewer read it as a retarget that
  `skill@knowledge-architect-issue-tracking@movement-instruction` forbids: "A sentence about the
  past whose reference dangles is rewritten to state the present, or removed ... It is never
  retargeted to the new name, which would make it false". The file reads the rule's case as a
  successor's new name, a reversal that keeps the slug changing only the kind, and proposes that the
  sentence name its case; a rewording, no instruction added.
- **b. Whether it still applies.** At `v0.11.0-316-g69d42514` and on main, the paragraph of
  `path@agent-skills@content/skills/issue-tracking/SKILL.md` that opens "**A sentence about the past
  whose reference dangles is rewritten to state the present, or removed**" is word for word the
  same, and no text says whether a sentence rewritten to the present may cite the same design under
  its new kind. It applies.
- **c. Whether it is already recorded.** The search gives
  `design@agent-skills@a-past-sentence-is-rewritten` `conflicts, check-reversal`: "Retargeting it to
  the new name would make it false, and plain text would take it out of the check". No issue records
  the case.
- **d. Its kind.** A defect of the text, unclear: the session and the reviewer read the rule two
  ways on one case.
- **e. Its scope.** The installed issue-tracking skill and the head that decides the rule. The
  head's argument is falsity and the check: a sentence about the decision that cites the same design
  where it now stands, under its new kind, is true and checked, so the case is a member the head's
  argument covers, recorded directly, per `primer@design-heads`, and no reversal. A sentence that
  records a name as it was written, "what an earlier step wrote", stays under the rule: re-pointed,
  it would be false.
- **f. A better fix.** The file's rewording names "a successor's new name" as the rule's case, which
  leaves a rename of the same entry outside it, while a sentence recording the name an earlier step
  wrote is false re-pointed to the renamed entry too. The nearer fix keeps the rule and gives the
  case as an example of "rewritten to state the present": the sentence names the design where it now
  stands, by its new kind. The rival, no change, is ruled out by
  `design@agent-skills@confirmed-finding-never-left-to-judgement`.
- **g. Its route.** A text edit of the installed skill and one sentence of the head:
  `path@agent-skills@CLAUDE.md`, "Editing an installed skill or agent", and
  `skill@knowledge-architect-decision-recording` for the head.
- **h. The proposal.** Handle now: an example sentence in the movement instruction and the member in
  the head. The exact edit is in the edits file.

Default: handle now: the movement instruction gives the case of a design reversed into `rejected` under its own slug as a sentence rewritten to the present, and the head records it as a member.
Outcome: decided by the session: handle now, an example in `skill@knowledge-architect-issue-tracking@movement-instruction` and a member of `design@agent-skills@a-past-sentence-is-rewritten`. Ground: the head's argument is that a retargeted sentence becomes false or leaves the check; a sentence that cites the same design under its new kind is true and checked, so the head's argument covers the case and `primer@design-heads` records such a member directly.

## consequence-outside-project: a leaving plan's later consequence that lies outside the project

Members: 2026-12-06-knowledge-architect-review-rounds-milestone-klarch-workflow W3.

- **a. What it says.** A milestone's one later consequence outside the project was a change to the
  owner's user-level agent configuration. The checklist of
  `skill@knowledge-architect-planning@plan-document-leaves`, "each of its later consequences is in
  the issue entry or the plan document of the later work it names, or in a `todo` issue opened for
  it where that work has neither", gave it no form the session judged fit, since an issue of the
  project should not hold work on another machine's configuration, by the primer's reasoning on the
  machine-local file. The standing-state reviewer flagged it; the session carried the change out
  after the merge and named it in the deleting commit. The file proposes that the checklist admit,
  for such a consequence, its record in the deleting commit with the act that carries it out.
- **b. Whether it still applies.** At `v0.11.0-316-g69d42514` and on main, line 930 of
  `path@agent-skills@content/skills/planning/SKILL.md` on main holds the bullet quoted above, the
  same. The text stands.
- **c. Whether it is already recorded.** No issue records it. The search gives
  `design@agent-skills@spec-or-milestone-leaves-at-landing` and
  `principle@the-record-lives-in-the-repository` `constrains, respect`: a record stays a file or a
  commit message of the repository.
- **d. Its kind.** No defect of the text. The checklist leaves a move that satisfies it: a
  consequence carried out before the document leaves is no later consequence, and one left undone
  can take a `todo` issue, which the primer's rule on the machine-local file, "never opened as an
  issue entry", does not forbid, since that rule names that file alone. The case met is a rule for
  one interaction: a plan whose work hands a step to a file outside every project, met once.
- **e. Its scope.** The installed planning skill; no goal of the project is threatened.
- **f. A better fix.** Rival 1, the file's admission of the deleting commit as a home. Rival 2, no
  change: a `todo` issue holds the consequence, which no text forbids, or the act is done before the
  deletion where it does not wait for the merge; the reported session did it after the merge. The
  fact that decides: the shape of a repair of
  `skill@knowledge-architect-retrospective-intake@admission-rules` deletes a rule written for one
  interaction where judgement already decides, and here the checklist leaves a move that satisfies
  it.
- **h. The proposal.** No change, the case being one interaction that the checklist and judgement
  already settle.

Default: no change, a rule for one interaction.
Outcome: decided by the session: no change, a rule for one interaction. Ground: the checklist leaves two moves, the act carried out before the deletion where it does not wait for the merge, or a `todo` issue, which no text forbids for a file outside the project; a narrow rule for a case met once is what `skill@knowledge-architect-retrospective-intake@admission-rules`, "The shape of a repair", removes.

## installed-file-change-answers: the answers on an installed file changed

Members in this file: S-installed-change. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## caught-slips-tally: the answers on caught slips of the received files, tallied by instruction

Members in this file: S-caught-slips. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## project-skill-missed-answers: the answers on a project skill's addition missed

Members in this file: S-project-skill. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## references-without-backticks-answers: the answers on a reference written without backticks

Members in this file: S-backticks. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## conclusion-wrong-answers: the answers on a returned conclusion that proved wrong

Members in this file: S-wrong-conclusions. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## no-search-miss-found: answers that report no entry the record search missed

Members in this file: S-search-missed. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## review-cost-answers: the review-cost counts of every received workflow file

Members in this file: S-review-cost. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## tools-set-up-answers: the generic part of each tool or procedure the sessions set up

Members in this file: S-tools. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## fix-does-not-apply-named-repair: a finding that names its one replacement is applied by hand

Members in this file: C1. The cluster is analysed in the analysis of 2026-12-01-ventus-protocol-slice-2-klarch-workflow.

## prose-rewrap-by-script: edited prose rewrapped to the line width by scratch scripts

Members in this file: S-hand-tasks. The cluster is analysed in the analysis of 2026-12-01-ventus-setup-to-protocol-design-klarch-workflow.

## scout-weighs-non-code-files: the code-split scout weighed a changelog and a skill's source as modules

Members in this file: S-rules-strict. The cluster is analysed in the analysis of 2026-12-06-knowledge-architect-consumer-interface-and-thread-slug-klarch-workflow.
