---
kind: question
---
# `tree.rs` holds the layout of docs/work/ beside the check of the declared paths, two parts that change apart

In `path@model@src/tree.rs`, `work_layout`, `document_directory` and `former_work_directory` judge the working documents. `declarations` and
`citation_free` check the paths and patterns of the manifest. Either part changes without the other, and whoever reviews one change
meets both in the file. Would a module for the layout make the next change easier to understand and verify?
`design@methodology@component-cut-grounds` asks for units with one purpose.

- Keep `declarations` whole. It is one process over the declared paths, and what was added to it so far belongs to that process.
- Size is no reason here. The tests have a file of their own, and one read shows the whole of `tree.rs`.
- Four pieces of work changed this file or its tests in November and December 2026, and none made the split. One left it out because a move would have hidden
  the conversion of each finding, which it was about.

## Lead

Before the next change to these checks, trace which facts and helpers
each needs. Would a separate module for that layout clarify what
each part can assume, or make the shared inputs harder to follow?
See `design@methodology@module-split-guidelines`.
