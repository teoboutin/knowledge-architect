---
kind: defect
---
# On Windows `transcript` can refuse for want of `HOME`

The directory of Claude Code's sessions is looked for through `CLAUDE_CONFIG_DIR` or `HOME` alone. Windows sets `USERPROFILE`. Git Bash adds `HOME`, and
PowerShell does not, as far as we know. The command then refuses. Read in the code.

The owner has no Windows development machine and does not know what Claude Code does there. They left development on Windows for later.
See `design@knowledge-architect@platforms-served`.

## Leads

Read `USERPROFILE` where `HOME` is unset.
