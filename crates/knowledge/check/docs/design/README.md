# Checker design

For why a property warrants mechanical enforcement,
see `register@knowledge@design`.

This register covers questions specific to the checker, including how
the parts of a check divide responsibility. Look beside a choice for
the alternatives that explain it and what would reopen it. The module
documentation under `path@check@src/` gives further context for the
implementation.

## Where to start

- `design-area@check@run-model` — The model, the phases and the findings: how a run is built from the manifest and a model, and which rules over documents it enforces; how its findings are classified by phase is `register@knowledge-architect@design`'s
- `design-area@check@extensions-and-api` — Extensions and the library API: how an extension plugs into the checker, and the crate's public surface and command line
- `design-area@check@git-and-the-walk` — Git and the walk: the staged tree a run reads, and how `check` differs from `commits`
- `design-area@check@registers` — Registers and their homes: which registers exist, how each shape of home holds its entries, and the built-in registers' own rules
- `design-area@check@plan-documents` — What the plan listing and references need from each document
- `design-area@check@generated-files-and-fixes` — Generated files and fixes: the generated files, the commands that write them, and what `check --fix` repairs
- `design-area@check@entities-and-headings` — Entities, ids and headings: which goals a goals home may cite, and what a check says of a citation's direction
- `design-area@check@reference-lints` — Reference spans and their lints: the lints on reference shapes and on an id written outside its reference
- `design-area@check@paths-and-links` — Paths, homes and links: the anchor a path names, and markdown links
- `design-area@check@prose` — What is prose: the checker's own directories, and how its version is pinned
- `design-area@check@commit-messages` — Commit messages: a commit message judged as a document, against its commit's tree
- `design-area@check@agent-configuration` — The agent configuration: the shared introduction, declared command, private files and historical snapshots
- `design-area@check@changelogs` — The changelog checks: when the changelog checks run, the bump and `include` checks, and a crate's preamble
