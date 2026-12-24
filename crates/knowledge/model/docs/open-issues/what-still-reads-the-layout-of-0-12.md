---
kind: question
---
# Does anybody still need what reads the layout of 0.12?

Support for the old records is gone. Two things that belong to the same layout remain.

- **The reader of installed Claude files.** A project without a `handbook` can still cite the
  skills and agents that 0.12 installed. Our own old trees stop earlier, on their design files, so the reader
  only helps a project that converted its layout and kept the old installation. We know of none.
  `setup --handbook` comes before the layout in the upgrade we recommend. See `design@model@harness-kinds`.
- **Unit tests without a `handbook`.** In December 2026 about 200 tests parsed such a manifest, most of them
  on references, entities and the resolver. Some mean the old layout. Others only left the key out.

If the reader goes, find out first which tests mean that layout, and turn the others to a manifest
with the handbook.

## Old commits of our own

Commits of main between the introduction of `legacy-records` and its removal have the key in their manifest. The
current program refuses it, so `commits` cannot judge them. Build the program from such a commit to examine it.
