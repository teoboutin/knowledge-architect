---
kind: defect
---
# On Windows `transcript` can miss the sessions

Two things go wrong, and nothing says so in the second case.

- **The directory is looked for through `CLAUDE_CONFIG_DIR` or `HOME` alone.** Windows sets `USERPROFILE`. Git Bash adds `HOME`, and
  PowerShell does not, as far as we know. The command then refuses. Read in the code.
- **A session of a removed directory is left out.** We resolve the project's root, which on Windows gives a path that begins with `\\?\`. A directory
  that is gone, such as an old worktree, cannot be resolved and keeps its plain spelling. The two never match. Observed on a Windows
  runner of GitHub. On Linux it works.

A session whose directory exists is found. The tests make the directory on Windows for this reason.

The owner has no Windows development machine and does not know what Claude Code does there. They left development on Windows for later.
`design@knowledge-architect@platforms-served` includes it.

## Leads

Read `USERPROFILE` where `HOME` is unset. Bring both sides to one spelling, and test it with a directory that no longer exists.
