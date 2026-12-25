---
kind: defect
---
# A reviewer launched on a branch that changes its role runs with the old edition

Claude Code takes a role from the directory where the session started, and says nothing when the checkout under review has another
edition. `design@methodology@agent-definitions` explains it. So a new standard goes untried on the branch that introduces it. We know of no harm so far.

The Review method warns about it and asks for a session started in the feature worktree, which a session that is already running cannot do.
It happened in two sessions on 7 December 2026 and in one on 25 December, where three of five reviewers of a branch that changed every role
were not told. An instruction was in place each time. This repository meets it most, since other projects rarely change a role except in an upgrade.

## Leads

- The role itself could tell the agent to compare it with the edition in the assigned checkout, and to follow that one if they differ. Then nothing depends on
  the caller's memory. The roles already say this about AGENTS.md.
- `worktree take` could print a line when the definitions in the slot differ from those of the principal checkout.
