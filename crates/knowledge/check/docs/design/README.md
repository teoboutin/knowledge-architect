# Checker design

For why a property warrants mechanical enforcement,
see `register@knowledge@design`.

This register covers questions specific to the checker, including how
the parts of a check divide responsibility. Look beside a choice for
the alternatives that explain it and what would reopen it. The module
documentation under `path@check@src/` gives further context for the
implementation.

## Where to start

- `design-area@check@run-model` — Which checks apply and what a pass can establish
- `design-area@check@run-phases` — When to stop, which output to withhold and how to order the findings
- `design-area@check@extensions-and-api` — Extensions and the library API: how an extension plugs into the checker, and the crate's public surface and command line
- `design-area@check@git-and-the-walk` — Git and the walk: the staged tree a run reads, and how `check` differs from `commits`
- `design-area@check@registers` — Checks specific to issues, headings, declarations and older layouts
- `design-area@check@plan-documents` — What the plan listing and references need from each document
- `design-area@check@generated-files-and-fixes` — Which files a repair may replace or remove and which edition to compare
- `design-area@check@entities-and-headings` — Which directions of citation to restrict and why
- `design-area@check@reference-lints` — How to detect a missed citation without treating every mention as a link
- `design-area@check@paths-and-links` — Paths, homes and links: the anchor a path names, and markdown links
- `design-area@check@prose` — Which sources describe the checker itself and how a run verifies its version
- `design-area@check@commit-messages` — Commit messages: a commit message judged as a document, against its commit's tree
- `design-area@check@agent-configuration` — The agent configuration: the shared introduction, declared command, private files and historical snapshots
- `design-area@check@changelogs` — The changelog checks: when the changelog checks run, the bump and `include` checks, and a crate's preamble
