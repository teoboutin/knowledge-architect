---
kind: opportunity
---
# How parallel work is partitioned among agents, who commits and how the parts are merged, is not designed

The examples below concern the old installation. References in excerpts are paraphrased.
For exact wording see this filename in the former agent-skills issue register before migration.

decision “session-carries-its-own-work” lets a session dispatch independent pieces in
parallel, and implementation where a plan document carries the design whole for each piece, and
leaves the partition to each brief. How a plan document partitions work among
agents dispatched in parallel, in a shared tree or in a worktree each, who commits, and how the
parts are merged, is decided by no text. The question could be left to design and planning, in a
later discussion.

## Context

The owner's report: in another project of the owner's, the code modules were split into smaller
units across the whole project by agents dispatched in parallel, one per Component, which made no
commits; the main session committed each part after the agents returned. The owner's motive was
to save time as well as context. The shape the owner named for a later design: parts carried in worktrees of
their own, committed there, then rebase-merged. Such procedures are decisions about how the work is
carried, hard to make while carrying a task, so they could be left to the design and planning
steps.

The facts a design starts from:

- A fresh worktree carries no `target/` directory, measured in
  former rejected / mutate / worktree-holds-the-mutation, so the first build in it is a cold build.
- Parallel target directories filled a shared tmpfs in November 2026. Eleven reviewers
  each had one of 0.7 to 2.3 GB.
- Agents sharing one tree are safe only while their parts touch disjoint files: an amend, a rebase
  or a restore by one loses another's uncommitted content, as
  `design@knowledge-architect@git-typed-by-hand` warns. A worktree per agent removes the
  condition, at the cost of a merge.
- A worktree that holds an agent's durable part of the work is no slot. The freedom that
  `design@knowledge-architect@git-typed-by-hand` gives an experiment in a slot does not extend to it.
- skill “knowledge-architect-review / review-invariants” gives a worktree to a subagent that judges a
  commit and runs the checker, a test, a mutation or a built program, and to no other.
- decision “step-is-no-commit” gives the number of commits to "the implementing
  session", which is ambiguous under a partition among agents.
- A partition by file sends back every item whose fix crosses it: in the branch that repaired the
  checker's finding texts, three waves of implementers in worktrees each held a disjoint set of
  files, and five items needed a file another agent owned; each came back with its evidence and was
  carried by a later agent, and the main session assembled each wave by cherry-picks (the standing
  answers of 2026-11-12-knowledge-architect-finding-repairs-klarch-workflow).
- Four more sessions of this repository combined parallel agents' branches by cherry-pick, each
  procedure written for its session: the intake of forty-seven files, 2026-11-14, four appliers in
  worktrees of their own, stacked in a fixed order, one cherry-pick conflicting in a generated
  `index.md`; the branch on the documentation gate, 2026-11-16, commits copied with
  `git cherry-pick -x`, whose trailer cites the source commit, a SHA no merge keeps, removed by a
  history edit before any check ran; the branch on mutation survivors, 2026-11-16, repairs split
  over three agents by area, then cherry-picked in order with a per-file check that each agent's
  files landed as written; the branch on the record search's workflow, 2026-11-16, three
  implementers on sibling branches, combined with no conflict and every gate passing (the
  standing answers of 2026-11-15-knowledge-architect-intake-forty-seven-files-klarch-workflow,
  2026-11-16-knowledge-architect-doc-gate-and-lints-klarch-workflow and
  2026-11-16-knowledge-architect-mutation-survivors-klarch-workflow, and P2 of
  2026-11-16-knowledge-architect-record-search-workflow). The doc-gate branch and the record-search
  branch each worked from a spec whose work dispatched agents in parallel, which this entry's
  trigger names, and neither retrospective file reports a partition designed by its discussion.
- Two more sessions of this repository carried dispatched agents' commits onto the branch by hand:
  the first slice of the per-crate changelogs, 2026-11-26, from each agent's worktree, by
  cherry-picks, a rebase with a range-diff check and a fast-forward; and the intake of twenty files,
  2026-11-26, the branches of five agents by cherry-pick, one conflict resolved by hand, which its
  file counts among the work an agent could carry, each step relying on details the session held
  from its exchange with the owner (the standing answers of
  2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow and
  2026-11-26-knowledge-architect-intake-twenty-files-klarch-workflow). The second file reports that
  the owner declined to take the combination in as a tool.

- On 24 December 2026 the last parts of our record were migrated at once, by one writer for each area, in a worktree and on a branch of its
  own. Putting them together showed two mistakes that no conflict or failing test reported.
  - An agent moved its branch to the new tip with `git reset` and kept its older files. Its commit removed three repairs that had
    just been merged, with their tests. The number of tests fell from 1,823 to 1,813, which gave it away. Tell writers to rebase, and
    compare what a branch changes with the commit its files come from.
  - Two branches repaired the same problem in different ways, each right alone. Only a conflict in one line showed it.

The current pool gives each worker a separate checkout and scratch directory.

## Why it matters

A session that partitions work among parallel agents with no design either serialises it, losing the
time the owner's report shows saved, or lets agents edit one tree and risks the content loss above.

## Possible resolution

A design discussion, under skill “knowledge-architect-design”, that designs the partition, who
commits and how the parts are merged, from the facts this entry gives, and records it as a design
head of agent-skills. No event gates it: the workflow carries parallel work by each brief's
judgement meanwhile, so the work adds a capability on a new subject rather than repairing one the
workflow needs.
