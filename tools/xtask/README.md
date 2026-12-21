# xtask

Workflow automation for this repository. `mutate` runs the published hand mutation, `path@mutate@README.md`, over this
repository, `transcript-kinds` counts the line kinds of every project's Claude Code or Codex transcripts, and
`gates` runs the project's gates
(what CI runs) through the published gates library, `path@gates@README.md`, keeps every byte they
emit, and prints only what needs acting on. The gate list in `path@xtask@src/gates.rs` is the
primary home of what the gates are, per `design@xtask@gates-list-primary-home`.

## Usage

```sh
cargo x gates                     # run the gates, distilled output; refuses a pipe on stdout
cargo x gates --fail-fast         # stop at the first failing gate
cargo x gates --full              # additionally stream raw output live
cargo x gates --locked            # pass --locked to every gate that resolves dependencies
cargo --locked x gates --merge-ready   # before a merge: add the rebased and clean gates, imply --locked
cargo x gates --ci                # hold CI's requirements: set KNOWLEDGE_ARCHITECT_CI=1
cargo x mutate run --file <F> --replace <OLD> --with <NEW> -- <command>
                                  # apply one mutation, run the command, restore the file
cargo x mutate restore            # unwind a run that was killed
cargo x transcript-kinds [--codex] [--json]
                                  # count line kinds in Claude Code (default) or Codex, their
                                  # harness versions and keys, the measurement before a value of
                                  # the format is classed
```

The gates, in cost order:

| gate | command |
| --- | --- |
| `rebased` | `git merge-base --is-ancestor origin/main HEAD`, under `--merge-ready` only |
| `clean` | no path `git status --porcelain --untracked-files=all --ignore-submodules=untracked` lists, and no index entry marked assume-unchanged or skip-worktree, read by the gates library through the git library, under `--merge-ready` only |
| `fmt` | `cargo fmt --all --check` |
| `check` | `cargo run -q --release -p knowledge-architect -- check` |
| `clippy` | `cargo clippy --workspace --all-targets -- -D warnings` |
| `clippy-x86_64-pc-windows-gnu`, except on Windows | `cargo clippy --workspace --all-targets --target x86_64-pc-windows-gnu -- -D warnings`, with `CC`, `CXX` and `AR` for the target set to `true` and `RUSTC_WRAPPER` empty, as `cross_clippy` of the gates library says; by hand, `RUSTC_WRAPPER= CC_x86_64_pc_windows_gnu=true CXX_x86_64_pc_windows_gnu=true AR_x86_64_pc_windows_gnu=true cargo clippy --workspace --all-targets --target x86_64-pc-windows-gnu -- -D warnings` |
| `doc` | `cargo doc --workspace --no-deps`, with `CARGO_ENCODED_RUSTDOCFLAGS` set to `-D` and `warnings` joined by the byte 0x1f; by hand, `CARGO_ENCODED_RUSTDOCFLAGS="$(printf '%s\037%s' -D warnings)" cargo doc --workspace --no-deps` |
| `test` | `cargo test --workspace --no-fail-fast` |

Run `cargo klarch commits` after each commit and before pushing it.
The local gate list omits the library's range check because this project
changes the checker itself. See `design@xtask@checking-contribution-history`.

## Before mutating a build input

To check the contents of `path@knowledge-architect@.cargo/config.toml`,
a direct read or a test on sample text can suffice. To check how Cargo
behaves without a setting, run the experiment outside the principal
checkout's directory tree. Our usual feature worktrees
and pool slots are separate Git checkouts **inside** that tree.
Cargo can inherit the setting you removed from the enclosing checkout.

Both `cargo x` and `cargo klarch` build their runners from this workspace.
Check `cargo tree -p xtask` or `cargo tree -p knowledge-architect` for
dependencies. Even a change in a library several levels down can stop
the recovery command from building. In addition, xtask compiles
`path@transcript@src/reader.rs`, `path@transcript@src/inventory.rs` and
`path@transcript@src/kinds.rs` directly.

For example, with the default Cargo target directory on Linux, prepare
a copy before a risky experiment. Keep the printed path for recovery.

```sh
cargo build --release -p xtask
recovery=$(mktemp -d)
cp target/release/xtask "$recovery/xtask"
echo "$recovery/xtask"
"$recovery/xtask" mutate restore --help
```

If the run is interrupted and Cargo cannot rebuild xtask, run the saved
executable with `mutate restore` from the same project root. See
`path@mutate@README.md` for how to handle concurrent edits.

## What a run produces

**Stdout must be a terminal or a file.** `gates` refuses to start when stdout is a pipe, per
`design@gates@gates-refuse-a-pipe`: a pipe's reader replaces the exit code and a filter drops
lines. To save the text in a fresh checkout, create the destination first.
Run `mkdir -p target/gates && cargo x gates > target/gates/run.txt 2>&1`. Under
GitHub Actions (`GITHUB_ACTIONS=true`) a pipe is accepted, since the runner reads the exit code
itself, and each gate is wrapped in `::group::` and, when it fails, one `::error` line, per
`design@gates@annotations-under-actions`.

- **stdout**: one verdict line per gate. Each failed gate adds a distilled extract, headed by
  the path of its log.
- **`target/gates/<gate>.log`**: the gate's complete output, a command gate's two streams or the
  clean gate's own lines, always written.
  When the distilled view is not enough, read the log; nothing is ever only on stdout.
- **A slow-tests line** whenever libtest warned that a test ran over 60 seconds, naming the
  tests.
- **Exit code**: 0 exactly when every gate ran and passed, 1 when a gate failed or could not be
  started, and 2 when the run could not start, refused before any gate ran, per
  `design@gates@a-refusal-exits-two`. Output handling never changes it,
  per `design@gates@verdict-from-each-gate-s-own-result` — so scripts and sessions can trust the code without
  reading anything.

## What to respect

- All gates run by default, even after a failure; the report is a complete work list. On a
  broken build the test gate repeats clippy's compile errors — pass `--fail-fast` when that
  wait is not worth it.
- The tool must be run from inside the checkout: it locates the project root by walking up to
  `knowledge-architect.toml`, the name the `MANIFEST_NAME` constant of the package `knowledge-architect` spells, and runs every
  gate from there.
- A closed stdout is safe: when the reader closes it, what is printed truncates and nothing
  changes about the run, the logs or the exit code.
