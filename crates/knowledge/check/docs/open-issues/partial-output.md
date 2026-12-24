---
kind: defect
---
# An interrupted write can damage the first output without recording a change

By inspection of `path@check@src/commands/apply.rs`, working tree writes
outside the handbook and AGENTS.md use a direct write. If opening the
file succeeds and writing fails, the old bytes can already be lost.
The file enters the list of completed changes only on success. A first
failure can therefore return 2 with that list empty.

If a generated collection loses its opening notice, the next run
can refuse to overwrite what now looks like handwritten text. Test
a failure after truncation and the path back to a complete file.
The handbook's replacement via a temporary file offers a comparison.

We tried that replacement for every file on 24 December 2026. The old file then survives a full disk. We did not keep it, since a replaced file
loses its permissions and nobody is known to have met the failure. Copy the permissions if you take it up. It would also settle
`issue@check@a-reading-copy-cut-short-stops-the-next-fix`.
