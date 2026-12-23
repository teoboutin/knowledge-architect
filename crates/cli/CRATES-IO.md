# knowledge-architect

A checker for a project's design record, and the agent workflow that writes it. It is built for
projects developed mostly by AI agents.

- **The checker, klarch.** A project declares in a manifest what it records and where: its
  components, their design decisions, open issues and tripwires, and the project's goals. The checker verifies that
  every reference between those records resolves, that every record has the shape its register
  declares, and that the generated listings are current.
- **The agent workflow.** Start in AGENTS.md and follow the committed handbook
  for investigation, design, implementation and review. The CLI shows
  what the project recorded and what past sessions discussed.

## Install and run

A project pins one exact version in its manifest, `[project] checker-version`, and a binary of
another version refuses to run. The project is a Rust project, whose maintenance crate depends on
this one and runs the checker. A binary its user installs creates the project with `init`, which
pins that binary's version:

```sh
cargo install --locked knowledge-architect
klarch init my-project
```

Inside the project read AGENTS.md. For an older installation, read the
[changelog](https://github.com/teoboutin/knowledge-architect/blob/main/crates/cli/CHANGELOG.md)
and preview `klarch setup --handbook` before applying changes.

## Documentation

- The commands, the smallest manifest and the exit codes: the
  [repository README of this crate](https://github.com/teoboutin/knowledge-architect/blob/main/crates/cli/README.md).
- What a manifest declares and the rules it is checked by: the
  [README of the checks](https://github.com/teoboutin/knowledge-architect/blob/main/crates/knowledge/check/README.md).
- The library API, for a binary that registers extensions:
  [docs.rs](https://docs.rs/knowledge-architect).
- The project, its goals and its design: [the repository](https://github.com/teoboutin/knowledge-architect).
