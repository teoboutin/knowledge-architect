---
kind: observation
---
# A verdict can miss a late failure, and a patch cannot remove a line that starts with two dashes

A reader of the tool tried both on 24 December 2026, with cases made for the purpose. We know of nobody who met either.

- A command that leaves a process behind can print a failure more than a second after it ended. The tool no longer listens then, and
  the verdict says `SURVIVED` without a word on it. `design@mutate@what-can-leave-a-mutant-or-a-command-behind` has the reasons for the limit.
- `--patch` refuses a patch that removes a line starting with `-- `, a comment in SQL or Lua, since it reads as the header of a file.
  Nothing is written. `--replace` works there.

## Leads

- Say in the verdict that a process of the command was still running.
- Read a patch by the line counts of its hunks, as Git does.
