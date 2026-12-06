---
kind: todo
---
# The transcript attachment type `workflow_size_guideline_change` is not classed

## Summary

The reader does not know the `attachment.type` value `workflow_size_guideline_change`, so every run
whose transcripts hold one names it in its header as unrecognised, with the line asking for a
finding on the checker. It is to be measured and classed, as the attachment types of the inventory
of `path@transcript@src/inventory.rs` were.

## Details

### What

`cargo klarch transcript list --all-projects` on the owner's machine on 2026-12-06, 5275 files
read, harness versions 2.1.316 to 2.1.337, prints
`# unrecognised attachment.type "workflow_size_guideline_change": 7, first at -home-teo-dev-code-knowledge-architect/04ad352c-8507-4ed6-b24b-82678ea28b26.jsonl:5495`.

`cargo x transcript-kinds` over the same files, the same day, gives its one row:
`top attachment workflow_size_guideline_change: 7 lines; versions 2.1.337; keys attachment 7, cwd 7, dataFlowOn 7, entrypoint 7, gitBranch 7, isSidechain 7, parentUuid 7, rendered 7, renderedRole 7, sessionId 7, slug 6, timestamp 7, type 7, userType 7, uuid 7, version 7`.
No subagent row: every line is in a top-level session's file.

The line named above was read whole: its `attachment` holds exactly the keys `type` and `size`,
`size` being `large`; its `rendered` field is a harness notice, a `<system-reminder>` stating that
the workflow size guideline of the session changed to "large — keep workflows under 50 agents",
with `renderedRole` `system`. That line holds no text a session wrote. Not established: the values
of the other six lines.

### Why it matters

An unrecognised value in every header asks a reviewer to judge whether a message was lost, and asks
a retrospective to carry a finding, per `design@transcript@transcript-format-tolerated-and-reported`,
for a line that holds no message on the evidence above; a header that always names one hides the
next value that does matter. The same holds for
`issue@transcript@the-attachment-type-dynamic-skill-is-unclassified`, which the same change can
close.

### What would close it

Measure the value with `cargo x transcript-kinds` over every project's files of a machine, then
class it in the inventory with a comment of what it holds, as the attachment types there are; with a
test that the header no longer names it.
