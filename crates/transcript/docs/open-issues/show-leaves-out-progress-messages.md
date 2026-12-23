---
kind: observation
---
# `transcript show` leaves out progress messages stored as thinking

Claude Code 2.1.354 stores some messages of the agent in blocks of type
`thinking`. The reader drops every such block, so `show`, `search` and
an extract made from them miss these messages without saying so.

In one session of 23 December 2026, 31 of 167 thinking blocks held
text. The others were empty. The text reads as a short progress report
addressed to the owner, such as the reviewers about to be launched and
why.

## Leads

- Find out whether the owner saw these messages. Ask them, or run a
  session and compare its screen with its file.
- If they were shown, print them under a label of their own. A reviewer
  checking what the owner was told needs them.
- If they were not, say in the header how many were left out.
