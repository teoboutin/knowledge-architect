# mutate

What the modes do and how to run them is `path@mutate@README.md`; why they are shaped the way they
are is `register@mutate@design`.

## Every line goes through `say!` and `complain!`

Before writing output, read the module comment of `path@mutate@src/print.rs`.

## Only one branch of the restore writes to the target

Before changing a branch of `unwind`, read the doc of `restore_verdict` in
`path@mutate@src/harness.rs`.

## The stale-binary trap

Restoring a file with an old modification time leaves cargo running the previous mutant's build.
Every restore is a fresh `fs::write`, which updates it; a restore by renaming a saved copy brings
the trap back.

## There is no automatic discharge of a record

The decision is `design@mutate@discard-is-the-callers-word`; the test
`a_duplicated_region_does_not_discharge_the_record` in `path@mutate@tests/modes.rs` guards it.

## Mutating this crate with `cargo x mutate`

A run of several mutations of this crate costs a build of xtask per mutation.
A mutant that removes a refusal of a FIFO target makes the test that builds one block on its read:
a test under mutation that never returns is a catch, ended by killing it.
