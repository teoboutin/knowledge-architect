---
kind: todo
---
# The transcript line type `data-flow-incomplete` is not classed

## Summary

The reader does not know the line type `data-flow-incomplete`, so every run whose transcripts hold
one names it in its header as unrecognised, with the line asking for a finding on the checker. It
is to be measured and classed, as the types of the inventory of `path@transcript@src/inventory.rs`
were.

## Details

### What

Every `cargo klarch transcript` run on the owner's machine on 2026-12-02 prints
`# unrecognised type "data-flow-incomplete": 2, first at -home-teo-dev-knowledge-architect/16ef76ea-d827-5456-9096-5f4ea521f9e7.jsonl:3638`.
The two lines are in that one file, the file of a forked conversation, and are the only ones under
`~/.claude/projects/` on that machine (`grep -l '"type":"data-flow-incomplete"' -r` over it finds one
file). Both read, but for the `sessionId`,
`{"type":"data-flow-incomplete","v":1,"sessionId":"16ef76ea-...","codes":[9]}`: no message text,
on these two lines alone. The first stands where the file's `sessionId` changes, before the
continuation's `session-owner` and `derived-from` lines. What the `codes` mean is not established.

### Why it matters

An unrecognised type in every header asks a reviewer to judge whether a message was lost, and asks
a retrospective to carry a finding, per `design@transcript@transcript-format-tolerated-and-reported`,
for a line that holds no message on the evidence above; a header that always names one hides the
next type that does matter.

### What would close it

Measure the type with `cargo x transcript-kinds` over every project's files of a machine, then
class it in the inventory with a comment of what it holds, as `data-flow-records` is, or handle it
if a line of it carries text a session wrote; with a test that the header no longer names it.
