---
kind: todo
---
# A reviewer's second attempt files the findings of its first again as new concerns

## Summary

Each attempt of an assignment raises all its findings as concerns. A second attempt rewords those it keeps, so one
finding becomes two open concerns.

## Details

### What

In one merge review on 2026-12-17 the decision-record reviewer raised 11 concerns, and 18 in its second
attempt. At least nine of the second set restate one of the first, such as the missing decision line for
the split error message. In the driver, `path@orchestration@src/review/drive.rs` skips a finding only when the
whole record, its reason and its source, is equal. The source is the new report, so a kept finding never
is.

Two later answers asked the reviewers to report a finding again only where the new evidence changed it,
and they did, marking what each replaced. `design@orchestration@verification-pass` keeps the
findings of a report with gaps even when the next reader finds none, so dropping the first set is no
answer.

### Why it matters

The main session judges one defect twice, and the count of open concerns overstates what a pass found.

### What would close it

The brief of a repeated attempt gives the findings already filed and asks for new or changed ones, with the
number each replaces, or the collection links the two. With a test of a second attempt that keeps one
finding and adds one.
