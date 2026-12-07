# 2026-12-05-ventus-backend-protocol-slice-5-klarch-workflow

- **Received file**: 2026-12-05-ventus-backend-protocol-slice-5-klarch-workflow.md, the workflow file of a retrospective of a project that installs the workflow.
- **Version used**: "knowledge-architect pinned at `=0.11.0` (checker, gates and mutate crates).".
- **Analysed against**: main at `v0.11.0-412-g5c7aed39`.
- **The search's verdicts on the sections this file holds**:

  - `design@agent-skills@review-timing`: constrains, respect.
  - `design@agent-skills@slice-built-design-leaves-the-milestone`: constrains, respect.
  - `rejected@agent-skills@plan-document-deleted-with-its-harvest`: constrains, respect.
  - `goal@agents-get-a-complete-workflow`: constrains, respect.

## milestone-own-harvest-rows: no text says when a milestone document's own harvest row is harvested

Members: 2026-12-05-ventus-backend-protocol-slice-5-klarch-workflow W1.

- **a. What it says.** A session of a project that installs the workflow worked the last slice of a
  milestone whose document held a harvest row of its own, for decisions no slice builds. Point 6 of
  `skill@knowledge-architect-planning@working-a-slice` harvests "per the harvest row of the slice's
  spec"; `skill@knowledge-architect-planning@plan-document-leaves` says "Before deleting a plan
  document or harvesting a slice: every harvest row of the document is done", and that the milestone
  leaves "once its last slice has landed". The session first read the milestone's harvest as work
  after the slice's merge, on a branch of its own; two reviewers read it as owed on the slice's
  branch; the session followed them, so the review before the merge ran a second time, on 7 axes. No
  proposal.
- **b. Whether it still applies.** The file's version is `=0.11.0`. At `v0.11.0`, line 723 of
  `path@agent-skills@content/skills/planning/SKILL.md` reads "6. **The harvest**, per the harvest
  row of the slice's spec:", line 256 gives the milestone document "the harvest row of the document
  itself", and line 877 "every harvest row of the document is done;". On main the same three
  sentences stand at lines 757, 262 and 924, and no sentence says on which branch, or before which
  review, the milestone's own row is harvested. It applies.
- **c. Whether it is already recorded.** No issue or head records the gap. The search gives
  `design@agent-skills@review-timing` `constrains, respect`: "The review before the merge runs once
  the work and its harvest are done"; `design@agent-skills@slice-built-design-leaves-the-milestone`
  and `rejected@agent-skills@plan-document-deleted-with-its-harvest` `constrains, respect`: the
  review reads the document before it leaves.
- **d. Its kind.** A defect of the text, missing: the occasion of an act the leaving section
  requires is stated by no text, and two readings met in one session cost a second review.
- **e. Its scope.** The installed planning skill. The fix reverses no head: it states a consequence
  of three texts already in force, below.
- **f. A better fix.** The answer follows from the record: the milestone leaves "in a commit that
  deletes its directory, the last slice's spec with it", unless a default is still unruled, per
  `skill@knowledge-architect-planning@plan-document-leaves`, and that commit comes "after the review
  before the merge has read the tip that holds it", per
  `design@agent-skills@spec-or-milestone-leaves-at-landing`, so on the last slice's branch, whose
  spec it deletes; every harvest row is done before that deletion; and the harvest's review is the
  review before the merge, per point 6 and
  `design@agent-skills@review-timing`. So the milestone document's own row is harvested at the
  latest with the last slice's harvest, before its review before the merge, the reading of the two
  reviewers. Rival 1: a sentence in the leaving section. Rival 2: a clause in point 6, where the
  harvest is done. The fact that decides for point 6: a session reads point 6 at the moment it
  harvests, and the leaving section after the review, when a harvest found missing there costs the
  second review this file reports. Rival 3, no change, is ruled out by
  `design@agent-skills@confirmed-finding-never-left-to-judgement`, the session and two reviewers
  having read the text two ways.
- **g. Its route.** A text edit of the installed planning skill, whose design is settled by the
  three texts above: `path@agent-skills@CLAUDE.md`, "Editing an installed skill or agent".
- **h. The proposal.** Handle now: point 6 names the milestone document's own row at the last slice.
  The exact edit is in the edits file.

Default: handle now: point 6 of the planning skill harvests, at the last slice, the milestone document's own row.
Outcome: decided by the session: handle now, a clause in point 6 of `skill@knowledge-architect-planning@working-a-slice`. Ground: `design@agent-skills@spec-or-milestone-leaves-at-landing` deletes the milestone on its last slice's branch after the review before the merge, every harvest row done first, and `design@agent-skills@review-timing` runs that review after the harvest, so the row is harvested with the last slice's harvest; the clause states where an act already required happens, and adds no instruction.

## reword-has-no-command: rewording an older commit's message is carried by a hand-written script

Members in this file: C4. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice.

## installed-file-change-answers: the answers on an installed file changed

Members in this file: S-installed-file-changed. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## caught-slips-tally: the answers on caught slips of the received files, tallied by instruction

Members in this file: S-caught-slips. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## project-skill-missed-answers: the answers on a project skill's addition missed

Members in this file: S-project-skill-missed. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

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

Members in this file: S-tool-procedure. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## search-misses-later-work: entries that bore on a part of the work added after the record search

Members in this file: S-missed-entry. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-intake-twenty-files-klarch-workflow.

## transcript-unrecognised-record-types: the transcript reader names harness types it does not class

Members in this file: C1. The cluster is analysed in the analysis of 2026-11-26-thaum-casting-announced-costs-slice-klarch-workflow.

## slice-harvest-move-by-hand: the move of a landed slice's spec under `harvested/` is carried by hand

Members in this file: S-mechanical-tasks. The cluster is analysed in the analysis of 2026-11-27-knowledge-architect-cargo-reader-slice-klarch-workflow.

## mutate-run-gaps: gaps of `cargo x mutate run` met by reviewers and sessions

Members in this file: C2. The cluster is analysed in the analysis of 2026-11-27-thaum-cost-parts-klarch-workflow.

## plain-word-slug-false-finding: a string literal or a plain word equal to a new slug is reported as the slug written plainly

Members in this file: C3, S-reference-no-checked-form. The cluster is analysed in the analysis of 2026-12-01-ventus-protocol-slice-2-klarch-workflow.

## installed-skill-not-loaded-before-writing: heads written into design homes without the decision-recording skill loaded

Members in this file: W2. The cluster is analysed in the analysis of 2026-12-05-knowledge-architect-component-cut-grounds-klarch-workflow.
