---
kind: opportunity
---
# The plan of a reword does not show that a message body was damaged

`reword` prints the old and the new first line of each message. The body can
have changed without a sign of it.

- On 7 December 2026 every message of a series had gained a blank line at its
  end, since `git log --format=%B` adds one. The plan said that it would succeed. A
  diff made by hand found it.
- Two rewordings of that month lost text because the shell ran what stood
  between backticks. Both had to be undone, per `design@history@old-head-kept`.

## Leads

- Show a diff of each message, or the number of lines added and removed. Long
  plans are read less carefully, and the owner asked for short output.
- Point out a message that gains blank lines at its end, or whose only change is
  there. The tool these commands came from trimmed them.
