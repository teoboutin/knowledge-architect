# How Claude Code and Codex behave

What we observed, measured or read about the harnesses, kept together
because several components rely on it. The transcript reader, the worktree
pool, setup and the methods each meet the same behaviour from another side.
None of it depends on code of ours that launches a harness.

Each finding names the version and how we know. *Probed* means that the
installed program ran against a scripted local server in place of a model.
That shows what the harness sends, accepts and prints, and nothing about
how a model behaves. Harnesses change every few days, so check a detail
again before building on it.

- `grounding-area@harnesses@native-agents` — Agents the harness launches itself, from definition to report
- `grounding-area@harnesses@instruction-files` — Which instruction files reach a session or an agent
- `grounding-area@harnesses@agent-commands` — The shell an agent's commands run in, and what they leave behind
- `grounding-area@harnesses@headless-runs` — Running Claude Code and Codex from a script
- `grounding-area@harnesses@claude-worktrees` — Claude Code worktree names, working directories and historical session evidence
- `grounding-area@harnesses@mcp-clients` — How both harnesses use an MCP server
- `grounding-area@harnesses@web-access` — Access to external evidence from a worker
- `grounding-area@harnesses@stored-sessions` — The files that hold sessions: where they are, who wrote a line and what is missing
