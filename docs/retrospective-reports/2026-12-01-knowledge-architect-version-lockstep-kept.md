# 2026-12-01-knowledge-architect-version-lockstep-kept

- **Received file**: 2026-12-01-knowledge-architect-version-lockstep-kept.md, the project file of a retrospective of this repository.
- **Version used**: "knowledge-architect built from its own source. The session's tree contained main at `v0.10.0-536-gdeac2f29` when its work began." / "The project's main commit at the start was `deac2f29`." / "Branch `version-lockstep-kept`; the tree was clean.".
- **Analysed against**: main at `v0.11.0-412-g5c7aed39`.
- **The search's verdicts on the sections this file holds**:

  - `design@knowledge-architect@platforms-served`: constrains, respect.
  - `issue@knowledge-architect@the-windows-ci-job-is-spent-in-two-test-binaries-that-start-processes` (seed): touches, respect.
  - `goal@tasks-a-tool-does-better-are-the-tool-s`: constrains, respect.
  - `design@worktree-pool@slot-persistence` (seed): constrains, respect.
  - `rejected@worktree-pool@worktree-made-and-removed-per-review`: constrains, respect.
  - `design@agent-skills@a-scratch-directory-per-subagent`: constrains, respect.
  - `design@agent-skills@slot-users`: constrains, respect.

## macos-job-queued: a macOS job of CI sat queued with no runner

Members: 2026-12-01-knowledge-architect-version-lockstep-kept O1.

- **a. What it says.** During the merge, "the macOS CI job sat queued with no runner for 14 minutes,
  while GitHub's status page showed Actions operational". The session cancelled the run and ran its
  unfinished jobs again, and the run passed. The file judges it "a judgement in the room the
  installed text leaves, so it is no missing instruction", and proposes nothing.
- **b. Whether it still applies.** At `deac2f29`, the file's version, the macOS job was a leg of the
  matrix of `path@knowledge-architect@.github/workflows/ci.yml`, "os: [ubuntu-latest,
  windows-latest, macos-latest]", so it held the merge. On main, macOS runs in
  `path@knowledge-architect@.github/workflows/platforms.yml`, which no merge waits for, per
  `design@knowledge-architect@other-systems-on-each-pull-request`, since 81a8c8cb. A queued macOS
  job no longer holds a merge; it delays only the read after the merge that
  `design@knowledge-architect@post-merge-platform-read` asks for.
- **c. Whether it is already recorded.** No entry records a queued job. The search gives
  `design@knowledge-architect@platforms-served` as `constrains, respect` and
  `issue@knowledge-architect@the-windows-ci-job-is-spent-in-two-test-binaries-that-start-processes`
  as `touches, respect`, the latter on the time a job runs, not on a job that waits for a runner.
- **d. Its kind.** An observation: a behaviour of GitHub's runners, met once, handled by the
  session's judgement where no instruction speaks.
- **e. Its scope.** The root Component's CI; no goal is threatened by one wait of 14 minutes.
- **f. A better fix.** The rival, an instruction for a stuck job, adds a rule for one interaction
  that judgement handled, and the move of macOS out of the blocking workflow already takes the wait
  off the merge.
- **g. Its route.** Nothing.
- **h. The proposal.** No change.

Default: no change, an observation.
Outcome: decided by the session: no change, an observation. Ground: the session's judgement handled the wait, and since 81a8c8cb the macOS job runs in a workflow no merge waits for, per `design@knowledge-architect@other-systems-on-each-pull-request`.

## reviewer-worktrees-made-by-hand: each reviewer's worktree and scratch directory made by hand

Members: 2026-12-01-knowledge-architect-version-lockstep-kept N,
2026-12-01-knowledge-architect-version-lockstep-kept-klarch-workflow S-script-or-hand,
2026-12-05-knowledge-architect-thread-decisions-at-closure-klarch-workflow S-mechanical-tasks,
2026-12-05-knowledge-architect-worktree-pool-spec-klarch-workflow S-mechanical-tasks.

- **a. What it says.** Three sessions made and removed each reviewer's worktree and scratch
  directory by hand, in shell loops of `git worktree add --detach`, eight to ten per review, as
  `skill@knowledge-architect-review@review-invariants` asked; each file says the task was already
  recorded as an issue of this repository, and the third session wrote the spec that schedules a
  command for it. The note N of the project file says the same and asks for no outcome.
- **b. Whether it still applies.** Repaired. At `deac2f29`, the oldest version, the review skill
  read "`git worktree add --detach <path> <commit>`, at a path outside the project"; the files at
  `v0.11.0-96-g84c64c6e` and `v0.11.0-104-g8d389fd4` met the same text. On main the section reads
  "`cargo klarch worktree take --at <commit> --agent <name> --agent <name> ...`, one `--agent` per
  agent of the batch", which hands back each agent's slot and scratch directory: the wording entered
  with cd84aa2b, `v0.11.0-129`, after every member's version. The issue the files name was deleted
  by 7f12ce8e, the commit of the spec that scheduled the command, whose work has since landed.
- **c. Whether it is already recorded.** The search gives
  `rejected@worktree-pool@worktree-made-and-removed-per-review`,
  `design@worktree-pool@slot-persistence` and `design@agent-skills@slot-users` as
  `constrains, respect`, the design that replaced the hand loops.
- **h. The proposal.** No change: already repaired by cd84aa2b. The rewording of older commits that
  the same standing answers name is the subject `reword-has-no-command`, analysed in
  2026-11-26-knowledge-architect-citation-free-slice, and the merge predicate is
  `issue@xtask@the-merge-predicate-has-no-command`.

Default: no change, already repaired.
Outcome: decided by the session: no change, already repaired by cd84aa2b. Ground: `skill@knowledge-architect-review@review-invariants` on main gives each reviewer a slot of `cargo klarch worktree take`, which makes and keeps the worktrees and the scratch directories the files made by hand.

## caught-slips-tally: the answers on caught slips of the received files, tallied by instruction

Members in this file: S-caught-slips. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.
