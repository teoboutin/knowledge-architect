# knowledge-architect-history

The commands that rewrite a branch's git history and answer queries over it, behind a typed API with no argument parser:
today the blobs a branch adds at or above a size, each with its paths, the commits that add it, and whether HEAD still holds a
file at each path; the messages of named commits replaced, every tree kept; commits moved, gathered or folded into their
targets by a merge replay, the generated files written again through a hook; commits split by the paths they change; files that the branch adds and
deletes again removed from its commits; and the backup refs a rewrite leaves.

This crate is one of the crates knowledge-architect's own tools are built from.

A project names the package [knowledge-architect](https://crates.io/crates/knowledge-architect) alone, whose binary offers
the command `history` and whose page says how to install and run it.

## Documentation

- The library API: [docs.rs](https://docs.rs/knowledge-architect-history).
- The [repository README of this crate](https://github.com/teoboutin/knowledge-architect/blob/main/crates/version-control/history/README.md).
- The project: [the repository](https://github.com/teoboutin/knowledge-architect).
