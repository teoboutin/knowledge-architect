# knowledge-architect-worktree-pool

A pool of permanent detached git worktrees per clone, under git's common directory: one slot leased to each agent of a batch at
one commit, with a scratch directory, a target directory and a build job count, the slot kept between leases so its next build
is incremental.

This crate is one of the crates knowledge-architect's own tools are built from.

A project names the package [knowledge-architect](https://crates.io/crates/knowledge-architect) alone, whose binary offers
the command `worktree` and whose page says how to install and run it.

## Documentation

- The library API: [docs.rs](https://docs.rs/knowledge-architect-worktree-pool).
- The [repository README of this crate](https://github.com/teoboutin/knowledge-architect/blob/main/crates/worktree-pool/README.md).
- The project: [the repository](https://github.com/teoboutin/knowledge-architect).
