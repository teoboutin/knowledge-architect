# 2026-12-05-knowledge-architect-permanent-worktree-slots

- **Received file**: 2026-12-05-knowledge-architect-permanent-worktree-slots.md, the project file of a retrospective of this repository.
- **Version used**: "knowledge-architect: built from this repository's source (pin `\"self\"`). Main commit at the session's start: `4d339962`, `git describe --tags` v0.11.0-117-g4d339962. Branch `permanent-worktree-slots`. The tree was clean at the start." / "The project: main commit `4d339962` (`git rev-parse --short`), the same branch, a clean tree.".
- **Analysed against**: main at `v0.11.0-412-g5c7aed39`.
- **The search's verdicts on the sections this file holds**:

  - `design@xtask@gates-list-primary-home`: conflicts, check-reversal.
  - `design@knowledge-architect@blocking-jobs`: conflicts, check-reversal.
  - `design@knowledge-architect@ci-trigger-shape` (seed): conflicts, check-reversal.
  - `design@knowledge-architect@post-merge-platform-read` (seed): conflicts, check-reversal.
  - `design@knowledge-architect@one-required-context`: constrains, respect.
  - `design@knowledge-architect@other-systems-on-each-pull-request` (seed): constrains, respect.
  - `rejected@knowledge-architect@ci-skips-a-draft` (pull-in): constrains, respect.
  - `rejected@knowledge-architect@every-system-blocks-a-merge`: constrains, respect.
  - `rejected@knowledge-architect@ready-and-dispatched-runs` (pull-in): constrains, respect.
  - `design@knowledge-architect@platforms-served`: constrains, respect.
  - `issue@knowledge-architect@the-windows-ci-job-is-spent-in-two-test-binaries-that-start-processes` (seed): touches, respect.
  - `goal@branch-work-shaped-for-review`: constrains, respect.
  - `principle@no-system-a-target-project-uses-is-excluded`: constrains, respect.
  - `rejected@agent-skills@retrospective-finding-straight-to-issue`: constrains, respect.
  - `issue@agent-skills@a-subagent-hung-on-a-command-reading-stdin-with-nothing-feeding-it` (seed): touches, none.
  - `issue@agent-skills@agent-skills-heads-owing-an-argument-on-one-branch`: touches, respect.
  - `issue@check@the-tests-read-the-machine-s-git-configuration` (seed): touches, none.
  - `issue@check@branch-sha-citations-are-judged-within-the-range-only` (seed): touches, none.
  - `design@knowledge-architect@committed-findings-analysis` (seed): constrains, respect.

## pull-request-opens-after-review: the pull request opens after the review, so the platforms run starts late

Members: 2026-12-05-knowledge-architect-permanent-worktree-slots P1.

- **a. What it says.** Point 4 of `instructions@git-workflow` opens the pull request once the
  branch is rebased and the repairs are pushed, so `platforms.yml`, which runs Windows and macOS on
  pull requests only, starts after the review. The owner twice varied the order: first asking the
  merge to wait for the Windows gate, stricter than point 5's read after the merge; then asking the
  pull request opened while the last record-only reviews ran, since they would change no source.
  The Windows job then failed twice, on `core.autocrlf` in two tests of the git crate and on a
  verbatim path prefix in a test of the testing crate, both from step commits present before the
  review started and touched by no repair. Proposal: reopen
  `design@knowledge-architect@ci-trigger-shape` for `platforms.yml` under the design skill, on the
  fact that its failures come from tests written early: the pull request opens once the branch's
  code is final, point 4 reworded, and point 5's read perhaps moved before the merge (net 0).
  Rival named: no change, the owner directing when a branch looks platform-sensitive.
- **b. Whether it still applies.** Yes. Point 4 is the same at the file's start, 4d339962
  (`v0.11.0-117`), line 314 of `path@knowledge-architect@CLAUDE.md`, and on main, line 343: "Once
  the branch is rebased and the repairs are pushed, open its pull request, not as a draft". The
  head on main: "A branch's pull request is opened once the branch is rebased and its review's
  repairs are pushed, per `instructions@git-workflow`, so a run judges the work as it reaches main,
  never a state in the middle of the work, whose verdict has little value and is one more thing an
  agent watches." No commit since 4d339962 changes the workflows' triggers: the two commits that
  touch `path@knowledge-architect@.github/` in that range add lists for a new crate and a Component.
- **c. Whether it is already recorded.** No issue records it. Act verdicts `conflicts`,
  `check-reversal`: `design@knowledge-architect@ci-trigger-shape`, the head the file reopens;
  `design@knowledge-architect@post-merge-platform-read`, which a read before the merge changes;
  `design@knowledge-architect@blocking-jobs`, "a failure on Windows or macOS ... blocks no merge",
  which the owner's first direction, to wait for the Windows gate, went past;
  `design@xtask@gates-list-primary-home`, which names when `platforms.yml` runs. Bounding any shape
  (`constrains`, `respect`): `design@knowledge-architect@one-required-context`,
  `design@knowledge-architect@other-systems-on-each-pull-request`,
  `rejected@knowledge-architect@ci-skips-a-draft`,
  `rejected@knowledge-architect@every-system-blocks-a-merge`,
  `rejected@knowledge-architect@ready-and-dispatched-runs`,
  `design@knowledge-architect@platforms-served`, `goal@branch-work-shaped-for-review` and
  `principle@no-system-a-target-project-uses-is-excluded`.
  `issue@knowledge-architect@the-windows-ci-job-is-spent-in-two-test-binaries-that-start-processes`
  (`touches`) measures the job's length the file cites.
- **d. Its kind.** A defect of the record, wrong for one workflow: the head's premise, that a run
  in the middle of the work has a verdict of little value, fails for `platforms.yml`, whose two
  failures here came from tests written before the review; the file names its cause a structure
  the work did not need, a fixed order the owner varied twice in one session.
- **e. Its scope.** This repository's own CI and `## Git` procedure, the root Component; no
  installed text. The fix reverses part of `design@knowledge-architect@ci-trigger-shape` and may
  touch three more heads.
- **f. A better fix.** The file's own count shows the trade: a branch whose review repairs change
  code pays one more platforms run under the proposal, and a run started by a dispatch instead of a
  pull request satisfies no required check, per the rejected entry on dispatched runs. Opening the
  pull request at a named point, once the code is final, against reading the platforms run before
  the merge for a platform-sensitive branch alone, are two shapes the record does not rank. The
  decision is a reopening, with four heads to read: a design discussion, not an edit now.
- **g. Its route.** An issue, kind `design`, in the root Component.
- **h. The proposal.** Open the issue `issue@knowledge-architect@the-platforms-run-starts-only-once-the-review-is-done` in
  the root's issue home, holding the instance, the reopened premise and the heads it reaches. Held
  by the session.

Default: open an issue.
Outcome: decided by the session: open an issue, `issue@knowledge-architect@the-platforms-run-starts-only-once-the-review-is-done`, kind design, in the root Component. Ground: a fact defeats a premise of `design@knowledge-architect@ci-trigger-shape` for `platforms.yml`, and its reopening reaches `design@knowledge-architect@post-merge-platform-read` and `design@knowledge-architect@blocking-jobs`, a decision for `skill@knowledge-architect-design`.

## items-already-recorded: items the session met that are already recorded

Members: 2026-12-05-knowledge-architect-permanent-worktree-slots recorded.

- **a. What it says.** The project file of the permanent worktree slots lists five items it met as
  already recorded: the 27.2 s cost of the whole-branch `commits` check, in
  `issue@check@branch-sha-citations-are-judged-within-the-range-only`; the 53-minute hang of a
  subagent on stdin, in
  `issue@agent-skills@a-subagent-hung-on-a-command-reading-stdin-with-nothing-feeding-it`; the
  ruling that an instruction at user level gives way to a project instruction, in
  `issue@agent-skills@no-head-argues-an-outside-instruction-s-precedence-or-the-reliance-on-the-harness`;
  `core.autocrlf` in the test helpers, in
  `issue@check@the-tests-read-the-machine-s-git-configuration`; every project skill offered again
  once per slot, in
  `issue@agent-skills@a-session-whose-agents-work-in-slots-lists-every-skill-again`.
- **c. Whether it is already recorded.** Each entry resolves on main and holds the item:
  `cargo klarch show` prints "took 27.2 s of wall time", "hung for 53 minutes", "owner ruled that an
  instruction at user level applies where no project instruction says what to", "now pin
  `core.autocrlf` to `false`" and "once for each slot". Light verdicts:
  `rejected@agent-skills@retrospective-finding-straight-to-issue` and
  `design@knowledge-architect@committed-findings-analysis` (`constrains`, `respect`); the stdin
  issue and the two `check` issues (`touches`, action `none`), the stdin issue noting "no second
  instance, so nothing closes it";
  `issue@agent-skills@agent-skills-heads-owing-an-argument-on-one-branch` (`touches`, `respect`),
  whose members include an outside instruction's precedence.
- **d. Its kind.** An observation: an item already recorded is no finding, per
  `instructions@repository-skills`.
- **h. The proposal.** No change.

Default: no change, already recorded.
Outcome: decided by the session: no change, already recorded. Ground: each of the five items is held by the entry the file names, as `cargo klarch show` on each prints.

## caught-slips-tally: the answers on caught slips of the received files, tallied by instruction

Members in this file: S-caught-slips. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.
