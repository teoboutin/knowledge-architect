---
kind: defect
---
# New issue dates depend on unrelated history

A contributor cannot reliably distinguish a new issue from unavailable
history in the issue list. The generic paths this issue also described are
resolved by `design@query@show-a-path-of-every-component`.

## Issue dates

Commit the initial project without issues. Stage the first issue and
run `klarch issues`. Its last change appeared as `-`. Commit that issue
and stage another. The second new issue appeared as `uncommitted`.

The distinction in `path@query@src/rows.rs` depends on whether the
whole map of dates is empty. The query in `path@git@src/history.rs`
is restricted to issue directories. No history there, no repository
history and failure to launch Git can all produce an empty map. Decide
which distinctions the column should promise before changing the lookup.

## Other cases from the original report

- Both commands rejected an explicit current-directory segment in
  the trial. The earlier disagreement did not reproduce.
- After staging removal of the design directory, `anchors` reported
  a missing home and exited 1. Showing the declared design register
  described the absent home and exited 0. Both identified the absence.
  Decide whether displaying a declaration should succeed in this case
  before treating different exit codes as a defect.
- The old section and skill examples concern retired instruction
  references. They supply no current reproduction.
- `show` answers that no anchor is named `elsewhere` for a path citation
  the checker accepts under that word. Nothing in the tree can be printed for
  it. Consider listing the passages that cite it.
