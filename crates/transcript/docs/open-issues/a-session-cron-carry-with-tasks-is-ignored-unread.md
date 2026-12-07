---
kind: todo
---
# A `session_cron_carry` line whose `tasks` is not empty is ignored, its content never measured

## Summary

The reader ignores every line of the attachment type `session_cron_carry` on purpose. The one line
measured holds an empty `tasks`. A line whose `tasks` holds entries would be ignored the same way,
and no header would name it, though its content has never been read. A check that names such a
line as a value not recognised would put it in front of a session.

## Details

### What

- `KNOWN_ATTACHMENT_TYPES` in `path@transcript@src/inventory.rs` holds `session_cron_carry`. The
  comment at the value gives the measurement: `cargo x transcript-kinds` over every project's files
  of one machine, 2026-12-07, 5546 files read, found 1 line, harness 2.1.337, holding `tasks`, an
  empty list, and `wakeup`, with no `rendered`. The comment says that what a non-empty `tasks`
  holds is not measured.
- The reader classes values, never their keys, per
  `design@transcript@format-classed-on-the-inventory`. So a `session_cron_carry` line with entries
  in `tasks` is ignored like the measured one. A reviewer ran `list`, `show`, `show --full --tools`
  and `search` over a fixture holding such a line, and none printed a gap line.
- The branch that classed the value named this as a premortem cause, and kept no tripwire, since
  its evidence lands only in transcripts, outside where tripwires are read. A check is possible
  instead, since a script can tell an empty `tasks` from a non-empty one.

### Why it matters

What `tasks` carries is not known. The session assumed, from its name and from `wakeup` beside
it, which carries a wakeup's prompt, that it carries the prompts of scheduled tasks: text an
earlier session wrote, which a session reading the transcript may need. Ignored unseen, such a
line never reaches the retrospective, which `design@agent-skills@unrecognised-entries-reach-upstream`
relies on for every value the reader does not know, and
`design@transcript@transcript-format-tolerated-and-reported` says the reader marks values ignored
on purpose "as measured".

### What would close it

One of these:
- the reader names a `session_cron_carry` line whose `tasks` is not an empty list among the values
  not recognised, with a test over a fixture holding one;
- a measurement of such a line, with `cargo x transcript-kinds`, that classes what `tasks` holds.
