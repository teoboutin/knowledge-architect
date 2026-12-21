---
kind: defect
---
# A mutation of a `Cargo.toml` leaves `Cargo.lock` rewritten after the run

`cargo x mutate run` writes back only the file it mutated. A mutation of a `Cargo.toml` that adds a
dependency makes the command's build rewrite `Cargo.lock`, and the run's restore leaves that rewrite
in the tree. A commit made afterwards without care records a lock file with a dependency no manifest
declares.

## Context

`unwind` and `restore_record` in `path@mutate@src/run.rs` compare and write back the one target the
record holds, per `design@mutate@restore-by-comparison`; no line of the crate's source names
`Cargo.lock`.

The instance, in a project that uses the workflow, pinned at 0.11.0 (C2 of
2026-12-05-ventus-backend-protocol-slice-5-klarch-workflow): a test checked that a package depends
on exactly one crate; its mutation added a dependency to the package's `Cargo.toml`, the build the
command ran rewrote `Cargo.lock`, and the tree was left dirty after a run that restored its target.
An adversarial reviewer and the session both met it, and the session restored the lock file by hand.
Not reproduced in this repository; the mechanism, cargo updating the lock file when a manifest gains
a dependency and `--locked` is not given, is an assumption, not measured here.

Ruled out as a repair: the command run with cargo's `--locked`, which makes the build fail, a
failure that reads as caught, as `issue@mutate@an-environment-failure-reads-as-caught` records of an
environment failure, so the verdict would be false.

## Why it matters

Restoring the target can leave a contributor with an unrelated change
to commit by mistake. `design@mutate@restore-by-comparison` explains
when the tool can restore the mutation target. Extending that policy
to the lock file would require knowing which changes belong to the
command and which belong to someone else. See
`principle@protect-project-work`. A changed lock file alone cannot
establish that overwriting it is safe.

## Possible resolution

A run whose target is a `Cargo.toml` records `Cargo.lock` with the pre-image, and the restore writes
it back by the same comparison, only where it equals what the run left, and reports the restore in
its output; or a run that names, in its output, every tracked file other than the target that
differs after the command, so the caller restores it. A test drives a mutation that adds a
dependency and asserts the lock file's state after the run, shown to fail without the repair.
