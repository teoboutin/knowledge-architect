---
kind: defect
---
# `worktree_prefix` decodes git's bytes, so a directory whose name is no UTF-8 loses its prefix

## Summary

`worktree_prefix` of `path@git@src/repository.rs` reads `git rev-parse --show-prefix` and decodes
its bytes lossily into a `String`. A project whose directory below the worktree's top holds a byte
no UTF-8 decoding accepts gets a prefix that matches no path git lists, so the gates' clean gate
never prints its rule for the run's own logs there.

## Details

### What

Found by reading, by the code-claims reviewer of the review before the merge of the gates' merge
mode; not reproduced by a run (`not established`). The clean gate's verdict is unaffected: it fails
on any listed path whatever the prefix; only the hint that names the rule to add for `target/` is
lost, in `tree_verdict` of `path@gates@src/clean.rs`, which compares the prefix with each listed
path as bytes. The pool of worktrees calls the same function; whether a decoded prefix changes what
it does is not established.

### Why it matters

It strains `design@git@a-path-is-bytes`, under which a path git prints is read as its bytes.

### What would close it

`worktree_prefix` returns the prefix as bytes, its callers adapted, with a test of a directory whose
name is `\xff` below a worktree's top, on Linux, per `design@knowledge-architect@platform-skips`.
