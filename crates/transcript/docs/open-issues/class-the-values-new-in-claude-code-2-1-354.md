---
kind: observation
---
# Claude Code 2.1.354 writes two values the transcript reader does not know

`transcript list` reported them on 23 December 2026. Nothing is lost
today, but every run asks its reader to report the gap.

- **`attachment.type` `budget_usd`**, 134 lines, holds `used`, `total` and
  `remaining`. It looks like a spending counter without any message.
- **`attachment.origin.kind` `unclassified`**, 70 lines, all in files of
  subagents, on a `queued_command` that also holds `forwardedIntent`. Those
  read were the owner's own messages, copied by the harness for a subagent.
  The reader labels them `injected unknown`, so `--conversation` keeps them.

## Leads

Take the inventory with `cargo x transcript-kinds` first, per
`design@transcript@format-classed-on-the-inventory`. A label of its own for
a forwarded message would show a reviewer which of the owner's words an
agent had received.
