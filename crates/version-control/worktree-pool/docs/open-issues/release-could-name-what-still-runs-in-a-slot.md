---
kind: opportunity
---
# `worktree release` could name what still runs in the slot

A session has to look for leftover commands before it releases a slot, as the
review method explains. Forgetting costs the next holder. A build left
running writes into a checkout that someone else now uses. The worker manager
we removed was the only program that tied a release to such evidence.

Could `release` list the processes that work in the slot, and refuse or warn?

## What to consider

- An agent of the harness is no process there. A quiet answer must not read as
  permission. See `grounding@knowledge-architect@termination-evidence`.
- Inside the sandbox of Codex the search finds nothing. Can the tool tell that
  it cannot see?
- The search reads /proc, so it works on Linux alone.
- `release --force` exists for slots whose holder is gone.
