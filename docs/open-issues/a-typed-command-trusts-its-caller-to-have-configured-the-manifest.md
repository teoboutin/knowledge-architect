---
kind: todo
---
# A typed command trusts its caller to have configured the manifest, and answers wrongly when it has not

## Summary

Each command's function in `path@check@src/commands/mod.rs`, in `query`, and `new_component` of `create` takes a manifest its extensions have configured,
as each crate's documentation says, and nothing enforces that. Given a manifest nothing configured, it can pass where `klarch` fails, so the
precondition is to be enforced in the end rather than stated.

## Details

### What

The installer below has retired. Check the surviving index command and other typed callers.

Measured by an adversarial reviewer with a binary linking `knowledge-architect-check` and calling `commands::*` directly, over a
project with `[bogus-table]` and `x = 1` added to its manifest, staged:

| call | result |
| --- | --- |
| `klarch check` | `[bogus-table] is a table no extension of this binary reads`, exit 1 |
| `commands::check` with `CheckMode::Working` or `CheckMode::Fix`, on `Manifest::load` | `PASSED: no findings`, exit 0 |
| `commands::check` with `CheckMode::Staged`, on the same manifest | exit 1, since `path@check@src/commands/history/tree.rs` configures its own snapshot's manifest |
| `klarch index` and `klarch install-agent-skills` | exit 2 |
| `commands::index` and `commands::install_agent_skills`, on the same manifest | exit 0 |

So one function gives two verdicts by its mode, and a caller that forgets the call gets a false pass, with its writers running
over a manifest the binary refuses. `cli::run` configures for every command, so `klarch` and an extension's binary do not meet it.

A lead, not a decision: a type only `extension::configure` can return, which each typed command takes in place of `&Manifest`.
Not established: what that does to `Manifest` as the facades publish it.

`design@query@a-function-takes-a-configured-manifest` weighs the same type for `query`, and keeps the plain manifest while
the extent of the type's change to `Manifest` is not established, the session's ranking. In `create`, `init` and
`new_component` configure the manifest they parse from the text they wrote, and `new_component` still takes the caller's as configured.

### Why it matters

`design@knowledge-architect@a-typed-command-returns-its-outcome` offers these functions to every caller in this project, a frontend that is no command line included should one be written, and
`goal@documentation-stays-consistent` holds that a tree the checker passes conforms. A precondition a caller can miss, with no
refusal, gives a pass on a tree the same checker fails.

### What would close it

A typed command cannot be given a manifest nothing configured, by its type or by a refusal, with a test over `[bogus-table]`, and
the module's doc stops stating it as a precondition.
