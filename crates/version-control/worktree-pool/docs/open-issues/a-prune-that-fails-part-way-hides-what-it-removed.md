---
kind: defect
---
# A prune or a release that fails part way does not say what it already did

`worktree prune` removes the slots first and then the scratch directories. If one of these cannot be removed, it prints only that
error and exits 2. The slots it removed and those it skipped are not named, and what it removed cannot be brought back.
`worktree release` can also stop after it has ended some of the leases, if a lease cannot be removed or a file of the
pool cannot be written.

A reviewer saw it with `prune` on 25 December 2026, with a read-only directory inside an old scratch directory. For `release` we know it
from the code alone. `worktree list` shows what is left in both cases.

## Leads

- Return what was done beside the error, as `take` does with its warnings, per
  `design@knowledge-architect@a-typed-command-returns-its-outcome`.
- `prune` could go on after a scratch directory it cannot remove, as it does after such a slot.
