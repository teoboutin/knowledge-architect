---
kind: todo
---
# The transcript types `relocated` and `worktree-state` are not classed

## Summary

The reader does not know the top-level `type` values `relocated` and `worktree-state`, which the
harness writes in a session that enters a worktree with `EnterWorktree`, so every run whose
transcripts hold one names both in its header as unrecognised, with the line asking for a finding
on the checker. `primer@feature-worktrees` has every session that changes a project enter its
feature worktree so, so the header of nearly every later transcript will name them. They are to be
measured and classed, as the types of the inventory of `path@transcript@src/inventory.rs` were.

## Details

### What

`cargo x transcript-kinds` over this project's transcripts on the owner's machine on 2026-12-07,
harness version 2.1.337, gives:

- `top relocated: 31 lines; versions none; keys relocatedCwd 31, sessionId 31, type 31`;
- `top worktree-state: 32 lines; versions none; keys sessionId 32, type 32, worktreeSession 32`;

and its header names the first of each in the transcript of the scratch repository where the
session measured `EnterWorktree`, lines 54 and 55. In the transcript of the session that landed
feature worktrees, `cargo klarch transcript show` from line 6520 names the first of each at lines
6535 and 6536, right after that session's `EnterWorktree`. Not established: what `relocatedCwd` and
`worktreeSession` hold in each line, and whether a line of either carries text a session wrote.

### Why it matters

An unrecognised value in every header asks a reviewer to judge whether a message was lost, and asks
a retrospective to carry a finding, per `design@transcript@transcript-format-tolerated-and-reported`;
a header that always names one hides the next value that does matter.

### What would close it

Read the lines of both values, then class each in the inventory with a comment of what it holds, or
handle it where a line carries text a session wrote, with a test that the header no longer names
either.
