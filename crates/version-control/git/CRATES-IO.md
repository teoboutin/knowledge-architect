# knowledge-architect-git

Wraps git for the tools of knowledge-architect. It lists what a project holds, reads the files of
a commit or of the index, keeps linked worktrees, and rewrites a range of commits. Every answer
comes from `git`, 2.43 or newer, run as a child process. A failure of git is an error carrying its
reason, never an empty answer.

This crate is one of the crates knowledge-architect's own tools are built from.

The checker and the crates of its commands depend on it; a project names the package `knowledge-architect` alone.

## Documentation

- The library API: [docs.rs](https://docs.rs/knowledge-architect-git).
- The [repository README of this crate](https://github.com/teoboutin/knowledge-architect/blob/main/crates/version-control/git/README.md).
- The project: [the repository](https://github.com/teoboutin/knowledge-architect).
