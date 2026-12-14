---
kind: todo
---
# No test shows that a take whose add git refuses before writing removes the empty slot directory it made

## Summary

`new_slot` of `path@worktree-pool@src/take.rs` creates a slot's directory, then asks git to add the
worktree into it. Where git refuses before writing into it, `new_slot` removes the empty directory.
No test reaches that removal: an adversarial reviewer's mutation that deletes it survived the whole
suite of the crate.

## Details

### What

- Measured on 2026-12-14, at the head of the branch of the release's quick fixes, by the
  adversarial reviewer of `worktree-pool`: `cargo x mutate run` deleting the line
  `let _ = std::fs::remove_dir(&path);` of the last refusal of `new_slot` gave `SURVIVED`, under
  the `take::` tests and under `cargo test -p knowledge-architect-worktree-pool`.
- Without the removal, the empty numbered directory stays: `Pool::slots` counts no directory that
  holds no `.git` file, and the exclusive create of `new_slot` skips its number at every later take.
- Not established: which input makes git refuse before writing into the directory, other than a
  failure of `git worktree prune` before the retry.

### Why it matters

A regression of the removal would leave one more skipped slot number per refused take, which no
test reports.

### What would close it

A test that makes git refuse the add before it writes, and asserts the slot's directory is gone,
with the deletion of the removal recorded as caught.
