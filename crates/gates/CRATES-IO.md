# knowledge-architect-gates

Runs the checks a change has to pass before it is merged, as one command. The complete output of each check is kept on
disk, and the report shows the useful part of what failed. The exit code comes from the checks themselves.

A project calls the library from its own maintenance program, usually a crate named xtask that is run through the Cargo
alias `cargo x`. The program holds the list of checks. There is a recommended list for Rust projects that
use knowledge-architect, and a check can be any command.

## Documentation

- The library API: [docs.rs](https://docs.rs/knowledge-architect-gates).
- The [repository README of this crate](https://github.com/teoboutin/knowledge-architect/blob/main/crates/gates/README.md).
- The project: [the repository](https://github.com/teoboutin/knowledge-architect).
