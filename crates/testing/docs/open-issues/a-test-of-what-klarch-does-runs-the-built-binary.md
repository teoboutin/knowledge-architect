---
kind: task
---
# Run most tests of `klarch` inside the test process

The owner agreed on 24 December 2026 to run most of these tests in process, with a few that start the program, and to do it after the
release. The reasons and what a few tests still need the program for are in `design@testing@nested-cargo-builds-the-binary`.

## What it would save

| Where | `binary.rs`, which starts the program most | When |
| --- | --- | --- |
| Linux in CI | 14 s, and 29 s with our own crates optimised | 14 December 2026 |
| Windows in CI | 117 to 173 s, most of it starting processes | November 2026, before the checker's tests moved to the library |
| Windows in CI | 67 to 117 s | 24 December 2026 |
| Windows in CI, once we started `git` less often and it no longer flushed | 29 to 74 s | 25 December 2026 |
| A workstation with 32 threads | 2 to 10 s | 24 December 2026, busy |

Most programs our tests start are `git` and not `klarch`, as `issue@testing@our-tests-are-slow-on-windows` shows, so do not expect
much of that time back from this alone. When the tests of `transcript` stopped starting `klarch`, on 25 December 2026, its starts there went from 289 to 33 and those of `git` from
2,239 to 1,805. The other gain is that a test compares values instead of text.

## What is in the way

- `history` and `init` print as they work. See
  `issue@knowledge-architect@a-typed-command-prints-and-exits-rather-than-returning-data`.
- A command that nobody listens to ends the process, which would end the test program too.

## Leads

- A test that compares the text of a refusal can use `Sandbox::refusal` now. If it also checks that nothing was printed, as
  the tests of refusals in `path@testing@tests/binary.rs` do, that part needs the program.
- Go command by command. The tests of `show`, `list` and `id` moved to `path@testing@tests/lookups.rs` when they stopped
  starting the program, and one test in binary.rs shows that the program prints their answers. Divide the rest of binary.rs per
  `issue@testing@binary-rs-is-past-one-read`.
- The owner proposed that the few tests of the program be a gate of their own in `cargo x gates`, or that we simply trust a layer that thin.
