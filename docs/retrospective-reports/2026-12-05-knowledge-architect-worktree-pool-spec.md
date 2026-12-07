# 2026-12-05-knowledge-architect-worktree-pool-spec

- **Received file**: 2026-12-05-knowledge-architect-worktree-pool-spec.md, the project file of a retrospective of this repository.
- **Version used**: "The main commit the session's tree contained when its work began: `8d389fd4` (`v0.11.0-104-g8d389fd4`). Branch `worktree-pool-spec`, from a clean tree.".
- **Analysed against**: main at `v0.11.0-412-g5c7aed39`.
- **The search's verdicts on the sections this file holds**: none other than `unrelated`.

## empty-worktree-directories: three empty directories under the old worktrees location

Members: 2026-12-05-knowledge-architect-worktree-pool-spec obs-empty-worktree-dirs.

- **a. What it says.** Under "Other observations, not findings": three empty, unregistered
  directories under the worktrees directory of `.claude` in the main checkout, left by an earlier
  session, were reported to the owner and dropped. It blames no text and proposes nothing.
- **b. Whether it still applies.** The instruction that placed a test worktree there, "create a
  worktree in a place where it pollutes nothing, such as the worktrees directory under .claude",
  which the file quotes, left the root `CLAUDE.md` in 7855b541, which gives a slot of the pool in
  its place, per `instructions@git-workflow` point 2. The directories are a state of one machine,
  which no commit holds.
- **d. Its kind.** An observation.
- **h. The proposal.** No change: no text produced the directories since 7855b541, and what the
  owner does with a directory of the owner's machine is no work of the project.

Default: no change, an observation.
Outcome: decided by the session: no change, an observation. Ground: the file reports a state of one machine and blames no text; the instruction that led sessions to that location was replaced in 7855b541.

## watch-survives-clear: a background watch re-invoked the session after a clear

Members: 2026-12-05-knowledge-architect-worktree-pool-spec obs-background-watch.

- **a. What it says.** Under "Other observations, not findings": a background watch started before
  the owner cleared the conversation, the read of the `platforms` run after a merge, re-invoked the
  session after the clear; it passed. The file says "Nothing to change", and blames no text.
- **d. Its kind.** An observation: a behaviour of the harness, which the session met and which
  produced no defect.
- **h. The proposal.** No change.

Default: no change, an observation.
Outcome: decided by the session: no change, an observation. Ground: the file blames no text and reports no defect; the watch did the work `instructions@git-workflow` point 5 asks of it.

## caught-slips-tally: the answers on caught slips of the received files, tallied by instruction

Members in this file: caught-slips. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## no-finding-on-project-instructions: no finding on this repository's own instructions

Members in this file: findings-none. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-intake-twenty-files.
