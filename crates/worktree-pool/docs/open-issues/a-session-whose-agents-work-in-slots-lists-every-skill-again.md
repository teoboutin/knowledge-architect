---
kind: observation
---
# Does a session rediscover project-owned skills inside pool worktrees?

## Summary

Check discovery for project-owned skills in nested worktrees, including the shared pool.

The examples below concern the old installation. References in excerpts are paraphrased.
For exact wording see this filename in the former agent-skills issue register before migration.

After the agents a session dispatched worked in slots of the worktree pool, the `claude` harness
listed every skill of the project a second time in the dispatching session, once for each slot,
scoped to that slot's directory, though the session's own shell never entered a slot. Each copy
stays in the session's context for every later turn. Which act of the agents brings the listing is
not established.

## Details

### What

Instances seen:

- This repository, the session of 2026-12-05 that ran the review before the merge of the branch
  that added the pool: reviewers dispatched into slots 1, 7 and 10 worked there, and the harness's
  listing of skills then held every project skill three more times, scoped to
  `.git/klarch/worktrees/1/`, `.git/klarch/worktrees/7/` and `.git/klarch/worktrees/10/`. The
  session ran every command from the main checkout and never ran `cd` into a slot; it read the
  reviewers' reports from their scratch directories, which lie outside every slot.
- This repository, the session that wrote the pool's spec: once that session's own shell entered a
  probe slot, the listing offered a copy of every skill scoped to the slot, and still offered them
  once the slot was removed.
- This repository, the session of 2026-12-06 that edited the code-split scout, on a tree at
  `v0.11.0-390-g65a3caa8`: after seven reviewers dispatched into slots worked there, the harness
  listed every project skill again, scoped to a slot's directory, as W3 of
  2026-12-06-knowledge-architect-scout-units-klarch-workflow reports. That file states no
  reproduction and does not say whether the session's own shell entered a slot.

Conditions: Claude Code, on Linux, a session whose subagents ran their commands in a slot, the
slot holding its own copy of the project's skills, of file “skills/”, since it is a
checkout of the project.
The harness version of the 2026-12-05 session was not recorded.

Ruled out: the dispatching session's working directory, which never left the main checkout in the
2026-12-05 session, so the rule of decision “dispatcher-never-enters-a-slot” does not
prevent the listing.

Not established: whether the listing comes from a subagent's working directory, from a file a
subagent read or edited in the slot, or from a path in a tool call's output; and whether it
reproduces with one subagent and one slot. It would reproduce with one dispatch: take one slot,
dispatch one agent that runs `ls` in it and reads one file there, release, and compare the
session's listing of skills before and after; then the same with an agent that only runs a
command with the slot's path as its argument from the main checkout.

### Why it matters

Each copy of the listing is a description of every project skill, carried in every later turn of
the dispatching session: the review before the merge of 2026-12-05 gathered thirteen reports, each
from an agent of its own, so one review can add a copy per agent that holds a slot, a cost to the
context of a session that carries its own work, per primer “dispatching-work”. A listing scoped to a slot also offers a session a skill read from a detached checkout, which the
next take resets.

### What would close it

The reproduction above, run once, establishing which act brings the listing; then either an
instruction or a dispatch shape that avoids that act, recorded in
decision “dispatcher-never-enters-a-slot” or a head of its own, or a measurement that the
harness gives no way to avoid it, recorded there as a cost of the pool, and an upstream report to
the harness's maintainers.
