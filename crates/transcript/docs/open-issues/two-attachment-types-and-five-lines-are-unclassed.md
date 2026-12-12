---
kind: todo
---
# Two attachment types, `agent_ask_notice` and `critical_system_reminder`, and five lines are unclassed

## Summary

`cargo klarch transcript list` over every session of this machine names two values of
`attachment.type` it does not recognise and five unlabelled lines, each a gap of the reader that its
own header asks to be reported. No issue entry records them.

## Details

### What

Run on 2026-12-12, `cargo klarch transcript list` read 3779 files, harness versions 2.1.321 to
2.1.346, and printed in its header:

- `unrecognised attachment.type "agent_ask_notice": 2`, the first at line 1337 of the session file
  `e444a2d5-3a78-5c93-b738-18d152042f5d.jsonl` of this project;
- `unrecognised attachment.type "critical_system_reminder": 1`, at line 118 of the subagent file
  `agent-a89d7ca2de47a71ea.jsonl` of the same session;
- `unlabelled lines: 5`, which the header does not locate.

The keys of the two lines named above, each read with a `python3 -I` script, harness version
2.1.337 on both:

- `agent_ask_notice`: `lines`, a list of text, there a notice that a subagent waits for a
  permission, and `open`, a list of tool-use ids;
- `critical_system_reminder`: `content`, a text, there a notice of the time that passed between a
  tool call and its result, and `onlyAsSystemMessage`, `true`.

`KNOWN_ATTACHMENT_TYPES` in `path@transcript@src/inventory.rs` holds the classed values. Not
established: what each new value carries, whether a session reading the transcript needs it, and
where the five unlabelled lines are; `cargo x transcript-kinds` counts the line kinds of every
project's files and is the instrument.

### Why it matters

A value the reader does not class is shown to no session as what it is, and
`design@transcript@transcript-format-tolerated-and-reported` has the reader report each such value
until it is classed. An `agent_ask_notice` may carry a message one agent sent another, which a
transcript review reads as an item to find an outcome for.

### What would close it

Each value measured with `cargo x transcript-kinds` and classed in the inventory, shown or ignored
on purpose with the measurement in its comment, and the five unlabelled lines located and classed,
so that the header names none of them.
