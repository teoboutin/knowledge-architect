# How Claude Code and Codex behave

This component holds knowledge and no code. Several parts of the project
depend on what the two harnesses do, and each learns something the others
need. Keep it here.

- **Looking for a fact?** Start from `register@harnesses@grounding`. Its areas
  cover agents the harness launches, instruction files, the shell of an
  agent, scripted runs, stored sessions, worktrees, MCP clients and web access.
- **Found something new?** Add it there with the version, the conditions and
  how you know. `design@harnesses@evidence-about-a-harness` says what makes such
  a finding usable later.
- **Which harnesses do we support, and what does that promise?** See
  `design@knowledge-architect@only-claude-code-and-codex-are-supported`.

| Neighbour | What it holds instead |
| --- | --- |
| `transcript` | How we read stored sessions and what we show of them |
| `methodology` | What agents do with the instructions they receive, and what became of delegated work |
| the root's grounding | What the operating system does with processes and memory |
