---
kind: question
---
# Would record queries reach an agent better through MCP?

The owner would welcome commands such as `show` as MCP tools. A shell cuts long
answers, and an MCP reply may be cut less. That has yet to be measured with a
query of ours. We removed our first server, which offered the journal and
worker operations, together with them.

## What our answers need

Single entries fit any client we know. The recorded queries of five days in
December 2026 show where answers get long.

| Query | Uses | Median bytes | Largest | Over 30,000 bytes |
| --- | ---: | ---: | ---: | ---: |
| `show design@…` | 1,021 | 3,135 | 13,264 | 0 |
| `show register@…` | 202 | 2,236 | 63,269 | 13 |
| `show path@…` | 162 | 21,369 | 124,642 | 59 |
| `show issue@…` | 143 | 2,995 | 33,492 | 1 |
| `show principles` | 31 | 19,553 | 24,439 | 0 |
| `issues`, now `list issue` | 66 | 8,673 | 84,773 | 32 |
| `partition` | 55 | 34,658 | 1,497,379 | 28 |

Selection would help the long ones more than another route. The counts come
from a few long sessions in this repository.

## What to settle first

- **Is it better?** In our trials Claude Code gave none of a 120 KB MCP result
  and the first 2 KB of the same text from the shell. See
  `grounding@harnesses@oversized-mcp-results`.
- **Who would use it?** In five days every recorded call of our first server's
  commands went through the shell. No configuration registered the server and
  no instruction mentioned when to use it.
- **Which checkout?** An agent that moves to a feature worktree could get
  answers from the old one. See `grounding@harnesses@mcp-caller-identity`.
- **How does it relate to goal context and to listing before showing?**
  `work@engineering-knowledge` holds both open.

## What the first server learnt

- Put status and continuation in the text too. A client that reads only text
  missed warnings given as fields. Sending both doubles the size, and nobody
  checked which one a model sees.
- Bind a continuation to a digest of the content, and never let the next page
  repeat the call.
- Check on each call that the checkout, its branch, the pinned version and the
  executable are those the server started with. A rebuild or a replaced clone
  keeps the same path.
- Reject an oversized request whole. Its end can be a valid request.
- Loading the record takes about 0.4 seconds here. A server that keeps it has to
  notice edits.
- Label each page with its span, the total and what comes next at both ends.
  Either end can arrive without the other. The owner and the session had
  agreed that an answer should end with a plain indication that it is complete
  or how to continue, without offsets or digests. That was never built.
- A page breaks better where the meaning divides than where the budget ends.
  Only the caller knows those places.
- A limit in bytes and one in tokens catch different texts. Japanese reaches a
  token limit at about a third of the bytes of English.
- A page stopped at 14,800 bytes or 5,000 estimated tokens, counting one for
  three ASCII bytes and one for every other byte. These were cautious choices
  and no limit of a client.

The server is in `git show 3073f9161:crates/cli/src/cli/workflow/server.rs`, its
paging in crates/knowledge/methodology/src/delivery.rs and its tests in
crates/testing/tests/mcp.rs of that revision. A maintained library would spare
the hand-written protocol.
