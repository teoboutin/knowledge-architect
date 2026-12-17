---
kind: design
---
# A session may need the transcript to recover what it told the owner before compaction

## Summary

Keep owner inference separate from observations. Transcript access alone does not trigger a recovery redesign.

The owner inferred from the behaviour of compacted Claude Code sessions that they usually
retain most of the owner's messages verbatim and may lose the agent's replies. The owner
has not seen the exact output of compaction. What survives remains unverified.

## Details

### What

An answer such as an agreement can survive without the proposal it answers. The session
may then infer the proposal from its later work and mistake that work for what the owner
agreed to.

Investigate whether each supported harness lets a running session read its own earlier
turns after compaction. Try the common transcript reader before introducing a second
summary format. Recover the original request and amendments, open questions with the
proposals and exact answers they refer to, decisions, findings still awaiting outcomes
and the latest instructions governing the current activity. Distinguish an injected
summary or a quoted earlier turn from a new instruction. Where the exchange cannot be
recovered, make the gap explicit before relying on the inferred ruling.

### Why it matters

A session that cannot recover the exchange may act on a ruling wider than the owner gave.
The review under decision “transcript-reviewer-agent” can catch a misstatement
later, after the session has acted on it.

### What would close it

Reopen when designing how a session resumes work after compaction, or when a real session
loses the context of a ruling across compaction. Compare what the session retained with
the original exchange. Decide whether and when to retrieve the missing turns from the
ongoing session's transcript and what to do where they are unavailable. Record the decision
and carry out any change it calls for. Porting the transcript reader alone does not reopen it.
