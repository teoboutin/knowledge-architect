---
kind: opportunity
---
# No release procedure is shipped to a consuming project

A project that adopts our changelog format gets the checks for it and then writes its release procedure by hand. Ours is
`path@agent-config@release.md` with `path@knowledge-architect@.github/workflows/release.yml`, and neither is shipped. On 26 November 2026 the owner said they
expect "to also start publishing the generic parts of our release procedure to go with that, but later". No other project needed it then. They
expected that some would within weeks or months.

## What exists already

- The changelog of each crate and the assembled file, per `design@model@changelog-entry-categories` and
  `design@model@assembled-changelog-layout`.
- A check that a version fits its entries, per `design@check@changelog-bump-check`.
- `cargo x release-checks`, for the comparisons that need no judgement, per `design@xtask@release-checks-that-need-no-reader`.
- `cargo-reader`, for the facts about packages.
- Our own procedure, from choosing the version to a publication that fails half way.

## What to decide

Which steps are generic? How versions are numbered and where they are published stays with each project, as the owner said when they opened the subject on 1
November 2026. A generic step still needs to know what the project promises to its users, since the changelog is written for them.

One candidate is moving the entries of `Next release` under the new version. Every project with our changelog format has to do it, and we still do it by hand
for each crate. A command could do it.

A list of crates kept by hand is a trap worth teaching. Here four sessions met one that had drifted, before a test compared it with the workspace.
