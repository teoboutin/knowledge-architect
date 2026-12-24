---
kind: opportunity
---
# Nothing warns when AGENTS.md nears the length at which Codex cuts it

Codex reads project instructions up to 32 KiB by default and drops the rest, per `grounding@methodology@handbook-file-reads`. The end of the generated
file holds the project map and the lists of methods. An agent that misses them does not know that they exist.

Ours has 27,830 bytes on 24 December 2026, of which the list of goals takes about 3,000. The project map grows with each component, and the list with
each goal. The setup reference explains the limit, and nobody rereads it when they add a component.

## Leads

- `check` or `generate` could say so when the file passes a threshold and `[agents] harness` lists `codex`. A project can raise
  `project_doc_max_bytes`, which we cannot see, so it should not be a finding that fails.
- Leave out the titles of the goals in a project that has very many.
