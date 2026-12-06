---
kind: defect
---
# A commit's message is read through `git log --format=%B`, before which `log.showSignature` prints gpg's lines, and which adds a newline and transcodes

## Summary

`commit_message` of `path@git@src/history.rs` reads a message with `git log -1 --format=%B <sha>`.
Where the user's configuration sets `log.showSignature=true`, git prints gpg's verification lines on
stdout before the message of a commit that carries a `gpgsig` header, so `klarch commits` judges
gpg's text as part of the message and `worklist` records it. Its doc comment, "exactly as it was written", is also
false where no configuration is set: `%B` appends a newline and transcodes from the commit's
`encoding` header.

## Details

### What

- The function: `commit_message(root, sha)`, `git log -1 --format=%B <sha>`, its output decoded
  lossily. Its callers: `commits` in `path@check@src/commands/history.rs`, which judges each
  message's references and its branch-SHA citations, and `worklist` in
  `path@query@src/worklist/write.rs`, which records the commit named by `--since`.
- Reproduction, measured with git 2.53.0 on 2026-12-05: in a scratch repository, write a commit
  object holding a `gpgsig` header (any armoured block) with `git hash-object -t commit -w <file>`,
  then compare `git log -1 --format=%B <commit>` with
  `git -c log.showSignature=true log -1 --format=%B <commit>`. The first prints the message; the
  second prints "gpg: no valid OpenPGP data found." and the lines after it, with gpg installed. A
  commit with no `gpgsig` header is not affected.
- The newline and the transcoding, and gpg's lines coming before the message rather than in its
  place: measured again with git 2.53.0 and gpg 2.4.8, by the scripts of
  `design@git@commits-rewritten-from-the-raw-object` and
  `design@git@git-output-read-in-a-form-no-configuration-changes`.
- Not affected: `rev-list` and `cat-file`, which print no signature; every other read of the crate.

### Why it matters

A user whose global configuration sets `log.showSignature` and who signs commits gets from
`klarch commits` the verdict on gpg's output rather than on the message: a reference in the message
goes unjudged, and a finding can be reported on gpg's text, against
`goal@documentation-stays-consistent` and `design@check@one-command-judges-messages-after-the-commit`,
which judges every message of the range. The doc comment's promise is false of every commit.

### What would close it

`commit_message` reads the message from the raw object, `git cat-file commit <sha>`, the text after
the header block's blank line, which no `log.*` configuration reaches, or pins
`-c log.showSignature=false` and states the newline; a test in `git` over a commit with a `gpgsig`
header run under `log.showSignature=true`; the doc comment made true.
