---
kind: todo
---
# The agent configuration serves one provider's harness

## Summary

On the owner's word, take in Codex alongside Claude Code. The checker accepts only `claude`
in the list of harnesses. A project cannot declare Codex alone or both harnesses together.

## Details

### What

Record the supported harnesses in the design. Decide what the checker requires and the installer
writes for each combination, including how an agent gets the primer, the instructions of a
Component, the skills and the agents. The design skill's fallback for a session without the
Workflow tool reads the saved workflow's script to build the searchers' briefs. A Codex project
that lacks that script needs a way to run the search too.

Read each use of `goal@serves-one-kind-of-project` that assumes Claude Code alone, including
`design@check@agents-table` and `design@transcript@transcript-reads-claude-code-alone`.
Decide how the activities that read transcripts get those of Codex.

### Why it matters

`goal@supported-agent-harnesses` requires each combination in one project.
`goal@agents-get-a-complete-workflow` covers the activities an agent must be able to carry out
under each harness.

### What would close it

A project can set up, check and use the complete workflow with Claude Code alone, Codex alone
or both together. The checker and installer tests cover all three and the empty list, which
keeps checker-only use possible.
