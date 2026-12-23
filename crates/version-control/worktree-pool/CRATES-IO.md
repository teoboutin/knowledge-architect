# knowledge-architect-worktree-pool

The worktrees a clone shares across checkouts: a pool of permanent detached worktrees, one slot leased to each agent
of a batch at one commit, with a scratch directory, a target directory and a build job count, the slot kept between leases so
its next build is incremental; and a feature worktree made on a new branch for a session's work.

A release gives up everything in the slot but its build directory: the next take or prune discards edits, commits made in
the slot and other files there, in slots made by earlier versions too. Move work worth keeping to a branch before releasing
or upgrading.

This crate is one of the crates knowledge-architect's own tools are built from.

A project names the package [knowledge-architect](https://crates.io/crates/knowledge-architect) alone, whose binary offers
the command `worktree` and whose page says how to install and run it.

## Documentation

- The library API: [docs.rs](https://docs.rs/knowledge-architect-worktree-pool).
- The [repository README of this crate](https://github.com/teoboutin/knowledge-architect/blob/main/crates/version-control/worktree-pool/README.md).
- The project: [the repository](https://github.com/teoboutin/knowledge-architect).
