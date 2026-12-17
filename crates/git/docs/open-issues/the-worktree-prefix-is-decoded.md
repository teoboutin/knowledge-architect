---
kind: defect
---
# `worktree_prefix` decodes git's bytes, so a directory whose name is no UTF-8 loses its prefix

## Summary

`worktree_prefix` of `path@git@src/repository.rs` rejects a non-UTF-8
prefix. A checkout can hold a project under such a directory on Linux.
The callers cannot use that prefix even when they compare paths as bytes.

## Details

### What

In the Linux test
`a_worktree_prefix_is_the_path_from_the_top`, create a directory with
bytes 0x70 and 0xff under the Git root and pass it to the helper. It
returns an error. On the macOS runner the create itself returned EILSEQ,
so only that filename case runs on Linux.

The clean gate in `path@gates@src/clean.rs` propagates a failure to
obtain the prefix. Inspect the worktree pool, Work store, generated
files command and review snapshot callers as well when changing the
return type. Full consumer behaviour for such projects remains untested.

### Why it matters

It strains `design@git@a-path-is-bytes`, under which a path git prints is read as its bytes.

### What would close it

`worktree_prefix` returns the prefix as bytes, its callers adapted, with a test of a directory whose
name is `\xff` below a worktree's top, on Linux, per `design@knowledge-architect@platform-skips`.
