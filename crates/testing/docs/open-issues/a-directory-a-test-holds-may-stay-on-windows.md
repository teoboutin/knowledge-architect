---
kind: observation
---
# Do our tests leave directories behind on Windows?

Nobody has looked. Windows can refuse to delete a directory while a file in it is open, and `tempfile` says nothing when a deletion fails. So
a run that passes there does not tell.

`design@knowledge-architect@scratch-removed-by-a-guard` asks to be reconsidered if a completed run leaves a directory.

## What would settle it

List `klarch-*` in the temporary directory after the test step of one CI run on Windows. Read-only files are no cause. Git makes its objects read-only, and
Rust's removal ignores that on Windows.
