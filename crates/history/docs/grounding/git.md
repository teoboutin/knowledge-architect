# What git's documentation says, read for the history crate

Findings read in the documentation git ships, on a machine with `git version 2.53.0`, the Debian
package. What git does there, measured, is in the design head each measurement serves, with the
command that takes it again, in `register@history@design`.

## When rebase honours autosquash `subject:automatic-squash`

### `git rebase --autosquash` without `-i`

It grounds the second of the four points of `design@history@fold-and-rebase-are-modes`.

- **The release notes of 2.44.0**, line 16 of
  `path@elsewhere@usr/share/doc/git/RelNotes/2.44.0.adoc` on that machine: ""git rebase
  --autosquash" is now enabled for non-interactive rebase, but it is still incompatible with the
  apply backend." That a git before 2.44 folds nothing and exits 0 when `-i` is left out is
  inferred from that note, and was not measured, since the machine runs git 2.53.
