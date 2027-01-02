---
kind: observation
---
# Agents that work in slots make their session list every project skill again

A slot is a checkout, so it holds its own copy of the project's skills. After an agent reads a file there, Claude Code
can list that copy to the agent, and most listings came without such a read, per `grounding@harnesses@reading-in-another-checkout-can-add-its-agents-file`. It also lists it to the session that launched the agent and to
other agents of that session. We do not know how the listing gets there.

This repository no longer ships skills, so the cost falls on projects that have their own.

## What we saw

The transcripts of 14 main sessions, from 5 to 14 December 2026, hold 51 such listings, one of them in another project. Claude Code
was at 2.1.337 and 2.1.346, on Linux, and the pool lay below .git/klarch/. We have tried neither a later version nor today's place.

- A listing took 16,000 characters for the 16 skills of one slot. It stopped growing near 30,000, whether it named 32 skills or 187. It stays in the
  context for the turns that follow.
- After a compaction, the session got one listing that named up to eight slots at once. That accounts for 25 of the 51. The others added slots.
- Agents pay too. 150 agents of these projects started with the copies in their context, before their first tool call.
- None of the sessions had opened a file of the listed slot with its own Read, Edit or Write tool. One of them had also never changed its
  directory to a slot. So keeping the main session out of the slots does not prevent it.
- In one trial the session had entered a slot itself. The copies were still offered after the slot was removed.

A copy also offers the session a skill from a checkout that the next take resets.

## Leads

With a current version, take a slot in a project with skills, have one agent read a file there, and compare the session's list before and after.
Look also at the start of an agent launched afterwards, and at the session after a compaction. If the copies still arrive,
record them as a cost of the pool and report it upstream.
