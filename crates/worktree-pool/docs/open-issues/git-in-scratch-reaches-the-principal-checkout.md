---
kind: defect
---
# Git run in a scratch directory acts on the principal checkout

`worktree take` prints a scratch directory below
.knowledge-architect/worktrees/ in the principal checkout. The directory is
no repository. Git looks upwards and finds the principal checkout, so
`git add -A` in a scratch directory stages whatever is unfinished there.

This happened to two reviewers whose trial project had failed to appear. See
`grounding@methodology@failed-directory-changes`. The principal checkout
was clean both times, so nothing was lost.

## What to consider

The roles now tell an agent to check the repository before using Git in a
trial. That depends on the agent. Could the tool rule it out?

- An empty repository in each scratch directory would stop the search there.
  `klarch init` in a subdirectory would then see an enclosing repository
  and behave differently.
- Scratch outside every checkout would do the same. An agent's sandbox may
  allow the project directory alone.
- `GIT_CEILING_DIRECTORIES` stops the search for commands that inherit it.
  The pool does not start the agents, so it cannot set it for them.
