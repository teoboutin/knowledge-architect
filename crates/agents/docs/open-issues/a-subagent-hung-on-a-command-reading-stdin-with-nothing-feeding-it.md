---
kind: observation
---
# A subagent hung for 53 minutes on a shell command that read stdin with nothing feeding it

## Summary

The examples below concern the old installation. References in excerpts are paraphrased.
For exact wording see this filename in the former agent-skills issue register before migration.

A subagent implementing a step of the spec of the permanent worktree slots ran a shell command
holding a stray `cat >> /dev/null`, which read stdin; nothing fed it, so the command waited for
53 minutes until the owner asked whether the agent was stuck and the session killed the `cat`.
One instance; whether it recurs is not known.

## Details

### What

Seen once, in the session that implemented the permanent worktree slots, on 2026-12-05, in the
subagent of its step 2 (the worktree operations of the git library). The harness gave the
subagent's shell no input and no timeout that ended the command: the `cat` waited until the
session found its process and killed it, which lost nothing, since it discarded what it read.
The session's later briefs added "never a shell command that reads stdin with nothing feeding
it"; no installed text says it. It does not reproduce on demand: it needs an agent to write such a
command.

### Why it matters

A hung subagent costs the wall time of a whole batch while it holds a slot of the pool, and the
dispatching session cannot see it hang, since a subagent's progress is not shown until it returns:
here 53 minutes passed before the owner asked.

### What would close it

A second instance in a transcript of this repository or of an adopting project, which promotes it
to `defect` and argues an instruction in the review's invariants or the development skill under
skill “knowledge-architect-agent-configuration / admission-standard”; or a harness that ends a command
reading stdin with no input, which closes it with no instruction.
