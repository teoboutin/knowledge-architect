---
kind: question
---
# Should the checker resolve citations in files other than Markdown and Rust?

The walk reads Markdown and Rust, subject to exclusions. `klarch show` also lists the citations in
other files, such as a CI workflow or a `Cargo.toml`, so whoever changes an entry can find them. `check`
does not resolve them. A rename can leave one pointing nowhere without a finding. Whether to
read another language is for the owner to decide.

## Context

`LIVE_SUFFIXES` in `path@model@src/walk.rs` lists the suffixes the walk reads, `md` and `rs`. The
Rust grammar is what tells the reader which byte ranges of a source file are prose. Each further
language a target project holds files in, such as the JavaScript of a web target, its HTML, or a
shader language, would need a way to find its comments, and a way for the
manifest to say which of those files are read. Nothing about the shape is decided.

The lookup does without a grammar. It takes any word that has the form of a citation, in a string as in a
comment. That is enough to show someone a place. A finding would need more care, since a
string can hold an example or a placeholder on purpose.

What we met:

- A fifth pass of the agentic-workflow audit found a prompt in a JavaScript workflow that named a section
  which no longer existed. It named it in words, so reading citations would not have helped.
- A shipped workflow script held a `path` citation although a rule forbade it, on the branch that built the
  record search's saved workflow, 2026-11-16. Two reviewers found it.
- On the branches on the dev profile and CI, built from main at `v0.11.0`, reviewers resolved each
  design citation in the four workflow files under
  `path@knowledge-architect@.github/workflows/` by hand with `show`, in three separate reviews (C5 of
  2026-12-02-knowledge-architect-dev-profile-and-ci-klarch-workflow).

## Why it matters

Even projects focused on Rust under `goal@rust-projects` use other
languages and configuration files. A release workflow comment here used the project
root for a path owned by agent-config. A lookup could open the file
even though a checked citation would need the narrower anchor.
Distinguish finding a possible use from validating the citation and
from judging whether the comment is still accurate.

## Possible resolution

The walk reads the comments of at least one further language, chosen by the manifest, with a test
over a mock project in that language in which a dangling reference in a comment is reported. Or
the owner rules that the checker stays limited to Markdown and Rust, and the limit is recorded in `register@model@design`.
