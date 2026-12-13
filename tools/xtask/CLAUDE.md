# xtask

What it does and how to run it is `path@xtask@README.md`; why it is shaped
this way is `register@xtask@design`. The gates run through the published library,
`path@gates@CLAUDE.md`, whose contracts hold for every gate this tool runs.

## Prints go through `say` and `complain`

Outside the tests' stand-in `path@xtask@src/bin/fake_cargo.rs`, xtask writes its stdout through
`knowledge_architect_gates::process::say`, never a bare `println!`. It writes its stderr through
`complain`, never a bare `eprintln!`, as its `abort` does, per
`design@knowledge-architect@stderr-written-with-its-error-ignored`.

## No test here may invoke the gates

`cargo test --workspace --no-fail-fast`, run by the `gates` subcommand, compiles and runs this crate's own
tests. A test that invokes `cargo x gates` (or `cargo run -p xtask -- gates`) therefore runs
the suite that is running it. `path@xtask@tests/gates_bin.rs` runs the built binary over a fake
project, whose gates are stubbed, and asserts the library's contracts through it: the pipe
refusal, the run-all default, the scrubbed `RUSTC_BOOTSTRAP`, `--locked`, the merge checks and
the annotations under Actions.

## The example is another project's main

`path@xtask@examples/setup_snippet.rs` compiles the maintenance crate's main that the setup skill
shows. That main is written for an adopting project, so the conventions of this file, `say` and
`complain` among them, do not apply to it.
