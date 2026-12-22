---
kind: defect
---
# The checkout walk follows a link replacing a tracked regular file

In a fresh docs-only project on Linux, stage a regular file.md. Remove
the working copy and put a symbolic link at that path without staging
the replacement. Point it at a text file outside the walk containing a
citation to an undefined goal. I used a file inside the Git directory.

`klarch check` reported the missing goal at file.md, line 1. It read
the target as project text. The index still supplied the regular file
mode. Compare `design@model@links-are-no-documents` when deciding how
to detect the mismatch without changing snapshot reads.
