---
kind: todo
---
# The transcript attachment type `dynamic_skill` is not classed

## Summary

The reader does not know the `attachment.type` value `dynamic_skill`, so every run whose
transcripts hold one names it in its header as unrecognised, with the line asking for a finding on
the checker. It is to be measured and classed, as the attachment types of the inventory of
`path@transcript@src/inventory.rs` were.

## Details

### What

`cargo klarch transcript list --all-projects` on the owner's machine on 2026-12-05, 4976 files
read, harness versions 2.1.316 to 2.1.337, prints
`# unrecognised attachment.type "dynamic_skill": 3, first at -home-teo-dev-code-knowledge-architect/04ad352c-8507-4ed6-b24b-82678ea28b26/subagents/agent-a963ebf8dd7e2448a.jsonl:33`.

`cargo x transcript-kinds` over the same files, the same day, gives its one row:
`subagent attachment dynamic_skill: 3 lines; versions 2.1.337; keys agentId 3, attachment 3, cwd 3, dataFlowOn 3, entrypoint 3, gitBranch 3, isSidechain 3, parentUuid 3, rendered 3, renderedRole 3, sessionId 3, slug 1, timestamp 3, toolLimits 3, type 3, userType 3, uuid 3, version 3`.
No top-level row: every line is in a subagent's file.

In each of the three lines, the `attachment` holds exactly the keys `type`, `skillDir`,
`skillNames` and `displayPath`, read by their names. One line, line 33 of
`-home-teo-dev-knowledge-architect/5cd482cf-d9c9-479e-9cec-ece0c5ae9f3c/subagents/agent-a649a49f1bc1ad64b.jsonl`,
was read whole: `skillDir` is the absolute path of the skills directory the `claude` harness reads,
inside a worktree under `.git/klarch/worktrees/`; `displayPath` the same path relative to the
project; `skillNames` the 16 skills of that directory, each prefixed by it; and the line's
`rendered` field is a harness notice, a `<system-reminder>` naming the skills "discovered" there as
available, with `renderedRole` `system`. That line holds no text a session wrote. Not established:
the values of the other two lines, and what occasion writes one, beyond an agent of a session
whose project holds such a skills directory below its root.

### Why it matters

An unrecognised value in every header asks a reviewer to judge whether a message was lost, and asks
a retrospective to carry a finding, per `design@transcript@transcript-format-tolerated-and-reported`,
for a line that holds no message on the evidence above; a header that always names one hides the
next value that does matter.

### What would close it

Measure the value with `cargo x transcript-kinds` over every project's files of a machine, then
class it in the inventory with a comment of what it holds, as the attachment types there are, or
handle it if a line of it carries text a session wrote; with a test that the header no longer names
it.
