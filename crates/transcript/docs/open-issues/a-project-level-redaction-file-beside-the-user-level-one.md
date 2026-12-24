---
kind: opportunity
---
# A project's own list of terms to redact

`transcript show --redact` reads the terms to hide from one file for each user. A term that matters to one project is
therefore replaced in the transcripts of all of them, where it may be an ordinary word. The owner had asked for a
"user/project level manifest which is not committed in projects". We built the user's half, and an agent said the project's
could come later. `design@transcript@user-level-redaction-file` explains why.

Nobody has reported a term lost in another project, and we know of nobody who lists any. Take this up when someone does.

## What to settle then

- How a session in a linked worktree finds the file. Git does not carry an ignored file there.
- Whether the project's terms add to the user's.
