# 2026-11-26-knowledge-architect-citation-free-slice

- **Received file**: 2026-11-26-knowledge-architect-citation-free-slice.md, the project file of a retrospective of this repository.
- **Version used**: "The checker built from this repository's source. Main at `047ac526` (`v0.10.0-346-g047ac526`) when the work began, worked on the branch `citation-free-check`, with no uncommitted changes at the start.".
- **Analysed against**: main at `v0.11.0-412-g5c7aed39`.
- **The search's verdicts on the sections this file holds**:

  - `goal@tasks-a-tool-does-better-are-the-tool-s`: constrains, respect.
  - `design@history@reword-refuses-no-range-another-ref-points-into`: constrains, respect.
  - `design@history@reword-admitted-with-a-dirty-tree`: constrains, respect.
  - `issue@history@the-dropped-options-of-reword-wait-for-triage` (pull-in): touches, respect.
  - `design@history@old-head-kept`: constrains, respect.
  - `design@history@backups-drop-only-what-another-ref-holds`: constrains, respect.
  - `rejected@history@a-backup-dropped-whatever-it-holds`: constrains, respect.
  - `issue@history@backup-refs-of-a-branch-merged-by-rebase-accumulate`: touches, respect.
  - `design@xtask@a-local-task-is-the-maintenance-tool-s` (seed): constrains, respect.
  - `issue@xtask@the-merge-predicate-has-no-command` (pull-in): touches, respect.
  - `issue@agent-skills@the-branch-and-merge-procedures-are-not-yet-a-fixed-part-of-the-workflow`: touches, respect.
  - `design@agent-skills@a-message-repaired-by-amend-only-on-the-newest-commit-with-a-clean-tree` (seed): constrains, respect.
  - `design@agent-skills@a-message-repaired-by-reword-with-a-dirty-tree` (seed): constrains, respect.
  - `issue@agent-skills@the-workflow-shapes-no-branch-s-work-for-review`: touches, respect.
  - `design@agent-skills@version-line-names-the-main-commit`: constrains, respect.
  - `rejected@agent-skills@retrospective-finding-straight-to-issue`: constrains, respect.
  - `issue@knowledge-architect@the-workflow-has-no-skill-for-branch-work-or-releasing` (seed): touches, none.
  - `goal@branch-work-shaped-for-review`: constrains, respect.
  - `principle@an-operation-in-git-s-terms-is-the-library-s`: constrains, respect.
  - `design@agent-skills@plan-read-against-the-record`: constrains, respect.
  - `design@agent-skills@code-claims-scope` (seed): constrains, respect.
  - `goal@only-needed-instructions`: constrains, respect.

## reword-has-no-command: rewording an older commit's message is carried by a hand-written script

Members: 2026-11-26-knowledge-architect-citation-free-slice P1,
2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow C2,
2026-11-26-knowledge-architect-per-crate-changelogs O2,
2026-11-26-knowledge-architect-per-crate-changelogs-klarch-workflow S-hand-work,
2026-11-26-thaum-casting-modes-slice-klarch-workflow C2,
2026-11-26-thaum-casting-modes-slice-klarch-workflow S-hand-work,
2026-11-27-knowledge-architect-changelog-checks-slice P1,
2026-11-27-knowledge-architect-changelog-checks-slice-klarch-workflow C2,
2026-11-27-knowledge-architect-changelog-checks-slice-klarch-workflow S-mechanical,
2026-11-27-knowledge-architect-changelog-command-slice-klarch-workflow S-mechanical,
2026-11-29-knowledge-architect-per-crate-changelogs-conversion-klarch-workflow S-script-or-hand,
2026-11-30-knowledge-architect-transcript-redact P2,
2026-11-30-knowledge-architect-transcript-redact-klarch-workflow C2,
2026-11-30-knowledge-architect-transcript-redact-klarch-workflow S-script-or-hand,
2026-12-01-ventus-protocol-slice-1-klarch-workflow C4,
2026-12-01-ventus-setup-to-protocol-design-klarch-workflow C4,
2026-12-02-thaum-pin-move-0-11-0-klarch-workflow W3,
2026-12-04-ventus-shared-service-rescope-klarch-workflow S-scripts,
2026-12-05-knowledge-architect-component-cut-grounds P1,
2026-12-05-knowledge-architect-component-cut-grounds-klarch-workflow C1,
2026-12-05-knowledge-architect-component-cut-grounds-klarch-workflow S-scripted,
2026-12-05-knowledge-architect-goal-case-answer-by-layer-klarch-workflow C2,
2026-12-05-knowledge-architect-one-bounded-path-klarch-workflow S-scripted,
2026-12-05-knowledge-architect-permanent-worktree-slots-klarch-workflow S-scripted,
2026-12-05-knowledge-architect-six-issue-fixes-klarch-workflow C1,
2026-12-05-knowledge-architect-six-issue-fixes-klarch-workflow S-mechanical-tasks,
2026-12-05-knowledge-architect-split-reach-rule-klarch-workflow S-mechanical-tasks,
2026-12-05-ventus-backend-protocol-slice-5-klarch-workflow C4,
2026-12-06-knowledge-architect-consumer-interface-and-thread-slug-klarch-workflow S-mechanical-tasks

- **a. What it says.** In 29 items of 24 files, from this repository and from two adopting projects,
  a session rewords the message of a commit that is not the newest by a hand-written procedure: a
  `git filter-branch --msg-filter` script with its two checks and the deletion of the backup refs,
  as `instructions@git-workflow` point 2 then said, or `git commit-tree` and `git update-ref`, or a
  non-interactive `git rebase -i` driven by `GIT_SEQUENCE_EDITOR`. The workflow files blame
  `skill@knowledge-architect-review@what-review-leaves`, which then repaired a mistaken message "by
  a history edit of the branch after that", and ask for a command that rewords named commits, keeps
  every tree and checks it; some add that the command run `cargo klarch commits` on the range, or
  delete the backup refs. P1 of the citation-free slice's project file asks besides whether the
  rewords of several review rounds may be gathered into one pass, to save the three checks of each
  pass.
- **b. Whether it still applies.** No: the command exists on the main branch. At the version of the
  first member, `v0.10.0-346-g047ac526`, point 2 of the root, `path@knowledge-architect@CLAUDE.md`,
  read: "To reword the message of a commit that is not the newest, without a rebase that opens an
  editor, which the harness refuses: write a script that reads a message on stdin and writes the
  reworded one, then run `git filter-branch -f --msg-filter '<script>' origin/main..HEAD` with a
  clean tree." Commit c79a25a4, `v0.11.0-239-gc79a25a4`, added `klarch history reword` and
  `klarch history backups`, and commit 1a823280, `v0.11.0-240-g1a823280`, made the review skill and
  point 2 name it. On the main branch, `path@agent-skills@content/skills/review/SKILL.md`, in the
  bullet on a commit message carrying a mistake, reads that the message is repaired by amending
  while it is the newest commit with a clean tree, "and otherwise by `{{command}} history reword`,
  which replaces only the messages it names, keeps every tree, and leaves uncommitted work in the
  index and the working tree untouched"; point 2 of the root gives the command with
  `--message-for <commit> <file>`, the option repeated for each commit, a plan printed before
  `--apply`, the tree at HEAD checked unchanged and the old head kept in a backup ref. Every member
  of this repository names a main commit older than `v0.11.0-239`: the newest are
  `v0.11.0-190-g2c3e6b7a` (the six issue fixes, and the consumer interface and thread slug). The
  members of the two adopting projects name the published 0.10.0 or 0.11.0, which do not hold the
  command; the `Next release` sections of `path@cli@CHANGELOG.md` and
  `path@agent-skills@CHANGELOG.md` list it, so they receive it with the next release. P1's question
  falls with the procedure: one run of the command rewords every message it names, so a pass costs
  one command and its plan, whichever round found the message.
- **c. Whether it is already recorded.** The verdicts give
  `design@agent-skills@a-message-repaired-by-reword-with-a-dirty-tree` (constrains, respect), which
  names the command as the repair; the asks the command left out, a filter or a replacement over
  several messages, wait in `issue@history@the-dropped-options-of-reword-wait-for-triage` (touches,
  respect), and the members' `--msg-filter` scripts are the need its options would serve. The
  members cite the former slug `the-reword-the-fold-and-the-merge-predicate-have-no-command`, which
  the tree holds as `issue@xtask@the-merge-predicate-has-no-command`; the fold of a repair stays
  scheduled by `milestone@plans@history-commands`, and no member asks for it.
- **h. The proposal.** No change: every member predates the command, and the main branch delivers it
  at both sites the members blame. The ask to run `cargo klarch commits` inside the reword is no
  part of the command's design and no member argues it beyond the convenience; it is left to
  `issue@history@the-dropped-options-of-reword-wait-for-triage` only if a later file asks it again.

Default: no change, already repaired by c79a25a4 and 1a823280.
Outcome: decided by the session: no change, already repaired. Ground: c79a25a4 added `klarch history reword`, 1a823280 made `skill@knowledge-architect-review@what-review-leaves` and `instructions@git-workflow` point 2 name it, and every member names a version older than both.

## plan-builds-claims-unverified: a false claim about the code in a slice's builds, left by the plan reviews

Members: 2026-11-26-knowledge-architect-citation-free-slice P2

- **a. What it says.** The spec of slice 1 of the per-crate changelogs said under "Builds" that
  "`[walk.citation-free]` becomes a built-in table, so its name is taken from every extension",
  while an extension claims only top-level tables and `[walk]` is already built in. The reviews of
  the plan documents left the sentence; the code-split scout caught it at the design audit, which
  corrected it in place. The file blames `agent@knowledge-architect-code-claims-reviewer`, calls the
  miss a lapse with no fix in text, and asks the intake to weigh whether it recurs before the
  reviewer's brief names the "Builds" sections.
- **b. Whether it still applies.** The reviewer's scope covers the case at both versions. At
  `v0.10.0-346-g047ac526` and on the main branch alike,
  `path@agent-skills@content/agents/code-claims-reviewer.md`, in its scope, reads: "a plan document:
  every such statement in it. A plan document describes existing code freely, and those descriptions
  are claims, not bets". A sentence of the "Builds" section that states what the code does now, as
  the claim on what an extension claims did, is such a statement.
- **c. Whether it is already recorded.** The verdicts give `design@agent-skills@code-claims-scope`
  (constrains, respect), whose scope already "reads, beside a plan document's statements, every
  statement about code a branch's diff writes", and `goal@only-needed-instructions` (constrains,
  respect): the workflow is "not a text that gains an instruction for each edge case or lapse
  found". No issue records a false claim of a "Builds" section, and no other member of this intake
  reports one.
- **d. Its kind.** A lapse: the instruction exists, is clear, and the reviewer did not apply it to
  one sentence. One occurrence, so no recurrence at one point of delivery.
- **e. Its scope.** The installed agent's text, owned by `agent-skills`; it threatens no goal.
- **f. A better fix.** The rival the file names, the brief naming the "Builds" sections, adds a
  structure to a scope that already says "every such statement"; the fact that decides is the
  scope's own words, which leave no section of a plan document out. No change wins.
- **g. Its route.** Nothing.
- **h. The proposal.** No change: a lapse of a clear instruction, seen once, which the design audit
  caught as it exists to.

Default: no change, a lapse.
Outcome: decided by the session: no change, a lapse. Ground: the scope of `agent@knowledge-architect-code-claims-reviewer` covers every statement about the code in a plan document, per `design@agent-skills@code-claims-scope`, and a lapse seen once is repaired by no text, per `skill@knowledge-architect-retrospective-intake@admission-rules`.

## no-interaction-found: interaction sections that report none

Members: 2026-11-26-knowledge-architect-citation-free-slice I,
2026-11-26-knowledge-architect-per-crate-changelogs I,
2026-11-27-knowledge-architect-cargo-reader-slice I-interaction,
2026-11-29-knowledge-architect-per-crate-changelogs-conversion I,
2026-11-29-knowledge-architect-per-crate-changelogs-conversion-klarch-workflow I,
2026-12-04-knowledge-architect-scoped-record-search S-interactions,
2026-12-05-knowledge-architect-six-issue-fixes interaction-none,
2026-12-05-knowledge-architect-six-issue-fixes-klarch-workflow interaction-none.

- **a. What it says.** Each member reports no interaction between the installed text and this
  repository's instructions, or between the installed text and the project's, in the words "None",
  "None found" or "None found between the installed text and the project's instructions". The
  project file of the citation-free slice adds that its C2's tool would be a maintenance command
  beside the reword procedure of its P1; both are members of `reword-has-no-command`, which analyses
  them.
- **d. Its kind.** An observation: no member blames a text, so no member holds something its own
  file's findings do not already carry.
- **h. The proposal.** No change.

Default: no change, observations.
Outcome: decided by the session: no change, observations. Ground: every member reports none, and the one remark beyond "none" is carried by the subject `reword-has-no-command`, per `skill@knowledge-architect-retrospective-intake@what-to-establish` item d.
