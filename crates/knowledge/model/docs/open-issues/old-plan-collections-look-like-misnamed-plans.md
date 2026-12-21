---
kind: defect
---
# The plan name repair can collapse an old collection into one plan

During an upgrade trial from v0.12.0 the checker treated the milestones
and specs directories under docs/plans as individual plans and recommended
renaming each directory. A project may have several plans inside one of
these directories. Following that advice loses the distinction between them.

Before release compare `path@model@src/tree/finding.rs` with the manual
plan migration in `path@cli@CHANGELOG.md`. Direct readers of old layouts
to the migration for each continuing plan. No automatic conversion is needed.
