---
kind: opportunity
---
# Two paths to the same plan file receive different repair advice

Suppose the README of a plan named p-one needs to direct readers to
notes.md beside it. In `path@model@src/resolver.rs` the repair depends
on where the author started the path. Both paths are refused. Only
one diagnostic suggests the relative link the reader could follow.

## What the resolver knows

- Starting at the plan's own anchor gives `AtPlan`. For an ordinary
  path to a neighbouring file, the repair can give the exact link.
- Starting at the shared plans anchor and including the plan directory
  gives `PlanDocumentByPath`. The repair names the plan. Someone already
  in that plan still has to discover how to reach the particular file.

## Reproduction

A searcher noticed the difference under the earlier layout. We reproduced
it with the current checker. In a plan named p-one with notes.md beside
its README, add two backticked spans to an authored Markdown document
at the same level. Replace the placeholders with the actual plan name.

- `path@<plan>@notes.md` suggests the relative link as well as a citation.
- `path@plans@<plan>/notes.md` suggests only the plan citation.

Run the project check. The trial here used the working plan and its
recording document. How often contributors try the second form remains
unknown.

## Lead

Could the second diagnostic offer the same link when the author
and destination belong to the same existing plan? See
`design@check@finding-names-the-repair` and
`design@check@links-are-navigation-rows`. Keep the distinction between
recognising a path as belonging to a plan and establishing that the
plan still exists. The resolver can recognise even a deleted plan's
path. One possibility is to pass the plan directory and target into the
diagnostic when available and reuse the link calculation from `AtPlan`.
Try it from the README, a nested document and a different plan.
A suggested link to a missing file would leave a dangling link.
