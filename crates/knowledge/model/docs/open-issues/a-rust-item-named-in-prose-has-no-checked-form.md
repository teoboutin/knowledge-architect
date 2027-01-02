---
kind: opportunity
---
# A Rust item named in prose has no checked form

Designs, guides and comments name Rust modules, types and functions in plain backticks. To the checker that is text. When the
item moves or gets another name, `check` still passes, and nothing lists the places to repair. A `path` citation of a file would
fail. This strains `goal@discover-and-use-project-knowledge`.

`design@model@rust-names-count-only-where-declared` collects the name of a Rust item where it is declared, for extensions. It resolves
no module path.

## What we met

- **A crate split in two, November 2026.** The plan had a step to search for module paths such as `check::tree`. Two reviewers found
  one that the search had missed, because it was wrapped over a line break in a comment. The rewrite also produced three names that
  no crate publishes, and only one reviewer noticed.
- **A module split in a project that uses our tools, November 2026.** Its file stayed as the parent, so “`X` in `path@<one>@src/old.rs`” still resolved while
  `X` had moved to a child. The session corrected 84 rows of one record. It used a script that listed each line naming an
  old file within two lines of a moved item.

## Leads

- A kind of citation that names an item by its component and its path, resolved against the Rust files we already parse.
- A convention to cite the file instead, which needs no new kind. It would not have caught the three wrong names, since a file path does not
  say what a crate publishes. It misses the second case too, where the file stays.
- The proposal from the same project: in a table column that the project declares, check that each item named beside a `path` citation occurs in
  that file. A shape that one project declares is a check of its own, per `design@check@extensions-compiled-into-the-binary`. Names would
  go through the one table of `design@model@one-entity-table`.

We may also find that none of these is worth its cost.
