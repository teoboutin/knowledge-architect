---
kind: question
---
# A slot builds with the main checkout's Cargo configuration, which the installed text does not tell an adopting project

## Summary

A slot lies under the main checkout's directory, so a cargo started in it reads the Cargo
configuration files of the main checkout's directories as well as the slot's own. In an adopting
project, a reviewer's build in a slot taken at a commit whose configuration lacks a key the main
checkout's file holds builds with that key, and a mutation of the configuration survives in a slot.
This repository's development skill says so for its own case; no installed text says it to an
adopting project.

## Details

### What

`design@worktree-pool@pool-location` records the cost: slots are `<common>/klarch/worktrees/<n>`,
inside the main checkout's directory for a clone whose common directory is its `.git`, and Cargo
reads the configuration of every parent directory, field by field. The self-consistency review of
the branch that added the pool showed it in this repository: from a directory under `.git/klarch/`
with no `.cargo/` of its own, `cargo klarch`, an alias defined only in the main checkout's
`path@knowledge-architect@.cargo/config.toml`, printed the binary's usage, where the same command in
a directory outside the repository printed ``error: no such command: `klarch` ``.

`skill@klarch-development@other-checkouts` sends a mutation of this repository's cargo
configuration to a worktree added by hand outside the main tree, never a slot. The installed text
sends every reviewer that runs a mutation to a slot, per `design@agent-skills@slot-users`, and names
no exception.

The same review met a second effect of the location: `cargo init` run in a directory of the pool
with no `Cargo.toml` of its own, such as a scratch directory under `<common>/klarch/scratch/`,
added that directory to the main checkout's `[workspace] members` and wrote its package into the
main checkout's `Cargo.lock`, which Cargo does for a new package inside a workspace's directory.
A slot holds the project's root `Cargo.toml`, so a cargo command in a slot is not affected.

The question: does the installed text owe an adopting project the case, in the review's invariants
or the development skill's adversarial reviewers, that a test whose result depends on the Cargo
configuration, or a cargo command that creates a package, does not run in a directory of the pool?

### Why it matters

The failure is silent: a mutant of the configuration survives a test that would catch it, and a
reviewer reports a surviving mutant, or a build that passes where the commit's own configuration
fails, as the commit's. `design@agent-skills@slot-users` gives every mutation a slot, and
`goal@agents-work-without-drift` counts on a review's verdict being the commit's.

### What would close it

A reading of the installed text against the case, deciding whether an adopting project's sessions
meet it, by how often an adopting project's mutations touch its Cargo configuration, read in the
retrospective files this repository receives from adopting projects; then either a sentence
in the installed text that names the case and where such a test runs, with the head it needs, or
a recorded judgement that no adopting project's act differs, which closes this entry.
