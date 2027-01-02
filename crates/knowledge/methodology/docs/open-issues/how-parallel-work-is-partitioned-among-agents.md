---
kind: opportunity
---
# How parallel work is partitioned among agents, who commits and how the parts are merged, is not designed

`design@methodology@whether-to-hand-implementation-to-an-agent` has what we know about implementation that runs apart, and we give no advice on it. Nothing says how a plan divides it among
agents that work at the same time, whether they share a checkout, who commits and how the parts are merged. Each session works out a
procedure of its own. Without one it does the parts one after another, or lets agents edit one checkout and risks losing content.

The owner reported a case from another project. Agents in parallel, one per component, split the modules of the whole project into
smaller ones. They made no commits, and the main session committed each part after they returned. The owner wanted
to save time as well as context. For a later design they named another shape: parts carried in worktrees of their own,
committed there, then rebased and merged. The question could be left to design and planning, since such a procedure is hard to
work out while carrying out a task.

## What a design starts from

**One checkout or several**

- Agents sharing one checkout are safe only while their parts touch different files. An amend, a rebase or a restore by one loses
  the uncommitted content of another, as `design@knowledge-architect@git-typed-by-hand` warns. A worktree for each removes the
  condition, at the cost of a merge.
- A new worktree has no `target/`, so its first build starts from nothing. Many at once can fill the disk or the memory, as
  `design-area@worktree-pool@slots` reports.
- A worktree that holds an agent's lasting work is no slot. The freedom that `design@knowledge-architect@git-typed-by-hand` gives an experiment in a slot
  does not extend to it.

**Dividing by files**

- Every item whose repair crosses the division comes back. When we repaired the messages of the checker, three waves of agents each
  held separate files, and five items needed a file of another agent. A later agent carried them out.

**Putting the parts together**

- Seven sessions of this repository combined the work of parallel agents by cherry-pick in November 2026, each with a procedure written for that session. Two
  met one conflict each, one of them in a generated file. `git cherry-pick -x` adds a line naming the source commit, whose SHA no
  merge keeps, and it had to be removed from every message. One session checked file by file that each agent's work had landed as written.
- One of these reports counts the combination among the work an agent could carry. Each step relied on details the
  session knew from its exchange with the owner. The owner declined to take the combination in as a tool, and
  the report gives no reason.
- On 24 December 2026 the last parts of our record were migrated at once, by one writer for each area, in a worktree and on a branch of its
  own. Putting them together showed two mistakes that no conflict or failing test reported.
  - An agent moved its branch to the new tip with `git reset` and kept its older files. Its commit removed three repairs that had
    just been merged, with their tests. The number of tests fell from 1,823 to 1,813, which gave it away. Tell writers to rebase, and
    compare what a branch changes with the commit its files come from.
  - Two branches repaired the same problem in different ways, each right alone. Only a conflict in one line showed it.

- On 25 December 2026 about 60 pull requests were merged from agents that worked at the same time, each in a worktree of its own, which is the other shape the owner named.
  A script merged them one after another. Several agents hung on a tool call that got no answer, and six lines of work stood still for two to three hours before
  the session noticed.

This adds a capability and repairs nothing that is broken, so no event has to happen first.
