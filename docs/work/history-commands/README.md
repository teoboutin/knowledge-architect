# Rewrite and inspect Git history

The history crate ports branch queries and rewrites from the tcfd tool.
The first two slices delivered `list-large-paths`, `reword`, `backups`,
`move-commits` and `squash-scattered`. Start with the command dispatcher in
`path@history@src/lib.rs`. The latter two commands demonstrate tree-changing
rewrites. Inspect `path@history@src/replay.rs` for replay and the TreeFixer
hook for regenerating files on each new tree. Reuse the branch checks and
commit handling in `path@history@src/rewrite.rs` where applicable.

## Reference for the remaining port

Use the triocfd repository at revision
40a08434ea9a5ebc1af93627f734e6ff3dce1d34. Locate the checkout through
.knowledge-architect/local.md in the principal checkout or ask the owner.
Read the history commands, their tests and the history design note under
tools/triocfd-cli at that revision. The tests preserve cases found
through adversarial review. Account for which mechanisms and tests
you keep, adapt or drop and why. Keep the Python source in triocfd.

The owner scoped these rules to this port. If triocfd excludes a case based on a count, decide here
whether to support it or refuse it with a reason. Counts from either repository cannot tell us which Git
features other projects will use. Recheck tool behaviour locally before
relying on a measurement from triocfd. Preserve findings with their
conditions and use plausible workloads for performance comparisons.

See the [original seven rules](material/previous/README.md) for details.
Use the current handbook for workflow and recording. The handoff
update did not validate the reference implementation or its measurements.

## Remaining work

The owner starts this work themselves, in a session of its own (Q1487). Until
then, leave both commands and their design alone.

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
