---
kind: opportunity
---
# Most commands print and choose an exit code where they could return a result

The owner wants to run a command in a test without starting the program. That takes two changes. The arguments have to
be parsed by a function that tests can call, and running a command has to return what it did and print nothing. The
owner called the present state "a significant architectural issue" and said of the work, "This is more work though, not for this
session." See `design@knowledge-architect@a-typed-command-returns-its-outcome`.

## What exists

The commands of `check` return an outcome, and one renderer prints it. `query`, `transcript`, `worktree-pool`,
`history` and project creation print as they go and return an exit code. `klarch` parses in `main`. Clap can parse a given list
of words, and the tests in `path@cli@src/main.rs` use that to try declarations.

## What is in the way

- Some lines are printed in the middle of a series of writes, for instance as `history` moves a ref. The result has to
  keep their order, since the command can stop between two of them.
- Each function chooses between exit 1 and exit 2 itself.
- Each crate has a copy of the function that writes to stdout and ends the process when nobody reads it. Only a renderer would need it. See
  `design@knowledge-architect@output-nobody-reads`.
- `init` prints what it did in several steps and then runs a check.

On 7 December 2026, 123 lines printed directly. 59 were in `query` and 41 in `history`.

## What it would give

- Tests that compare facts and need no process. That matters most on Windows, where starting processes takes much
  of the time. `issue@testing@a-test-of-what-klarch-does-runs-the-built-binary` has the measurements.
- Another way to show the same result. There is none today. The one we had, for MCP, was removed.

## Lead

It can be done one command at a time, beginning with one that only reads. The exit codes and the last line of `check` and
`commits` have to stay the same. The tests that start the program show whether they do.
