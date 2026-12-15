---
kind: design
---
# A feature worktree under the main checkout's protected Git directory needs approval for ordinary edits

## Summary

A Codex session started in the main checkout with workspace writes allowed had read-only
access to its Git directory. The feature worktree lay inside that directory. Editing the
project's Markdown there needed permission outside the sandbox.

## Details

### What

`design@worktree-pool@pool-location` places the slots and scratch directories under the
same parent as the feature worktrees of
`design@worktree-pool@feature-worktrees-under-the-common-directory`. A restriction on
that whole parent reaches the files agents work on as well as Git's own records.
This costs the owner repeated interventions under manual approval, against the assumption
of `design@agent-skills@routine-tool-permissions`.

### Why it matters

A location inside the main checkout can still lie outside the session's writable paths.
An ignored directory at the main worktree's root could serve the whole clone if every
caller resolves that root, including a caller already in a linked worktree. This costs
an ignore rule. Git still writes its own records when creating worktrees and committing.
Moving working files alone would leave those writes subject to approval.

### What would close it

Revisit the location when designing worktree access for Codex under
`issue@check@configuration-for-several-agent-providers`. Compare ordinary edits, builds,
scratch writes and Git operations separately. Check that a take from either worktree
uses the same pool, that the main checkout stays clean, that Cargo cleaning leaves
the pool intact and that transcript discovery still finds work on the branch.
Decide where working files and pool state belong and how to handle existing worktrees.
