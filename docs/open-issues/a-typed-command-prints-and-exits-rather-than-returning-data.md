---
kind: opportunity
---
# A typed command of `query`, `transcript`, `worktree-pool`, `history` or project creation prints and can end the process, rather than returning its outcome

This observation concerns the former installed suite. Recheck it against current guidance
and its implementation. Historical identifiers below, including in quotations,
use slashes between their parts.

Each command's function in `query`, `transcript`, `worktree-pool` and `history`, and in `path@cli@src/create.rs`, takes the domain's types and names no clap type, and still
prints as it works, returns `Result<ExitCode, String>`, and ends the process with exit 2 on a closed stdout. A
frontend of this project that is no command line, should one be written, would call it, and receive stdout text and a
process exit. `design@knowledge-architect@a-typed-command-returns-its-outcome` states the shape these
commands diverge from, which the checker's own commands, in `path@check@src/commands/mod.rs`, already have: they
return outcomes, which `check`'s `render` prints.

## Context

Measured, for each crate, with `grep -rhE 'out(ln)?!\(' crates/<crate>/src --include=*.rs | wc -l`
on 2026-12-07: 123 lines print through `out!` or `outln!`, 59 in `query`, 11 in `transcript`, 5 in
`worktree-pool`, 7 in project creation and 41 in `history`. Each of `query`, `transcript`, `worktree-pool` and `history` holds a writer, and `create` a macro over
`check`'s. Three things stand in the way of returning data:

- some of those lines sit inside a write loop, as a command of `history` prints each step as it moves a ref;
- each function chooses between exit 1 and exit 2 itself;
- each crate's copy of `write`, as `path@query@src/output.rs`, calls `std::process::exit(2)` on a closed stdout, per
  `design@cli@exit-code-ladder`.

Ruled out at the design audit of the slice that moved the binary to the top: moving `output` to `cli` alone, since
`cli` sits above this crate, which could not then print.

## Why it matters

`design@knowledge-architect@a-typed-command-returns-its-outcome` states the shape these commands diverge from, and
design / agent-skills / top-level-binary-crate argues, for every project that adopts the workflow, that a frontend that is
no command line gets a typed API. Here, where such a frontend would be a crate of this project, since no goal names one as
an intended consumer, until this is done that holds in part: the frontend names no clap type, and gets no value it can lay out itself. A test of a command's
outcome also reads printed text, or runs the binary, where it could read a value, against
`design@knowledge-architect@a-typed-command-returns-its-outcome`.

Findings are to be returned in the end, and not only printed, on the development guidelines rather than on a goal of their
own. The default shape of design / agent-skills / default-code-shape supports it: "the logic pure and its side effects in a
thin layer that decides nothing a test of the logic should cover", where a command that prints inside its write loop, chooses its
exit code and ends the process holds side effects in its logic. A guideline is a default, so it ranks the shapes as a default
does and no goal ranks them.

Which printed forms are interface is `design@knowledge-architect@printed-output-internal-unless-named`: of what `klarch`
prints, its exit codes and its verdict line alone. A command that returns data offers it by a library function, and no
machine-readable form is built, per the same head.

## Possible resolution

Each typed command of these crates returns a value holding what it found and what it wrote, and a renderer prints it
and maps it to an exit code, as `check`'s commands do. The binary's suite holds the exit codes unchanged, and a
test of a command reads its outcome, never its printed text. It
can be done one command at a time; each crate's copy of `write` becomes its renderer's, per
`design@knowledge-architect@output-nobody-reads`.
