---
kind: defect
---
# On Windows `transcript` can refuse, or miss every session of Claude Code for want of `HOME`

The directory of Claude Code's sessions is looked for through `CLAUDE_CONFIG_DIR` or `HOME` alone. Windows sets `USERPROFILE`. Git Bash adds `HOME`, and
PowerShell does not, as far as we know. We tried both cases on Linux without `HOME`, and neither on Windows.

- Without a store of Codex sessions, the command refuses and exits 2.
- With one, it answers from Codex alone and exits 0. Only the header says that the history of Claude Code could not be read.

The owner has no Windows development machine and does not know what Claude Code does there. They left development on Windows for later.
See `design@knowledge-architect@platforms-served`.

## Leads

Read `USERPROFILE` where `HOME` is unset, as `--redact` does.
