---
kind: defect
---
# A take that fails says that its leases were removed, even if one was not

When `worktree take` fails after it has leased its slots, `abandon` in `path@worktree-pool@src/take.rs` ends the leases and ignores
a failure to do so. The error still ends with "the take's leases were removed". If a lease stayed, the caller has no reason to look for it.
If the take fails earlier, while it leases slots, the error says nothing about the leases at all.

A reviewer found this in the code on 26 December 2026. Nobody has met it. `worktree list` shows such a lease, and `take` warns about it after 24 hours.

## Lead

Let `abandon` return what it could not end, and name it with the command that ends it, as `release` names its own failures
per `design@worktree-pool@slot-pruning`.
