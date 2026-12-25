---
kind: question
---
# Should the checker resolve citations in files other than Markdown and Rust?

The walk reads Markdown and Rust, subject to exclusions. `klarch show` also lists the citations in
other files, such as a CI workflow or a `Cargo.toml`, so whoever changes an entry can find them. `check`
does not resolve them. A rename can leave one pointing nowhere without a finding, and `show` with the old citation then says only that it
“resolves to nothing”. Whether to read another language is for the owner to decide.

## What it would take

The Rust grammar tells us which parts of a source file are prose. Each further language, such as JavaScript, HTML or a
shader language, needs a way to find its comments, and the manifest a way to say which of those files are read.

`show` does without a grammar. It takes any word that has the form of a citation, in a string as in a
comment. That is enough to show someone a place. A finding would need more care, since a
string can hold an example or a placeholder on purpose.

Projects focused on Rust, per `goal@rust-projects`, have such files too.

## What we met

- A prompt in a JavaScript workflow named a section which no longer existed. It named it in words, so reading citations would not
  have helped.
- A workflow script that we shipped held a `path` citation although a rule forbade it, in November 2026. Two reviewers found it.
- In December 2026 reviewers resolved each design citation in the four files under `path@knowledge-architect@.github/workflows/` by hand with
  `show`, in three separate reviews.
- A comment in a release workflow here cited a file through the project root although agent-config owns it. A lookup can open the file all the
  same, while a checked citation needs the narrower anchor. Finding a possible use, validating the citation and judging whether the
  comment is still true are three questions.

If the owner prefers to stay with Markdown and Rust, record the limit in `register@model@design`.
