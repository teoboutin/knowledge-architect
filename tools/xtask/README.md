# xtask

The commands that maintain this repository.

- `gates` runs our checks through the library of `path@gates@README.md`. Which ones, and why, is
  `design@xtask@gates-list-primary-home`.
- `mutate` applies a change to the code and tells whether a command notices it. See `path@mutate@README.md`.
- `ci-watch` waits for GitHub's check of the commit you pushed. It never merges.
- `release-checks` compares what a release would publish with our record, our lists and crates.io. It publishes nothing.
  `path@agent-config@release.md` says when to run it and what to do about each finding.
- `transcript-kinds` counts the kinds of lines in the transcripts of Claude Code or Codex. Run it before you decide how to read a new
  one.

## Usage

```sh
cargo x gates                     # run every gate and report what failed
cargo x gates --fail-fast         # stop at the first failing gate
cargo x gates --full              # also show the output of each gate while it runs
cargo x gates --locked            # pass --locked to every gate that resolves dependencies
cargo --locked x gates --merge-ready   # before a merge: add the rebased and clean gates, imply --locked
cargo x mutate run --file <F> --replace <OLD> --with <NEW> -- <command>
                                  # apply one mutation, run the command, restore the file
cargo x mutate restore            # put the file back after a run that was killed
cargo x ci-watch                  # wait for the check of HEAD that a merge needs, at most 45 minutes
cargo x ci-watch --windows [<PR>] # the same for the run on Windows, of a merged pull request by its number
cargo x release-checks            # print what differs, exit 1 if anything does and 2 without an answer
cargo x transcript-kinds [--codex] [--json]
                                  # count line kinds in Claude Code (default) or Codex, their
                                  # harness versions and keys, the measurement before a value of
                                  # the format is classed
```

The gates, in cost order:

| gate | command |
| --- | --- |
| `rebased` | `git merge-base --is-ancestor origin/main HEAD`, under `--merge-ready` only |
| `clean` | Git reports no change and hides none, under `--merge-ready` only. By hand, `git status` shows most of it. |
| `fmt` | `cargo fmt --all --check` |
| `check` | `cargo run -q --release -p knowledge-architect -- check` |
| `commits` | `cargo run -q --release -p knowledge-architect -- commits origin/main..HEAD --base origin/main` |
| `clippy` | `cargo clippy --workspace --all-targets -- -D warnings` |
| `clippy-x86_64-pc-windows-gnu`, except on Windows | `cargo clippy --workspace --all-targets --target x86_64-pc-windows-gnu -- -D warnings`, with `CC`, `CXX` and `AR` for the target set to `true` and `RUSTC_WRAPPER` empty, as `cross_clippy` of the gates library says; by hand, `RUSTC_WRAPPER= CC_x86_64_pc_windows_gnu=true CXX_x86_64_pc_windows_gnu=true AR_x86_64_pc_windows_gnu=true cargo clippy --workspace --all-targets --target x86_64-pc-windows-gnu -- -D warnings` |
| `doc` | `cargo doc --workspace --no-deps`, with `CARGO_ENCODED_RUSTDOCFLAGS` set to `-D` and `warnings` joined by the byte 0x1f; by hand, `CARGO_ENCODED_RUSTDOCFLAGS="$(printf '%s\037%s' -D warnings)" cargo doc --workspace --no-deps` |
| `test` | `cargo test --workspace --no-fail-fast` |

`cargo klarch commits` after a commit checks its message at once, while an amend still repairs it. On main the gate
`commits` has nothing to judge and passes. See `design@xtask@checking-contribution-history`.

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
`path@mutate@README.md` for a file that someone edited meanwhile.

## Reading the result of the gates

Save the report in a file, then look at its last line.

```sh
mkdir -p target/gates && cargo x gates > target/gates/run.txt 2>&1; tail -n 1 target/gates/run.txt
```

It says `gates ok` or `gates FAILED` and names what failed. If the line is missing, the run was stopped. The part above it shows why a gate
failed, and names the file that has everything the gate printed. After a surprising failure, read it before you change anything. It is
still in `target/gates/failed/` when you have run the gates again.

The exit code is 0 when all gates passed, 1 when one failed and 2 when nothing ran. In a script use it, and not the text.
After `;` as above, the shell reports the code of `tail`, and
usually after a pipe too, per `design@gates@a-pipe-on-the-report`. `design@gates@verdict-from-each-gate-s-own-result` says what a pass does
not tell you.

## Waiting for CI

Run `cargo x ci-watch` in the background, from the worktree of the branch, after you opened the pull request and
after each push. It asks `gh` every half minute and prints one line at the end, on failure with the address of the job.

| Exit | Meaning |
| --- | --- |
| 0 | The check passed on HEAD. |
| 1 | It failed, or was cancelled or skipped. |
| 3 | The branch conflicts with main, so GitHub starts no run. |
| 4 | There is no pull request, `gh` or Git failed at the first question, or there was no result in time. |

It waits for the commit that was HEAD when you started it. After another push, start it again. Why it asks GitHub in this way
is `design@knowledge-architect@when-ci-runs-and-which-result-counts`.

## Good to know

- A build error is reported by `clippy`, `doc` and `test` alike. `--fail-fast` saves the wait.
- Run it anywhere inside the checkout. It looks for `knowledge-architect.toml` in the directories above and runs every gate from there.
- If the reader of the output goes away, the run continues and its exit code is the same.
