---
kind: opportunity
---
# Two paths to the same file of a working document receive different repair advice

Suppose the README of a working document named p-one needs to direct readers to
notes.md beside it. In `path@model@src/resolver.rs` the repair depends
on where the author started the path. Both paths are refused. Only
one diagnostic suggests the relative link the reader could follow.

## What the resolver knows

- Starting at the document's own anchor gives `AtDocument`. For an ordinary
  path to a neighbouring file, the repair can give the exact link.
- Starting at the project and writing the path through docs/work/
  gives `DocumentByPath`. The repair names the working document. Someone already
  in it still has to discover how to reach the particular file.

## Reproduction

A searcher noticed the difference under the earlier layout. We reproduced
it with the current checker. In a working document named p-one with notes.md beside
its README, add two backticked spans to an authored Markdown document
at the same level. Replace the placeholders with the actual names.

- `path@<id>@notes.md` suggests the relative link as well as a citation.
- `path@<project>@docs/work/<id>/notes.md` suggests only the citation of the
  whole document.

Run the project check. An earlier trial used the working plan of the time and its
recording document. How often contributors try the second form remains
unknown.

## Lead

Could the second diagnostic offer the same link when the author
and destination belong to the same existing document? See
`design@check@finding-names-the-repair` and
`design@check@links-are-navigation-rows`. Keep the distinction between
recognising a path as belonging to a working document and establishing that
it still exists. The resolver can recognise even the path of a deleted one.
One possibility is to pass the directory and target into the
diagnostic when available and reuse the link calculation from `AtDocument`.
Try it from the README, a nested document and a different working document.
A suggested link to a missing file would leave a dangling link.
