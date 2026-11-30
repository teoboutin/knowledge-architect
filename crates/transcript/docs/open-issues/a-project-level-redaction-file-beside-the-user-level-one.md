---
kind: deferred
---
# A project-level redaction file beside the user-level `redact.toml`, if a term of one project costs over-redaction elsewhere

## Summary

`klarch transcript show --redact` reads the owner's terms from one user-level file, so a term that
matters to one project is replaced in the transcripts of every project of the machine. A
project-level file beside it was left for later, once that over-redaction costs something real.

## Details

### What

`design@transcript@user-level-redaction-file` places `redact.toml` at the user level, and
`rejected@transcript@ignored-project-file-holds-the-terms` rules out an ignored project-level file as
the only home of the terms, since an ignored file does not reach a new worktree; that entry says a
project-level file beside the user-level one is not weighed. The work, if its trigger comes: decide
whether a project-level file adds terms to the user-level ones, where it sits so that a session in a
linked worktree reads it, and whether git ignores it.

### Why it matters

A term the owner lists for one project, such as the name of another project's directory, is also
written `<redacted>` in the committed transcripts of every other project, where it may be a word of
the owner's discussion. While no such case is reported, the user-level file alone serves
`goal@tasks-a-tool-does-better-are-the-tool-s` at the lower cost of one file.

### Trigger

A term of `redact.toml` replaced in a committed transcript of a project it does not concern, where
the replacement lost a word the discussion needed, reported by the owner or in a retrospective file.
