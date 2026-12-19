# Rewrite and inspect Git history

The history crate ports branch queries and rewrites from the tcfd tool.
The first two slices delivered `list-large-paths`, `reword`, `backups`,
`move-commits` and `squash-scattered`. Start with the command dispatcher in
`path@history@src/lib.rs`. The latter two commands demonstrate tree-changing
rewrites. Inspect `path@history@src/replay.rs` for replay and the TreeFixer
hook for regenerating files on each new tree. Reuse the branch checks and
commit handling in `path@history@src/rewrite.rs` where applicable.

## Remaining work

- Split commits into groups of paths while preserving the tip tree and
  the attribution of each change.
- Remove paths added and subsequently deleted within the range without
  changing any surviving path.

Both operations need a preview that leaves refs untouched. Identify commits
that would become empty and refuse application while any remain. Check the
earlier assumptions against the current commands and methodology before
implementation.

See the [remaining work and checks](material/previous/path-rewrites/README.md)
and [original design and rationale](material/previous/README.md).
