---
kind: observation
---
# A row of `[walk]` may keep out a file the model requires, and diagnostics differ

A project can name in `skip-files`, `skip-dirs` or `exclude` a file that the model is built from. Some rows are refused, some lead
to a finding about something else, and some pass. Nobody can state the rule from what they see. What an excluded file defines
is missing from the model, and so from every conclusion drawn from it, against `principle@answers-show-their-limits`.

Tried in December 2026 on a new project with the handbook, with a row for one file at a time:

| Excluded file | What `check` reports |
| --- | --- |
| docs/goals.md | A finding in phase 2 that names the row |
| docs/design/README.md, docs/grounding/README.md | “invalid subject register”, which does not name the row |
| An area of the design | The map lists something that “is not an immediate child”. The row is not named. |
| An issue or a working document that is cited | The citation leads nowhere. The row is not named. |
| An issue or a working document that nobody cites | Nothing |
| A source of the handbook | “cannot assemble the handbook”, which says that the file “is excluded or unreadable” |
| README.md of the project or of a component, docs/open-issues/README.md | Nothing |
| docs/principles.md, docs/assumptions.md, AGENTS.md, knowledge-architect.toml, the README.md of the handbook | Nothing |

The files in the last row lose nothing. The first ones are generated and still compared with their sources, as `design@check@handbook-must-match-its-sources-and-the-running-tool` says
for AGENTS.md. The walk never reads the manifest. A row can name it to keep a linked manifest, as in
`issue@check@a-linked-manifest-splits-the-readers`.

## What is to be decided

- Which files the model requires. `design@model@components-carry-the-same-documents` lists those of a component. Leaving a README.md out
  only means that its citations are not checked, and the row shows it.
- Whether a row that keeps out such a file is refused. We proposed that. It would be a stricter check, so the changelog has to tell projects what to change.
- Where. A wrong declaration is a finding of phase 1 and leaves the configuration, per `design@model@a-wrong-declaration-is-a-finding`. We
  do not know whether phase 1 can decide this from the manifest alone, or needs the listing of files.

A test needs a mock project for each kind of file.
