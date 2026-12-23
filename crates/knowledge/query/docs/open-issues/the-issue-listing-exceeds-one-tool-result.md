---
kind: observation
---
# The whole issue listing is too large for one tool result, and half of it is column padding

A project-wide `issues` listing can exceed a tool result. Investigation
suggests narrower searches for diagnosis, but someone surveying all
issues can still receive only a preview.

## Context

Measured once on 2026-12-17 over this repository, at the commit "[plans] Retire the executable methodology
milestone after integration review": `cargo klarch issues` prints 294 lines, 102,315 bytes.
With each run of spaces between columns reduced to two it is 52,648 bytes. `print_rows` in
`path@query@src/rows.rs` makes each column as wide as its widest cell, so one long title pads
every row. Claude Code 2.1.347 saved the output to a file and showed the first 2 kB.

The issue listing gives no total against which to check a partial result. A
closing count alone can survive the loss of the middle of a response, as
Codex cuts it. In five days of December 2026 the complete listing exceeded
30,000 bytes in 32 of 66 recorded uses.

## Why it matters

A session that takes the preview for the whole can miss a recorded issue and
investigate again. `grounding@methodology@unread-work-lists` records this for searchers.

## Possible resolution

A listing whose size grows with its rows and not with its longest title, and a way for the reader to
know it holds every row, such as a closing count or the page markers. A narrower query can help with diagnosis but cannot establish full coverage.
