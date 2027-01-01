# knowledge-architect

Tools and methods for developing substantial software with AI agents without losing what earlier
work established. Each change can make sense alone, and still undo something an earlier contributor took
care of. A project using it keeps a record of what matters, why, and how the software
addresses it.

- **The program, klarch.** It checks the structure of the record and that its citations resolve, looks things up
  in it, gives agents worktrees of their own, helps to rewrite Git history, and finds what was said in past sessions.
- **The handbook.** Methods for investigating, designing, implementing and reviewing, which the project
  receives as files. Agents start in AGENTS.md.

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
