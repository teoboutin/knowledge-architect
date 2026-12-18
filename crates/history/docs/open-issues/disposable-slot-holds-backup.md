---
kind: question
---
# Should a disposable worker checkout count as the only holder of a history backup?

## Summary

A backup can be dropped because a pool slot still reaches the old commit.
The next ordinary allocation can detach that slot elsewhere. Decide whether
a holder that disappears through routine reuse provides sufficient protection.

## Details

### What

Reproduced with klarch 0.12.0 on Linux in a temporary project. With a
released slot at the old tip, `history backups` reported “held by another
ref” and accepted an explicit drop. The old tip appeared in
`git rev-list --all` after the drop and disappeared when the pool reused
the same slot. No experimental edits or new cleanup behaviour were required.

`design@history@a-worktree-head-holds-a-backup-ref-s-commits` deliberately
tests reachability at the instant of deletion. The result satisfies that test.
The open question is whether automatic movement of a disposable checkout
should have the same weight as a branch or an ordinary detached checkout.

### Why it matters

A user may believe an independent copy remains. The next investigator can
remove the last route to the original commits without touching history tools.
The observation establishes loss of reachability from refs. Reflogs and
uncollected objects can still allow recovery.

### What would close it

Decide which worktree heads qualify in `commits_only_reached_by` in
`path@git@src/history.rs` and explain the guarantee in history command help.
Compare excluding both leased and free pool slots with keeping the current
instantaneous test and identifying temporary holders. Exercise named and
age-based selection with a slot alone, then with another durable holder.
Include older pool layouts and ordinary detached checkouts.

## Supplement

Use a fresh disposable project with an ignored target and pool. Create a
base commit and an empty child, save the child id and take a slot there.
Release the take and amend the child's message with `--allow-empty`.
Create a ref under `refs/klarch-history/reword/main/20261205T143002Z`
at the saved id. There must be no other branch or tag reaching it.
Preview and apply `history backups --drop` with that full name. Check
`git rev-list --all` before and after a take at the amended tip. Confirm
slot reuse with the returned slot number. Release the second take.
