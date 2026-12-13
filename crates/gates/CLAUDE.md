# Gates

The library that runs a project's merge gates. What it does for a user is
`path@gates@README.md`; why it is shaped this way is `register@gates@design`.

## No test here may invoke a gates run over a real project

`cargo test --workspace --no-fail-fast`, run by the test gate, compiles and runs this crate's own tests. A test
that runs the gates over this repository runs the suite that is running it. Test the pieces
(distillers, the verdict, the list, the argument insertion) through their functions, and the
spawn helper through short `sh -c` children. The runner is tested end to end through this
repository's xtask binary, `path@xtask@tests/gates_bin.rs`, over a fake project.

## Prints go through `say` and `complain`

A bare `println!` or `eprintln!` added here panics the run into exit 101 when the reader closes the
pipe; `say` and `complain` of `path@gates@src/process.rs` ignore the write error.
