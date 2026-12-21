---
kind: defect
---
# Generic path references disappear from lookup and new issue dates depend on unrelated history

A reader following a citation accepted by the checker can miss the
document that used it. Separately, a contributor cannot reliably
distinguish a new issue from unavailable history in the issue list.

## Generic paths

In a fresh documentation project named trial, put the generic path
reference to README.md in that file and stage it. The checker accepted
one reference. Asking `show` for the generic reference reported that
no anchor was named `*`. Asking for the concrete root path printed
the file and “referenced by nothing”. See
`design@model@generic-anchor-names-every-component-copy` for the
intended meaning. The path branch in `path@query@src/show.rs` looks
up a single named anchor.

Consider separately what to display for several possible targets
and which incoming uses to report for each concrete target. A reader
checking the impact of moving one file needs the latter even when
the generic reference would still resolve elsewhere.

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
