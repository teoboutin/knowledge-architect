# How both harnesses use an MCP server

In December 2026 we offered the journal and the worker operations through an
MCP server of our own, since removed. Trials used Claude Code 2.1.347, Codex
0.177.4 and Pi 1.10.0 with a scripted server in place of a model. What is
marked documented comes from the vendors' pages, read on 23 December 2026.
Nobody has tried a tool of ours with later versions.

## A result too large for the client `subject:oversized-mcp-results`

### 3,000 numbered lines, 120 KB `tag:applicability`

| Route | What the model received |
| --- | --- |
| Claude Code, Bash | The first 2 KB, the size and the path of a saved file |
| Claude Code, MCP | An error naming a saved file, and **none of the lines** |
| Codex, shell | Both ends, 996 lines, with a warning |
| Codex, MCP | Both ends, 974 lines, with a warning |

Results of 8 and 30 KB arrived whole everywhere. An instruction at the top of
a large answer would be lost on the second route, and a closing marker proves
nothing on the last two.

### Documented limits

- **Claude Code** saves a text result above 25,000 tokens or 50,000
  characters to a file. English prose meets the second first. A tool can
  declare a higher limit in its listing, with `anthropic/maxResultSizeChars`. A result
  marked as an error loses its middle above about 11,000 characters.
- **Codex** accepts a token budget per tool.

A successful send leaves receipt unknown. Selecting, assembling, delivering
and applying an instruction are four different claims.

## Approval and start `subject:mcp-approval`

### Codex without a person to ask

`codex exec` 0.177.4 refused every call that needed approval, with its
general policy set to `never`. Setting `default_tools_approval_mode = "approve"`
for that server solved it. Its `writes` mode asks only for tools not marked
read-only, so mark the others with `readOnlyHint`. Documented.

A refused call can appear in the transcript although the server never ran it.

### Starting through Cargo

A Cargo alias can start a server from a nested directory. Codex allows ten
seconds by default and Claude Code thirty, by their documentation. A first
build takes longer. Build before registering the server, and keep Cargo
quiet, since standard output belongs to the protocol.

## What a server knows of its caller `subject:mcp-caller-identity`

### Which checkout does it read?

A server keeps the directory where it was started. An agent that moves to a
feature worktree would still get answers from the old checkout, and nothing
in them would look wrong. No client told us its working directory. We infer
the consequence and have not tried a session that moves. Name the checkout in
every answer, or take it as an argument.

### Which conversation is asking?

A server learns the name and version of the client. It learns neither the
model nor the task. Claude Code sent the id of the tool call and Codex those
of the thread and the call, and both matched the transcripts. A server reads
its environment once, at the start, so a call id found there is out of date.

## The protocol moves `subject:mcp-protocol-revisions`

### What clients asked for

Codex 0.177.4 settled on revision 2025-06-18 and Pi 1.10.0 on 2025-11-25, the
only one our server spoke. Since 2.1.323 Claude Code first asks for
2026-07-28 and falls back. Documented. Our server wrote the framing by hand.
A maintained library would follow the revisions.

### Which tools they accept and announce

Claude Code drops a tool whose property names or schema it finds invalid, and
loads definitions on demand from a list of names. So the instructions have
to say when a tool helps. Documented. Codex passed on an argument the schema
had not declared, because the schema allowed it.
