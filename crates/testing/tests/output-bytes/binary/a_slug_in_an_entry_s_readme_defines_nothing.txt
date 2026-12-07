=== run 1: index
--- exit 0
--- stdout
docs/open-issues/index.md                already current
docs/plans/milestones/index.md           already current
docs/plans/specs/index.md                already current
game-design/index.md                     rewritten

--- stderr

--- files
+ game-design/index.md 190 51254cb009d388e9
--- index
=== run 2: check
--- exit 1
--- stdout

phase 3: 1 finding(s); phase 4 was not judged, because their findings would be computed over a model these leave incomplete
walk: 17 file(s)
checker source: <checkout>/crates/cli, <checkout>/crates/check, <checkout>/crates/git, <checkout>/crates/cargo-reader, <checkout>/crates/model, <checkout>/crates/create, <checkout>/crates/query, <checkout>/crates/transcript, <checkout>/crates/worktree-pool, <checkout>/crates/history, 0 file(s) with string literals read as data
game-design/close-combat/README.md:6  `##parry` is written in the README of the `game-design/close-combat` directory home and defines nothing
    → a slug is defined at the end of a heading at its register's level, inside that register's home; this anchor's heading registers are game-design at level 3, in `game-design`; move it there, or delete it
FAILED: 1 finding above

--- stderr

--- files
--- index
