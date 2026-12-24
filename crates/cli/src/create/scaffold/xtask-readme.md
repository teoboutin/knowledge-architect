# xtask

The maintenance commands of this project. `cargo x --help` lists them.

- `cargo x gates` runs every check a change must pass. src/main.rs takes the list from
  `rust_project`. You can change it there.
- `cargo klarch` runs the knowledge-architect tools at the version pinned in Cargo.toml.
- `cargo klarch mutate` tries a deliberate mistake against the tests.

Add the project's own commands here. The crate is never published.
