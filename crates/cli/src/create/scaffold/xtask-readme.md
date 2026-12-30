# xtask

The maintenance commands of this project. `cargo x --help` lists them.

- `cargo x gates` runs every check a change must pass. src/main.rs takes the list from
  `rust_project`. You can change it there. The last line of the report says whether the gates passed
  and names what failed. If it is missing, the run was stopped. The full output of each gate is in
  target/gates/ until the next run, and what a failed gate printed stays longer, in
  target/gates/failed/.
- `cargo klarch` runs the knowledge-architect tools at the version pinned in Cargo.toml.
- `cargo klarch mutate` tries a deliberate mistake against the tests.

Add the project's own commands here. The crate is never published.
