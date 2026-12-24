---
kind: defect
---
# A project in a directory whose name is not UTF-8 cannot use some commands

`worktree_prefix` of `path@git@src/repository.rs` rejects a non-UTF-8
prefix. A checkout can hold a project under such a directory on Linux.
The callers cannot use that prefix even when they compare paths as bytes.

## Context

In the Linux test
`a_worktree_prefix_is_the_path_from_the_top`, create a directory with
bytes 0x70 and 0xff under the Git root and pass it to the helper. It
returns an error. On the macOS runner the create itself returned EILSEQ,
so only that filename case runs on Linux.

The clean gate in `path@gates@src/clean.rs` propagates a failure to
obtain the prefix. Look at the worktree pool and the generated
files command as well when changing the return type. Full consumer behaviour for such projects remains untested.

## Why it matters

Every rewrite that changes files exits 2 in such a project. `design@git@a-path-is-bytes`
says that a path is kept as Git's bytes.

## Possible resolution

`worktree_prefix` returns the prefix as bytes, its callers adapted, with a test of a directory whose
name is `\xff` below a worktree's top, on Linux, per `design@knowledge-architect@platform-skips`.
