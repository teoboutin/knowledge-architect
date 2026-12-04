---
kind: todo
---
# The transcript line type `api-request-route` is not classed

## Summary

The reader does not know the line type `api-request-route`, so every run whose transcripts hold
one names it in its header as unrecognised, with the line asking for a finding on the checker. It
is to be measured and classed, as the types of the inventory of `path@transcript@src/inventory.rs`
were.

## Details

### What

On the owner's machine on 2026-12-04, `cargo klarch transcript show d4ba9991 --full` prints
`# unrecognised type "api-request-route": 75, first at -home-teo-dev-knowledge-architect/d4ba9991-274e-4cb0-b2c1-123d775cbe20.jsonl:14`;
the session's file was still growing, and an earlier run of the same command printed 74.
`grep -rc '"type":"api-request-route"'` over `~/.claude/projects/` finds the type in two files of
two projects, 75 and 106 lines, and every one of the 181 lines reads, but for the `sessionId`,
`{"type":"api-request-route","provider":"anthropic","credential":"login","sessionId":"..."}`:
no message text. What occasion writes one, and which other values `provider` and `credential`
take, are not established.

### Why it matters

An unrecognised type in every header asks a reviewer to judge whether a message was lost, and asks
a retrospective to carry a finding, per `design@transcript@transcript-format-tolerated-and-reported`,
for a line that holds no message on the evidence above; a header that always names one hides the
next type that does matter. The review of the branch that opened this entry met it in that way.

### What would close it

Measure the type with `cargo x transcript-kinds` over every project's files of a machine, then
class it in the inventory with a comment of what it holds, as `data-flow-records` is, or handle it
if a line of it carries text a session wrote; with a test that the header no longer names it.
