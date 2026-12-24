# knowledge-architect-gates

Runs the checks a change has to pass before it is merged, as one command. Each check is called a gate. They run in
order, the complete output of each is kept in a file, and the report shows the useful part of what failed.

A project calls the library from a small program of its own, usually a crate named `xtask` that is run
through the Cargo alias `cargo x`. The program holds the list of gates. Most start from the list we recommend for a
Rust project that uses knowledge-architect. The checker is not required, and a gate can be any command. The library's
interface is at <https://docs.rs/knowledge-architect-gates>, with an example of such a program.

## What a run produces

```text
fmt        ok        0.6s
clippy     FAILED    12.3s, exit status: 101, full log: target/gates/clippy.log
test       ok        41.0s

── clippy ── full log: target/gates/clippy.log
error: unused variable: `x`
...

gates FAILED: clippy
```

- **The last line** starts with `gates ok` or `gates FAILED` and names what failed and what did not run. If it is missing, the run was
  stopped before its end.
- **`target/gates/<gate>.log`** holds everything a gate printed. Read it when the report does not explain a failure. Logs of an
  earlier run are removed at the start.
- **A line on slow tests** names those that ran over 60 seconds.
- **The exit code** is 0 when every gate ran and passed, 1 when one failed or could not be started, and 2 when nothing ran, for example outside a
  project. If Cargo cannot build your program, the code is Cargo's own 101.

After `cargo x gates | tail` the shell gives you the exit code of `tail`, unless its option `pipefail` is on. Do not put a push or a
merge behind such a command. The last line of the report still tells you the result.

In GitHub Actions each gate is a section of the log that can be folded, and a failed gate adds an error to the summary.

## The options

| Option | Effect |
| --- | --- |
| `--fail-fast` | Stop at the first gate that fails. Without it every gate runs, so that you get the whole list of what to repair. |
| `--full` | Also show the output of each gate while it runs |
| `--locked` | Pass `--locked` to every Cargo command that reads `Cargo.lock` |
| `--merge-ready` | The run before a merge, described below |
| `--ci` | Set `KNOWLEDGE_ARCHITECT_CI=1` for every gate. A test that needs a tool some machines lack can fail without it there, and skip elsewhere. |

## Before a merge

```sh
git fetch origin main
cargo --locked x gates --merge-ready
```

This adds two gates and implies `--locked`.

- **`rebased`** requires that your branch contains the main branch, as your clone knows it. Fetch first.
- **`clean`** requires that Git reports no change, so that you do not forget to add a file.

The first `--locked` is for Cargo. Without it `cargo x` can change `Cargo.lock` before the gates start.

**An ignored file can still be missing from your commit.** If a rule ignores a source file, the gates read it and pass, and a clone does not
build. `clean` names the ignored files under `src`, `tests`, `benches` and `examples`, and any `build.rs`, at the end of the
report. To be sure, run the gates in a fresh checkout, as CI does.

`clean` looks at the whole worktree and needs a few things from the project.

- Ignore `target/`, since the logs go there. Otherwise `clean` fails and gives the rule to add.
- Put that rule in the project or in `.git/info/exclude`. A rule in your personal ignore file does not count.
- A sparse checkout always fails, because Git then hides the state of the files it leaves out.

## Clippy for another system

The recommended list judges the code of the system it runs on. Beside that list, the library offers
`cross_clippy(target)`, a gate that runs clippy for another target on the machine at hand, with no cross
compiler. A project adds it to its own list, and one that never does is not concerned:

```rust
let mut gates = rust_project(checker, "origin/main");
gates.extend(cross_clippy("x86_64-pc-windows-gnu"));
```

The gate is named `clippy-<target>`. On a machine that already runs that system you get nothing, even for another processor or C library. Install the
target's standard library with `rustup target add <target>`, or list it under `targets` in the project's `rust-toolchain.toml`.

It reports what does not compile and what Clippy finds. It runs no test. Its limits:

- **C code is not compiled.** The gate names a program that does nothing as the C compiler of the target. Some dependencies do not accept
  that, such as `openssl` and `aws-lc-rs`. If you have a real cross compiler, remove the variables from the gate's `envs`.
- **A build script that asks the compiler what it supports can get a wrong answer.** CI on that system judges the rest.
- **An `-msvc` target fails.** Use the `-gnu` one.
- **`RUSTC_WRAPPER` is empty for this gate**, so a cache such as `sccache` does not help it.
- Every machine that builds the project downloads the target if you list it under `targets`. A finding in code that all systems share is reported twice.

`design@gates@cross-clippy-gate` explains why it is not in the recommended list.

## On Windows and macOS

The gates run there with the same command. The alias `cargo x` has to run your program in the release profile, as
`run -q --release -p xtask --`. In the dev profile a gate can rebuild the program that is running the gates, and Windows refuses to replace it.
If `check` still fails on Windows with such an error, look for a variable `RUSTC_BOOTSTRAP` or a `--config` with a profile
setting. Either one makes Cargo build the program again.

## License

Licensed under either of the MIT license (LICENSE-MIT) or the Apache License 2.0
(LICENSE-APACHE), at your option.
