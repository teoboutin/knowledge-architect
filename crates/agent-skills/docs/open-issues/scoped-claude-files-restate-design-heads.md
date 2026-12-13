---
kind: todo
---
# This repository's scoped `CLAUDE.md` files restate design heads that the same work loads

## Summary

The owner reported that agents often restate heads in scoped `CLAUDE.md` files. The restatement rule
of `primer@where-knowledge-goes`, per `design@agent-skills@restatement-size-test`, admits no
restatement in a text that reaches a session in the same work as its home. The scoped files of this
repository have not been read against it.

## Details

### What

Each scoped `CLAUDE.md` under crates/ and tools/, `ls crates/*/CLAUDE.md tools/*/CLAUDE.md`, read for
each statement that restates a head, a principle or another text the same work loads or must read,
such as a head the development skill's grounding reads before a change to that Component. Whether a
scoped `CLAUDE.md` should exist at all is a separate question, which the owner set aside for later.

### Why it matters

A restatement read twice in one work costs its reading twice and drifts from its home, against
`goal@each-statement-once-for-each-reader`.

### What would close it

Each such restatement is reduced to a pointer or deleted, after the record gate of `primer@record-gate`
is applied to it, and each statement left in a scoped `CLAUDE.md` passes the gate.
