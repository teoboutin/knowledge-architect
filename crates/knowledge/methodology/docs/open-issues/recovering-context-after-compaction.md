---
kind: opportunity
---
# After compaction a session has the owner's answers and may lack what they answered

An agreement can survive a compaction without the proposal it answers. The session may then
infer the proposal from its later work, and act on a ruling wider than the owner gave. A
transcript reviewer can catch that only after the session has acted on it.

## What survives in Claude Code

The owner had inferred that compacted sessions keep most of the owner's messages and may lose
the agent's replies. The stored sessions of this project agree. On 25 December 2026 they held
108 summaries, written by versions 2.1.337 to 2.1.354.

- Every summary has a section for the messages of the user. None of its standard sections is for
  the replies of the agent.
- Every summary names the file of the transcript, where the whole exchange can still be read.
- Many messages of the owner stand in the next summary word for word, long ones less often. The
  table counts those longer than 40 characters.

| Version | Under 300 characters | Longer |
| --- | --- | --- |
| 2.1.337 | 62 of 73 | 14 of 38 |
| 2.1.346 | 31 of 38 | 20 of 25 |
| 2.1.354 | 29 of 43 | 3 of 38 |

One long session wrote nearly all the messages counted for 2.1.354, so the version may not be the
cause of its low numbers.

We did not check how much of the agent's proposals the other sections repeat.

## What is still open

AGENTS.md tells a session to find the exchange before it relies on such an answer. One session
looked up earlier exchanges with the owner several times after a compaction, with `cargo klarch
transcript`. We do not know whether a session notices when it should. For an open design
discussion Discuss therefore asks for a working document and a comparison after each compaction, per `design@methodology@nothing-is-built-while-a-discussion-is-open`.

- Does Codex let a running session read its own earlier turns? Nobody has tried.
- What should a session recover first? Candidates are the request and its amendments, open
  questions with the proposals and exact answers they refer to, decisions, findings still
  without an outcome and the latest instructions for the current activity.
- A summary or a quoted turn can look like a new instruction.
- When the exchange cannot be recovered, the session should say so before it relies on what it
  inferred.

Try the transcript reader before inventing a second format for summaries. A session that loses
the context of a ruling is the occasion to take this up. Compare what it kept with the exchange.
