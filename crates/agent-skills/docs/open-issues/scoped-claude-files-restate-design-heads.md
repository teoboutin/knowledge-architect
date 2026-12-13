---
kind: todo
---
# This repository's scoped `CLAUDE.md` files restate design heads and installed instructions

## Summary

The owner reported that agents often restate heads in scoped `CLAUDE.md` files. A scoped
`CLAUDE.md` restates no information and no installed instruction, not even in one sentence, per
`design@agent-skills@project-text-restates-no-installed-instruction`. The scoped files of this
repository have not been read against it.

## Details

### What

Each scoped `CLAUDE.md` under crates/ and tools/, `ls crates/*/CLAUDE.md tools/*/CLAUDE.md`, read for
each statement that restates a head, a principle, another piece of information, or an instruction
of the installed text. Whether a scoped `CLAUDE.md` should exist at all is a separate question,
which the owner set aside for later, and which
`issue@check@a-home-for-developer-contracts-outside-agent-configuration` holds.

### Why it matters

A restatement read twice in one work costs its reading twice and drifts from its home, against
`goal@each-statement-once-for-each-reader`; a copy of an installed instruction drifts at the next
install, against `goal@agents-work-without-drift`.

### What would close it

Each such restatement is reduced to a pointer or deleted, after the record gate of `primer@record-gate`
is applied to it, and each statement left in a scoped `CLAUDE.md` passes the gate.
