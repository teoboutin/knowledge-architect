---
kind: task
---
# Help people explore project knowledge and publish documentation

A record is too large to read in full, and a person has only a text editor and `klarch show` to find their way. Readers outside the project have nothing. These are
`goal@human-exploration` and `goal@publish-documentation`.

## What the owner has in mind

On 17 December 2026 the owner replaced the earlier idea of a linked site. They described a read-only viewer that loads the project model. A person would search by keyword or
slug, follow a citation with a click, read the code from there, see previews and explore the graph of citations. Built for the web, it could be published as a static
page with the model inside.

It should also serve documentation for users. The owner plans scientific projects, where users need to know what is implemented, and that text is not shaped like a
record for developers. They added "Absolutely not something to design now".
A day later they named "a first version of the documentation exploration tool for humans" as a good task for a design session. So the earlier words seem to hold for the documentation for users and not for the viewer.

An earlier lead was to rewrite citations into links and build the result with a tool such as mdbook.

## What to settle

- Does the model resolve enough without the checker? `broken_citations` in Model gives the citations that name nothing, per `design@knowledge@validity-for-exploration`.
- Which documents and source files does a project publish? A path under an ignore rule can resolve although the file is absent, per
  `design@model@ignored-targets-are-not-asserted`.
- Old plans cite things that are gone. Show what was there then, or leave them out.
- Changelogs hold no citations, per `design@knowledge-architect@changelog-section-fixed-at-release`. The owner would find links there convenient. A citation in a
  released section would break at the next rename.
