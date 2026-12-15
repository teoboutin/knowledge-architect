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
Give the transcript commands a common model and output with a reader for each harness.
Compare the evidence each reader can recover against what
`design@agent-skills@transcript-reviewer-agent` needs. Distinguish the owner's own words from
injected text, preserve the order of findings and responses, and show where evidence is
missing, cut or of uncertain origin.

In particular, `agent@knowledge-architect-transcript-reviewer` asks for `transcript show`
with `--full`, which prints retained texts whole, and omits `--tools`, which keeps tool calls
and results. Decide how to check for a claim without evidence or an action the owner should
have heard about. A tool request alone cannot show whether the action succeeded, and an
assistant message in a log need not have been shown to the owner.

### Why it matters

`goal@supported-agent-harnesses` requires each combination in one project.
`goal@agents-get-a-complete-workflow` covers the activities an agent must be able to carry out
under each harness.

### What would close it

A project can set up, check and use the complete workflow with Claude Code alone, Codex alone
or both together. The checker and installer tests cover all three and the empty list, which
keeps checker-only use possible.
