# 2026-12-05-knowledge-architect-permanent-worktree-slots-klarch-workflow

- **Received file**: 2026-12-05-knowledge-architect-permanent-worktree-slots-klarch-workflow.md, the workflow file of a retrospective of this repository.
- **Version used**: "knowledge-architect built from the project's own source, at the main commit the session started from, `git describe --tags`: v0.11.0-117-g4d339962. Branch `permanent-worktree-slots`. The tree was clean at the start.".
- **Analysed against**: main at `v0.11.0-412-g5c7aed39`.
- **The search's verdicts on the sections this file holds**:

  - `design@agent-skills@slot-users`: constrains, respect.

## mutation-slot-in-main-tree-misjudged: a project skill's rule on mutations misjudged once the installed text sent mutations to a slot

Members: 2026-12-05-knowledge-architect-permanent-worktree-slots-klarch-workflow its answer on a
project skill missed.

- **a. What it says.** "Not missed, but misjudged": this repository's development skill keeps a
  mutation of the cargo configuration outside the main tree; after the branch's own change of the
  installed text sent every mutation to a slot of the pool, which lies inside the main tree, the
  session judged no edit of the project skill owed. Two reviewers caught the conflict, and it was
  repaired before the merge. No proposal.
- **b. Whether it still applies.** No: repaired on the branch, now on main, by 884d9c09
  (`v0.11.0-153`), "[agent-config, knowledge-architect] The review before the merge, this
  repository's instructions: a mutation of the cargo configuration never runs in a slot, and the
  session enters a slot by no edit either". On main, `skill@klarch-development@other-checkouts`: "A
  slot of `cargo klarch worktree` lies inside the main tree, under `.git/klarch/worktrees/`, so such
  a mutation never runs in a slot: its worktree is added by hand outside the main tree, and removed
  once the mutation is done", per `design@agent-skills@cargo-configuration-outside-the-pool`.
- **d. Its kind.** A slip caught by review before the merge, the review working; it names this
  repository's own instruction from a workflow file, so it is not a row of
  `issue@agent-skills@caught-slips-are-tallied-by-instruction`, which takes this repository's own
  instructions from its project file alone, per
  `skill@klarch-retrospective-intake@received-analysis`. The same slip is a line of the project
  file's answer on caught slips, "`skill@klarch-development`, 'A mutation of the cargo configuration
  runs in a worktree outside the main tree'", which the section caught-slips-tally of this batch
  takes as a row.
- **h. The proposal.** No change. Held by the session.

Default: no change, already repaired.
Outcome: decided by the session: no change, a slip caught before the merge and repaired by 884d9c09. Ground: the project skill on main states the slot case, and the review of that branch caught and repaired the conflict as `skill@knowledge-architect-review` intends.

## reword-has-no-command: rewording an older commit's message is carried by a hand-written script

Members in this file: S-scripted. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice.

## installed-file-change-answers: the answers on an installed file changed

Members in this file: S-installed-change. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## caught-slips-tally: the answers on caught slips of the received files, tallied by instruction

Members in this file: S-caught-slips. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## references-without-backticks-answers: the answers on a reference written without backticks

Members in this file: S-backticks. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## code-rules-too-strict-answers: the answers on a rule about code, tests or splits too strict

Members in this file: S-rules-strict. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## agent-could-carry-answers: the answers on work an agent could have carried

Members in this file: S-agent-work. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## conclusion-wrong-answers: the answers on a returned conclusion that proved wrong

Members in this file: S-wrong-conclusion. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## review-cost-answers: the review-cost counts of every received workflow file

Members in this file: S-review-cost. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## tools-set-up-answers: the generic part of each tool or procedure the sessions set up

Members in this file: S-tools. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## transcript-unrecognised-record-types: the transcript reader names harness types it does not class

Members in this file: C2. The cluster is analysed in the analysis of 2026-11-26-thaum-casting-announced-costs-slice-klarch-workflow.

## head-split-review-cascade: a repair that splits a head owes a re-review whose own split owes another

Members in this file: W1. The cluster is analysed in the analysis of 2026-11-27-knowledge-architect-cargo-reader-slice-klarch-workflow.

## commit-message-check-before-commit: a commit message is judged only after its commit exists

Members in this file: C1, S-unfinished. The cluster is analysed in the analysis of 2026-11-27-knowledge-architect-cargo-reader-slice-klarch-workflow.

## light-verdict-understates-conflict: a light verdict given to an entry the work contradicted

Members in this file: S-search-missed. The cluster is analysed in the analysis of 2026-12-01-knowledge-architect-version-lockstep-kept-klarch-workflow.

## question-label-collisions: labels put to the owner collided in a milestone and in a branch's messages

Members in this file: W2. The cluster is analysed in the analysis of 2026-12-04-ventus-shared-service-rescope-klarch-workflow.
