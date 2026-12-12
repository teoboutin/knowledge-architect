---
kind: todo
---
# No end-to-end test runs a failing command gate under `--full`

## Summary

`--full` prints a command gate's whole output live as it runs, beside the extract of a failing gate.
The one test of `path@xtask@tests/gates_bin.rs` that passes `--full` runs every gate, the command
gates passing, and asserts the failing clean gate's output alone, so the live stream of a command
gate is asserted by no test through the binary.

## Details

### What

`git grep -n -- '--full' tools/xtask/tests/` finds the flag in `path@xtask@tests/workflows.rs`,
which checks the workflows' command lines, never a run, and in
`full_prints_a_failing_clean_gate_s_output_and_its_extract` of `path@xtask@tests/gates_bin.rs`,
which asserts the clean gate's output alone. The run's handling of `--full`, in `run` of
`path@gates@src/gates.rs`, streams a command gate's child output to the terminal; a test over a fake
project, as `path@xtask@tests/gates_bin.rs` builds, could run a failing gate under it and read both
the stream and the extract. Found in the review of the first build of the gates' merge mode,
`design@gates@merge-checks-behind-one-flag`; it predates that work.

### Why it matters

A change that loses the live output under `--full`, or prints it twice, passes every gate, while CI
passes `--full` on every run, per `design@xtask@ci-differs-by-flags`, so a reader of a failed CI log
would lose the output it relies on.

### What would close it

An end-to-end test through the xtask binary that runs a failing command gate under `--full` and
asserts the live output and the extract, with a recorded mutation of the stream in `run`.
