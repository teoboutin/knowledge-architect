---
kind: todo
---
# A failed worker leaves the caller to reconstruct the recovery commands

## Summary

Check whether callers can recover from a failed operation without guessing
when to release a retained slot.

## Details

### What

The previous implementation is gone. The current `operation show` and
`operation wait` output includes a diagnostic path, receipt, gaps and
lease events. A remaining question is whether a caller faced with an
uncertain launch can tell what to inspect next.

Observed on 2026-12-17 with a worker whose stream the Claude adapter refused. The process had exited 0
and the failure was recorded. The steps it took to go on:

1. `inspect ID` printed the failure as a digest, with no reason.
2. `inspect ID --source DIGEST` gave the reason, inside the JSON of the delivery.
3. `worktree list` showed the slot still leased by the take, and `worktree release TAKE` freed it.
4. A new `ground` with the same arguments started another Work.

`path@cli@README.md` documents the release of a take, and when a slot may be released and a new search
started. The error gives no direct route to those instructions. A successful process exit alone
does not establish that the slot can be released.

### Why it matters

The session that meets the failure has to reconstruct the next commands, against
`goal@usable-development-methods`. A slot nobody releases stays out of the pool.

### What would close it

Exercise a failed delivery with a known exit and a lost runner whose
worker may still be alive. Check that the caller can distinguish them,
find retained evidence and determine whether recovery is safe. Improve
the route to those instructions if either case still leaves a gap.
