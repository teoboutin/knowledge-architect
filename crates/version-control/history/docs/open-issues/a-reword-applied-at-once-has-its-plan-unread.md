---
kind: observation
---
# A reword applied at once has its plan unread

Agents often run `reword --apply` without a plan first, send the output to a
file and print its last lines. The plan comes first in that output, so what it says about a
damaged message is missed.

Both rewordings that backticks damaged in December 2026 went this way. The commands ended in
`tail -1` and `tail -2`, which showed the way back or the backup. A search of the transcripts on
one machine that month found 193 calls of `reword` with `--apply`, and each redirected or filtered its output.
We did not count those that had run a plan in an earlier call.

## Leads

- Repeat the counts of changed lines near the `backup:` and `undo:` lines, where agents
  look. Nobody has weighed this against the longer output. In one of the two cases the damaged
  text was a new section, whose count would have looked normal.
