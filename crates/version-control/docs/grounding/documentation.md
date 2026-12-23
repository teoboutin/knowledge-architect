# What Git's documentation says

We read the documentation shipped with Debian's Git 2.53.0. A path under
usr/share/doc below is on the machine where we read it.

## What Git documents about validating commit objects `subject:object-validation`

### `hash-object` and a malformed commit

It grounds `check_message` of `path@git@src/rewrite.rs`, which refuses a message holding a NUL byte
before any object is written, per `design@git@a-message-holding-a-nul-is-refused-before-any-write`.

- **The release notes of 2.40.0**, `path@elsewhere@usr/share/doc/git/RelNotes/2.40.0.adoc` on that
  machine, say "git hash-object" "now checks that the resulting object is well formed with the same
  code as "git fsck"", and do not name the NUL byte. That a git below 2.40 writes such a message is
  inferred from that note, and was not measured.

## When explicit merge bases and replay became available `subject:merge-availability`

### `merge-tree --merge-base` and `git replay`

It grounds `design@git@merge-replay-needs-git-2-40` and `design@git@replay-and-fold-answer-one-commit-at-a-time`.

- **The release notes of 2.40.0**, line 6 of `path@elsewhere@usr/share/doc/git/RelNotes/2.40.0.adoc`
  on that machine: ""merge-tree" learns a new `--merge-base` option."
- **The release notes of 2.44.0**, lines 19 and 20 of
  `path@elsewhere@usr/share/doc/git/RelNotes/2.44.0.adoc` on that machine: "Introduce "git replay",
  a tool meant on the server side without working tree to recreate a history."

## When reading status can change the index `subject:status-writes`

### `git status` and `--no-optional-locks`

It grounds `worktree_clean` of `path@git@src/repository.rs`, which asks whether the worktree is
clean and writes nothing.

- **The section "BACKGROUND REFRESH" of git-status(1)** on that machine: "By default, git status
  will automatically refresh the index, updating the cached stat information from the working tree
  and writing out the result", and scripts "should consider using git --no-optional-locks status".

## How to distinguish index flags `subject:monitor-flags`

### `ls-files -v` and the fsmonitor mark

It grounds the tag parse of `hidden_index_entries` of `path@git@src/repository.rs`, through
`tagged_entries` of `path@git@src/snapshot.rs`, which reads a lower-case tag as an entry marked
assume-unchanged, and `design@gates@the-clean-gate`, which fails on each such entry.

- **The manual of `git ls-files`**, `man git-ls-files` on that machine, option `-v`: "Similar to
  -t, but use lowercase letters for files that are marked as assume unchanged"; option `-f`:
  "Similar to -t, but use lowercase letters for files that are marked as fsmonitor valid". So the
  fsmonitor mark changes a tag's case only under `-f`, which `hidden_index_entries` does not pass,
  and under `-v` a lower-case tag is the assume-unchanged mark alone.

## When rebase honours autosquash `subject:automatic-squash`

### `git rebase --autosquash` without `-i`

It grounds the second of the four points of `design@history@fold-and-rebase-are-modes`.

- **The release notes of 2.44.0**, line 16 of
  `path@elsewhere@usr/share/doc/git/RelNotes/2.44.0.adoc` on that machine: ""git rebase
  --autosquash" is now enabled for non-interactive rebase, but it is still incompatible with the
  apply backend." That a git before 2.44 folds nothing and exits 0 when `-i` is left out is
  inferred from that note, and was not measured, since the machine runs git 2.53.
