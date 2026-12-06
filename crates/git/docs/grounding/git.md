# What git's documentation says, read for the `git` crate

Findings read in the documentation git ships, on a machine with `git version 2.53.0`, the Debian
package. What git does there, measured, is in the design head each measurement serves, with the
script that takes it again, in `register@git@design`.

## `hash-object` and a malformed commit

It grounds `check_message` of `path@git@src/rewrite.rs`, which refuses a message holding a NUL byte
before any object is written, per `design@git@a-message-holding-a-nul-is-refused-before-any-write`.

- **The release notes of 2.40.0**, `path@elsewhere@usr/share/doc/git/RelNotes/2.40.0.adoc` on that
  machine, say "git hash-object" "now checks that the resulting object is well formed with the same
  code as "git fsck"", and do not name the NUL byte. That a git below 2.40 writes such a message is
  inferred from that note, and was not measured.
