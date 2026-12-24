---
kind: observation
---
# Results that Codex shortened are not counted or marked

For Claude Code, `show` marks each text that the harness cut and counts the others. For Codex it does neither. About a third of the results in our
Codex sessions were shortened, by `grounding@harnesses@texts-cut-from-a-session`. The text itself says so, in its first lines and at the gap. A reader who prints
the result can see it. One who reads without `--tools`, or a search that finds nothing, gets no hint.

## Leads

- Count them in the header as for Claude Code. A line for each would be too many.
- The separate record of the command can hold more of the output. Check whether `show` already prints it.
