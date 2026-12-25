---
kind: opportunity
---
# `init` cannot add the maintenance crate to an existing Cargo workspace or package

With a Cargo.toml in PATH or above, `klarch init` stops and names `--docs-only`. The project then copies the
maintenance crate, its workspace member, its aliases and its checkout variable by hand, following
the handbook page references/setup/tools.md. Nobody has asked for more so far.

## What it would take

`init` would have to edit the `members` of a workspace that someone else wrote, and merge
.cargo/config.toml. It would also have to decide what to do with a maintenance crate that is already there. No command edits these
files today. See `design@cli@rust-scaffold`.

We followed the steps by hand on a small workspace on 24 December 2026. The gates passed. A script for the same steps could
be a first version.

## When to take it up

When a project with a workspace asks for it, or gets the steps wrong.
