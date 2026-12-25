---
kind: opportunity
---
# Most commands print and choose an exit code where they could return a result

The owner wants to run a command in a test without starting the program. That took two changes. The arguments had to
be parsed by a function that tests can call, which `path@cli@src/klarch.rs` now has. Running a command also has to return
what it did and print nothing. The
owner called the present state "a significant architectural issue" and said of the work, "This is more work though, not for this
session." See `design@knowledge-architect@a-typed-command-returns-its-outcome`.

## What exists

The commands of `check`, `query`, `worktree-pool` and `transcript` return an outcome, and a renderer prints it.
The commands of `history` and project creation print as they go and return an exit code. A refusal
is an `Err` with its text, so a test can already compare that. The answer of `transcript` can be read only inside its crate, so the tests
in `testing` still compare its text.

## What is in the way

- Some lines are printed in the middle of a series of writes, for instance as `history` moves a ref. The result has to
  keep their order, since the command can stop between two of them.
- Each function chooses between exit 1 and exit 2 itself.
- Each crate has a copy of the function that writes to stdout and ends the process when nobody reads it. Only a renderer would need it. See
  `design@knowledge-architect@output-nobody-reads`.
- `init` prints what it did in several steps and then runs a check.

On 24 December 2026 the lines that print were 35 in `history` and 10 in project creation.

## A manifest that nobody configured gives a false pass

The functions of `check` and `query`, and `new_component`, expect a manifest that `extension::configure` has examined. Their documentation says so, and nothing
enforces it. In November 2026 a reviewer called `commands::check` directly on a project with an unknown table in its manifest. It passed, where `klarch check`
reported the table. With `CheckMode::Staged` it did not pass, since that mode configures its own copy.

`cli::run` configures for every command, so `klarch` and the programs of extensions do not meet this. A type that only `configure` can
return would rule it out. What that does to the public `Manifest` is not established. `design@query@a-function-takes-a-configured-manifest`
kept the plain manifest for that reason.

## What it would give

- Tests that compare facts and need no process. That matters most on Windows, where starting processes takes much
  of the time. `issue@testing@a-test-of-what-klarch-does-runs-the-built-binary` has the measurements.
- Another way to show the same result. There is none today. The one we had, for MCP, was removed.

## Lead

It can be done one command at a time. The exit codes and the last line of `check` and
`commits` have to stay the same. The tests that start the program show whether they do.
