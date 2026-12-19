---
kind: todo
---
# A failed worker leaves the caller to reconstruct the recovery commands

## Summary

The error can include the failure, exit status and retained take. The caller still has to
work out which evidence to inspect and when to release the take and start a fresh operation.

## Details

### What

For an unresolved launch, `path@orchestration@src/ground/drive.rs` and
`path@orchestration@src/review/drive.rs` append the worker warnings as a debug list.
For a refused stream, `diagnose` in `path@orchestration@src/worker.rs` can include the failure
and process exit in the warning about a retained lease. The warning tells the reader to
establish that nothing still runs before release.

The original trial predates these warnings in the error. It illustrates the recovery steps,
not the current absence of a reason.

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
`goal@agents-get-a-complete-workflow`. A slot nobody releases stays out of the pool.

### What would close it

The errors of `ground`, `review` and `audit` carry the recorded failure reason where there is one and the
retained take, and point to the steps that follow, under the conditions the README states, with no
second copy of them.
A test over a scripted worker whose delivery holds a failure and a clean exit reads the reason in the
error. A failure with a known exit is told from an uncertain one.
