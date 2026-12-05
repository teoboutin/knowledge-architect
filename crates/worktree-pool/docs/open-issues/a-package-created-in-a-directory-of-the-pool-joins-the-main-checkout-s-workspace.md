---
kind: question
---
# A package created in a directory of the pool joins the main checkout's workspace, which the installed text does not tell an adopting project

## Summary

The pool's directories lie inside the main checkout's directory, so `cargo init` run in one of
them that holds no `Cargo.toml` of its own, such as a scratch directory, adds that directory to the
main checkout's workspace and writes its package into the main checkout's `Cargo.lock`. No
installed text tells an adopting project's agents that a package they create in their scratch
directory edits the live tree.

## Details

### What

`design@worktree-pool@pool-location` places the scratch directories at `<common>/klarch/scratch/`,
inside the main checkout's directory for a clone whose common directory is its `.git`. The
self-consistency review of the branch that added the pool showed it in this repository: `cargo init`
run in a directory of the pool with no `Cargo.toml` of its own added that directory to the main
checkout's `[workspace] members` and wrote its package into the main checkout's `Cargo.lock`, which
Cargo does for a new package inside a workspace's directory. A slot holds the project's root
`Cargo.toml`, so a cargo command in a slot is not affected.

The other effect of the location, a test of the Cargo configuration run in a slot, is decided:
such a test runs outside the main checkout, per
`design@agent-skills@cargo-configuration-outside-the-pool`.

The question: does the installed text owe an adopting project the case, in the review's invariants
or the agents that write in a scratch directory, that a cargo command that creates a package does
not run in a directory of the pool?

### Why it matters

The review's invariants forbid a reviewer to edit the live tree, and a reviewer that creates a
scratch package in its scratch directory edits the main checkout's `Cargo.toml` and `Cargo.lock`
without knowing it. The dispatcher's check of the tree before its commit is the one procedure that
sees the edit.

### What would close it

A reading of the installed text against the case, deciding whether an adopting project's agents
create packages in their scratch directories, read in the retrospective files this repository
receives from adopting projects; then either a sentence in the installed text that names the case,
with the head it needs, or a recorded judgement that no adopting project's act differs, which
closes this entry.
