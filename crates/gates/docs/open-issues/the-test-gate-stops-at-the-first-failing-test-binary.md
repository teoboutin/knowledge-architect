---
kind: defect
---
# The test gate stops at the first failing test binary, so a run reports no verdict on the binaries after it

## Summary

The test gate runs `cargo test --workspace` with no `--no-fail-fast`, so cargo stops at the first
test binary with a failing test, and every later binary and every doc-test runs in no run of the
gates until that failure is repaired. A run's work list then holds one failure where several may
exist, against `design@gates@gates-run-all`, whose ground is that the gates' deliverable is a
complete work list.

## Details

### What

- The command: the `test` gate's arguments in `path@gates@src/gates.rs`, `test --workspace`; a
  search of `path@gates@src/` and `path@xtask@src/` for `no-fail-fast` returns nothing, run by the
  code-claims reviewer of the branch that repaired the test of `worktree feature` on every system.
- Instance: the run of `platforms.yml` on the last head of the pull request that landed feature
  worktrees, run 47711948806 on GitHub. On macOS and on Windows the last test binary run was
  `path@testing@tests/worktree.rs`, which held the one failing test, followed by
  `error: test failed, to rerun pass -p knowledge-architect-testing --test worktree`, and no
  `Doc-tests` line: the tests of `transcript`, `worktree-pool` and `xtask`, and every doc-test, ran
  in neither job.
- A second instance: run 47840614981, the run of `platforms.yml` on the last head of pull request
  131. Its Windows job stopped at `path@git@tests/update_worktree_refusal.rs`, with
  `error: test failed, to rerun pass -p knowledge-architect-git --test update_worktree_refusal`, so
  the binaries of every package after `git` in cargo's order and every doc-test ran in no job; its
  macOS job was cancelled.
- `--fail-fast` of the gates stops at the first failing gate, which is the opt-in the head names;
  within the test gate, cargo's own default stops at the first failing binary, which no flag of the
  gates changes.

### Why it matters

A repair of the one failure a run shows gives no verdict on the binaries that did not run, so a
second failure costs a second run, on a system such as macOS or Windows where a run is a CI run of
several minutes, which `design@gates@gates-run-all` exists to avoid.

### What would close it

The test gate passing `--no-fail-fast` to `cargo test`, with its distiller still naming every
failing test, and a test of the gate's arguments; or a decision, in `register@gates@design`, that
the test gate keeps cargo's default, with its reason.
