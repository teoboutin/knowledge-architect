---
kind: todo
---
# A refusal of `check --fix` is a string, so a caller tells its kind and its paths by text

## Summary

`CheckEnd::Refused(String)`, in `path@check@src/commands/outcome.rs`, carries a refusal of
`check --fix` as its printed text. A caller, the tests of this repository among them, tells which
refusal it is, and which files it names, only by searching that text. `CommitVerdict` had the same
shape and now carries typed causes; the refusal does not.

## Details

### What

Raised by the code-shape reviewer of the review before the merge of the branch that made a finding
an enum of kinds. `fix_then_check` in `path@check@src/commands/mod.rs` builds the refusal as a
`String` at two sites: a refusal of `apply` before any write, and a failure after some files were
written. The tests read it with `contains`: `path@testing@tests/check_outcome/generated.rs` for a
symbolic link, for the files that differ between the staged tree and the working tree and for both
repairs, `path@testing@tests/check_outcome/installed.rs` for a linked skills directory under .claude, and
`path@testing@tests/extension_api.rs` for an index path. `CheckEnd::NotJudged(String)` has the same
shape.

### Why it matters

Printed text is internal, per `design@knowledge-architect@printed-output-internal-unless-named`, so
a caller that branches on a refusal's kind depends on wording that may change in any release.
`design@knowledge-architect@a-typed-command-returns-its-outcome` asks for an outcome a caller reads
as a value.

### What would close it

An enum of the refusals of `check --fix`, each variant carrying its paths, its text built by
`render`, and the tests matching on variants rather than on fragments of text.
