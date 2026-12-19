---
kind: question
---
# The rule that a command exits 2 only while it has written nothing has its home in `check`, while other Components follow it or depart from it

## Summary

This observation concerns the former installed suite. Recheck it against current guidance
and its implementation. Historical identifiers below, including in quotations,
use slashes between their parts.

`design@check@fix-exit-code-after-a-write` states, for the commands of `check`, that a failed write
exits 2 only while nothing is written, and 1 after a write, since code 2 promises an untouched tree.
The design of `history` cites that head as the ground of its own exit codes, `create` states the same
rule in its own words, and `worklist --out` and `worktree release` exit 2 after writes. Whether the
rule binds every command, and so belongs in the root's design home or in
`design@cli@exit-code-ladder`, is not decided.

## Details

### What

- `register@history@design` cites `design@check@fix-exit-code-after-a-write` three times as
  the ground of the exit codes of its rewriting commands.
- `path@create@src/lib.rs` promises refusal before writes and exit 1 after
  a failed write for both creation commands, with a closed stdout exception.
  `design@create@init-asks-no-confirmation` decides the rule for init alone.
- Row 2 of the exit-code table of `path@cli@README.md` lists `worklist --out` exiting 2 on "a write
  that failed, naming the path, the files written before it left in place", and `worktree release`
  exiting 2 "after the leases it ended before, which stay ended". Both write outside the project's
  working tree, so the argument, an untouched tree, may not reach them.

The question: does the argument of the head bind every command that writes into the project's tree,
or every command that writes, or the commands of `check` alone?

### Why it matters

A rule that several Components follow, filed in the design home of one, is not read by a session
that changes a command of another Component, per
skill / knowledge-architect-decision-recording / owning-component, point 3; a command added to
`query` or `worktree-pool` can then exit 2 after a write with no argument against it. It strains
`design@check@fix-exit-code-after-a-write` and `design@cli@exit-code-ladder`.

### What would close it

A design discussion that decides the rule's scope: its home moved to the root's design home or into
`design@cli@exit-code-ladder`, with `history` and `create` citing it there, and each command outside
the scope named; or the rule kept to `check`, with `history` and `create` arguing their own.
