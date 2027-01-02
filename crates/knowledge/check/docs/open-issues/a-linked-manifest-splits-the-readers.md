---
kind: defect
---
# A manifest held as a symbolic link passes `check` and is refused by `check --staged` and `commits`; the owner is inclined to refuse every symbolic link, early and with no row to silence it

Suppose knowledge-architect.toml at the root is a symbolic link to a manifest elsewhere in the project, and `[walk] skip-files` names it, as the
finding on a symbolic link offers. The commands then disagree.

| Command | What it does |
| --- | --- |
| `check` | Opens the manifest through the filesystem before the walk, follows the link and passes |
| `check --staged` and `commits` | Read Git's record, where the entry is a link, and refuse the tree. The message rightly says to replace the link with the file. |
| `check --fix` | Finds no manifest file in the index and skips its comparison with the staged tree, without a word |

A project can therefore pass `check` on every commit and have `commits` refuse the branch. The silence of `check --fix` lets through
the commit that `design@check@fix-refuses-to-spoil-a-partial-commit` guards against, which holds generated files of the wrong tree.

We tried `check`, `check --staged` and `check --fix` on 25 December 2026, in a project made by `klarch init --docs-only`. For the last one, stage an edit of
.knowledge-architect/handbook-src/project.md, make another without staging it and run `check --fix`. It writes AGENTS.md and passes. With an ordinary
manifest it refuses and names AGENTS.md.

`design@model@symbolic-links-and-submodules-are-not-read` has the reason why other links do not split the readers, and says that the manifest is the exception. That a row can
keep the manifest out of the walk at all is `issue@model@the-walk-may-exclude-a-file-the-model-requires`.

## Refuse every symbolic link

The owner proposed this in November 2026, to be confirmed in a discussion when the work starts. Every symbolic link in the project is
refused, before or at the walk, and no `skip-files` or `exclude` row silences one. They gave two grounds. A project has
little reason to hold a symbolic link, and they want their own projects to build on Windows in every case. See
`design@knowledge-architect@platforms-served`.

- **It reverses a choice.** `design@model@symbolic-links-and-submodules-are-not-read` lets a project keep a link deliberately. A submodule is outside the proposal,
  so its `exclude` row stays.
- **It costs adopters something.** Every project would be asked to do it. One that keeps AGENTS.md or CLAUDE.md as a link to the other must replace it with a file,
  against `goal@accessible-adoption`. A stricter check also needs a Migration entry.
- **It should hold everywhere.** Try `check`, `check --staged`, `check --fix` and `commits` with a linked manifest and with a link that a row names.
  Each should refuse with one repair. The present messages for a linked manifest and for a link at a generated path can then go.

A test once compared `check` with `check --staged` over a Cargo.toml held as a link. We removed it in December 2026, since the
answer it protected was hardly what such a project wants. The refusal would settle that case as well.
