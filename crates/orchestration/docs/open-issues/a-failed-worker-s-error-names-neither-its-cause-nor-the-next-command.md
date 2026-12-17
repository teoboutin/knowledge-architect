---
kind: todo
---
# The error of a failed worker names neither the cause nor the command to run next

## Summary

When a worker ends with a recorded failure, the error asks for an inspection. The reason sits in a
source named only by digest, and nothing at the error says how to go on.

## Details

### What

In `path@orchestration@src/ground/drive.rs` one arm handles `Status::Failed`, `Status::Uncertain` and
`Status::Running` alike: "has an unresolved launch. Inspect the worker identity, evidence and pool
before any replacement search. Resume cannot repeat this launch." `path@orchestration@src/review/drive.rs`
answers for `review` and `audit` with "did not deliver a report. Inspect worker receipts, launch status and
leases before retrying", with no reason either.

Observed on 2026-12-17 with a worker whose stream the Claude adapter refused. The process had exited 0
and the failure was recorded. The steps it took to go on:

1. `inspect ID` printed the failure as a digest, with no reason.
2. `inspect ID --source DIGEST` gave the reason, inside the JSON of the delivery.
3. `worktree list` showed the slot still leased by the take, and `worktree release TAKE` freed it.
4. A new `ground` with the same arguments started another Work.

`path@cli@README.md` documents the release of a take, and when a slot may be released and a new search
started. Neither the error nor the delivered guidance joins these into the steps after a failure.

The worker runner already builds the warning that names the retained take and slot. `collect` of the
ground driver puts it in `progress.warnings` and then returns an error, which carries no warning, so
the caller never sees it.

Whether the slot should have been kept is open. `design@orchestration@worker-invocation` keeps one after
an uncertain termination and releases it after a complete protocol exchange, and does not say which a
clean exit with a refused stream is. The code keeps the slot on every failure.

### Why it matters

The session that meets the failure has to find the cause and the way on by itself, against
`goal@agents-get-a-complete-workflow`. A slot nobody releases stays out of the pool.

### What would close it

The errors of `ground`, `review` and `audit` carry the recorded failure reason where there is one and the
retained take, and point to the steps that follow, under the conditions the README states, with no
second copy of them.
A test over a scripted worker whose delivery holds a failure and a clean exit reads the reason in the
error. A failure with a known exit is told from an uncertain one.
