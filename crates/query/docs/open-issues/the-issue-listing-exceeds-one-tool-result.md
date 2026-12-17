---
kind: todo
---
# The whole issue listing is too large for one tool result, and half of it is column padding

## Summary

Issues guidance has a session run `issues` across every anchor before a diagnosis. In this repository
the table is about 100 kB, so an agent harness can hand the session a preview of it.

## Details

### What

Measured once on 2026-12-17 over this repository, at the commit "[plans] Retire the executable methodology
milestone after integration review": `cargo klarch issues` prints 294 lines, 102,315 bytes.
With each run of spaces between columns reduced to two it is 52,648 bytes. `print_rows` in
`path@query@src/rows.rs` makes each column as wide as its widest cell, so one long title pads
every row. Claude Code 2.1.347 saved the output to a file and showed the first 2 kB.

The delivered guidance and Work views are paged with markers, per `design@methodology@bounded-answer`. The
listings are not, and nothing in them says how many rows there should be.

### Why it matters

The session is told to read complete results without filtering, and cannot for the one listing it is
told to run first. A session that takes the preview for the whole misses a recorded issue and
investigates again, as `issue@orchestration@a-searcher-takes-a-truncated-shell-read-for-its-whole-work-list`
records for a searcher.

### What would close it

A listing whose size grows with its rows and not with its longest title, and a way for the reader to
know it holds every row, such as a closing count or the page markers. Or guidance that asks for a
narrower first query, with the argument that it misses nothing.
