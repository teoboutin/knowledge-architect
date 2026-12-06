---
kind: observation
---
# A path or a revision a caller hands the git library can reach git as an option, and a directory reads as a blob

## Summary

Some functions of `path@git@src/listing.rs`, `path@git@src/history.rs` and
`path@git@src/snapshot.rs` pass a caller's path or revision to git with no `--` before it, and `blob_bytes` answers a directory with the tree object's bytes.

## Details

### What

Reproduced by the adversarial reviewer of the work that created the git Component, with git
2.53.0:

- `ignores(root, "--stdin")` answers `Ok(false)`: git reads its empty standard input and exits 1,
  whatever the ignore rules say of a path of that name;
- `commit_message(root, "--reverse")` answers `Ok` with HEAD's message;
- `rev_list(root, "--max-count=0")` is refused with git's usage, an `Err`, which is no defect;
- `blob_bytes(root, Source::Commit("HEAD"), ["d"])`, `d` a directory of the commit, answers an
  entry keyed `d` holding the tree object's raw bytes; whether `blobs` drops it as text that is not
  UTF-8 was not checked.

The checker hands these functions paths from its own listings, and two values the caller gives. The range `commits` is given: `klarch commits -- --stdin` and `klarch commits '^HEAD'` each exit 0 with `commits: no commit is in range` and `PASSED: no findings`, so a gate given such a value passes on commits it never judged. `init`'s PATH reaches `ignores`: `klarch init --name p -- --stdin` exits 2 on git's `unknown option`, a refusal. `take` of `worktree-pool` hands the revision its caller gives to `commit_of`, which reads one that starts with `-` as a revision, after `--end-of-options`, never as an option; the worktree functions it calls receive the object name `commit_of` resolved and the pool's own paths. `history` hands each commit its caller names to `reword` to `commit_of` the same way, and its base to `resolve_revision`, which refuses a revision that starts with `-` or is empty before git runs, since that revision stands before any option; every later invocation takes the resolved ids, per `design@history@a-revision-is-resolved-once`, and a name given to `backups --drop` is matched against `list_refs` before git sees it. Not established: whether any is a defect rather than an
input no caller should make; the functions state no contract on such input.

### Why it matters

The library has callers other than the checker, per `design@knowledge-architect@git-crate`, which
a malformed or hostile path or revision reaches; an answer that reads as a valid one, as the two `Ok` answers do,
gives such a caller no sign of it.

### What would close it

A ruling on the contract of each function for such input, written in its doc comment: an argument
separated by `--` where git takes one, a directory refused or skipped by `blob_bytes`; each with a
unit test.
