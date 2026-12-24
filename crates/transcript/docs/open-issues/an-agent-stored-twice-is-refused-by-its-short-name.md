---
kind: defect
---
# An agent stored twice is refused by its short name, and only half read by its long one

In December 2026 one session on our machine had 54 agents with two files each, one in `subagents/` and one below
`subagents/workflows/`. In all 54 pairs the two files held the same messages. Some had other lines besides. We do not know why Claude Code wrote both.

| What you do | What happens |
| --- | --- |
| `show` or `search --session` with the short name that `search` prints | Refused. The answer gives the same whole id twice. |
| The same with the whole id | Only the first file is read, and nothing says so. `search` could answer "no line matches" about words in the second. A reader showed it with a made-up session. |
| `search --subagents` | Each match is shown twice. |
| `list` | The agent is counted twice. |

Nothing was lost in the pairs we have, so we left it. If the messages of two files ever differ, the second row becomes serious. Reading the files with the same id as one agent would settle all four.
