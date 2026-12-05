---
kind: defect
---
# A command that cannot run exits 101, a panic, where its stderr is a pipe whose reader has closed

## Summary

`main` of `path@cli@src/main.rs` prints the could-not-run message with `eprintln!`, which panics
when stderr is a pipe whose reader has closed, since the Rust runtime ignores SIGPIPE. The process
exits 101 instead of 2, so a caller reading the exit code meets a code outside the ladder.

## Details

### What

- Measured on 2026-12-05, with the release build of this repository's `klarch` at the branch of
  slice 1 of `milestone@plans@history-commands`: a Python script opens a pipe, closes its read end,
  and runs `klarch check` from `/`, outside every project, with stderr on the write end. Exit 101.
  The same with stderr closed by `2>&-` exits 2: the runtime reopens a closed standard descriptor on
  `/dev/null`.
- Every command that fails to run takes that path, `history` among them. The setup snippet of
  `path@agent-skills@snippets/xtask-main.rs` prints its message the same way; not measured there.

### Why it matters

`principle@exit-code-ladder` gives a command that could not run exit 2; a gate or a script that
pipes stderr to a reader that stops early reads 101 and a panic message it did not ask for.

### What would close it

The could-not-run message written with `writeln!` to stderr, its error ignored, in `main` and in the
setup snippet, and a test that runs a failing command with stderr on a closed pipe and asserts exit 2.
