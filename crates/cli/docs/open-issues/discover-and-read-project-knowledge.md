---
kind: question
---
# How should contributors discover and read project knowledge from the CLI?

A contributor looking for an issue, a component or a design subject must
first know which command offers that inventory. Asking to show a reference
can give the whole text or just an inventory, depending on its kind.
Adding a command for each new view makes the top-level help harder to scan.

The owner raised this on 20 December 2026. "I think we have accumulated two many direct subcommands of klarch", which
makes the help hard to navigate. They added that a redesign "might be out of scope today". It was put off, not rejected.

## Lead

The owner thought of two commands that take much the same arguments, and of moving `anchors` and `issues` below them.

- `klarch list` helps a reader discover what exists. Give compact titles,
  usable identities and provenance. See
  `issue@query@the-issue-listing-exceeds-one-tool-result` for the effect
  of column padding even before delivering any bodies.
- `klarch show` gives the complete selected text, provenance and relevant
  applications. A reader should be able to take an identity straight from
  a listing and ask to read it.

Try ordinary checked citations where the reader already has one. Compare
named selectors and subcommands for questions a citation cannot express.
Test the distinction on a whole area, one subject and its warnings.
A warning may help someone discover a subject worth reading. An alternative
usually needs the problem and surrounding argument to make sense.

## What might be consolidated

Try discovering components and register homes through the same interface
as issue discovery. Preserve useful restrictions by component, kind, group
and search text when evaluating replacements for `anchors` and `issues`.
Check whether contributors still need `id` to
distinguish an invalid spelling, an available identifier and an identifier
used in several places. A search returning no rows cannot alone answer
that question. Revisit help, handbook directions and other callers together.
