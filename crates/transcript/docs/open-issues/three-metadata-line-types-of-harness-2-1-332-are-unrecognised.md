---
kind: todo
---
# Three metadata line types the harness writes at 2.1.332 are unrecognised: `agent-name`, `custom-title` and `data-flow-records`

## Summary

`klarch transcript show` and `klarch transcript list`, run over sessions of Claude Code 2.1.332,
name three top-level line types they do not recognise, `agent-name`, `custom-title` and
`data-flow-records`, and end their header with the line asking for each to be reported as a finding on the checker. They are
counted, not classed: the reader's sets of known types do not hold them.

## Details

### What

Seen on 2026-11-30, running `cargo klarch transcript show` over a session of this repository whose
file names harness version 2.1.332; the header of that run read:

- `unrecognised type "agent-name": 60`;
- `unrecognised type "custom-title": 60`;
- `unrecognised type "data-flow-records": 956`.

The first line of each type in that session's file holds these keys, read with a one-line script
over the file:

- `agent-name`: `type`, `agentName`, `sessionId`;
- `custom-title`: `type`, `customTitle`, `sessionId`;
- `data-flow-records`: `type`, `v`, `sessionId`, `records`, `snapshot`, where `records` is a list
  of tool events, the first naming a tool `RemoteControlLinked`.

`cargo klarch transcript list` over every session of this repository, on the same date, named the
same three, 407, 407 and 6658 lines, and a fourth, `derived-from`, 2 lines, whose version and keys
were not read.

None of the three is in `KNOWN_METADATA_TYPES` of `path@transcript@src/reader.rs`, nor in any other
known set of that file. Seven of the 63 transcript files of this repository's project directory on
the owner's machine held a `data-flow-records` line on that date. Whether any of the three carries a
message of the owner or of the session is not established: the keys above suggest metadata, which
is an assumption until the inventory classes them.

### Why it matters

`design@transcript@transcript-format-tolerated-and-reported` counts a value outside the known sets
and asks for it to be reported, so that the reader is extended. While the three stay unclassed,
every header over a recent session carries the request, each transcript reviewer lists them, and a
value that is new after them shows in the same header beside them, where a reader who has seen
these three before may skip it. And if `data-flow-records` carries a message, the reader drops it
from every extraction, against `goal@the-workflow-improves-through-real-use`, which the committed
transcripts and the transcript reviewer serve.

### What would close it

The three types, and `derived-from` with them, measured with `cargo x transcript-kinds`, per
`design@transcript@format-classed-on-the-inventory`, and each classed as used or ignored on purpose
in `path@transcript@src/reader.rs`, with the measurement in the comment beside it, as the other
classed types carry theirs, and a test over a fixture of each; a run over a session of 2.1.332 then
names none of them.
