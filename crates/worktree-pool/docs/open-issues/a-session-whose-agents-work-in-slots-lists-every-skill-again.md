---
kind: observation
---
# Does a session rediscover project-owned skills inside pool worktrees?

After the agents of a session worked in slots of the pool, Claude Code listed
every skill of the project again in that session, once for each slot. Each
copy stays in context for every later turn. The act that brings a listing to
an agent is now known. How it reaches the main session is not.

This repository no longer ships skills, so the cost falls on projects that
have their own.

## What brings it

All six listings found in local transcripts, under 2.1.337 and 2.1.346, followed
a Read of a file in a checkout that holds .claude/skills/. The documentation
describes this for subdirectories. See
`grounding@harnesses@second-agents-file`. The six records are in the agents'
transcripts.

## Context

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

Not established: how a listing given to an agent reaches the session that
launched it, and whether current versions still do this.

## Why it matters

Each copy of the listing is a description of every project skill, carried in every later turn of
the dispatching session: the review before the merge of 2026-12-05 gathered thirteen reports, each
from an agent of its own, so one review can add a copy per agent that holds a slot, a cost to the
context of a session that carries its own work, per primer “dispatching-work”. A listing scoped to a slot also offers a session a skill read from a detached checkout, which the
next take resets.

## Possible resolution

Take a slot in a project with skills, have one agent read a file there, and
compare the main session's list before and after. If the copies still
arrive, record them as a cost of the pool and report it upstream.
