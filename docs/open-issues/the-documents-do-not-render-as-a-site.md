---
kind: task
---
# Help people explore project knowledge and publish documentation

Projects need navigation across a record too large to read in full.
They also need to reach readers outside the development environment,
including users who want to understand the software's results. We
lack tools for these purposes. A linked site is one possible delivery
for `goal@publish-documentation`.

## Approaches to investigate

The owner also suggested a read-only explorer over the project model. Consider
keyword and slug search, direct navigation to decisions and source, citation
previews and interactive graph views. A WebAssembly build with a bundled model
could publish an interactive static site. Examine developer knowledge and
user-facing explanations separately, including scientific software whose users
need to understand what is implemented. These are leads for design.

A preprocessing pass that rewrites each reference into a link to its entry, and a build of the
result, which a target project runs over its own documents and can host when it releases. The owner
reported mdbook as a lead, a design lead the goal does not name; nothing about the shape is
decided.

Distinguish local navigation from publication. Decide which documents
and source files a project wants to share and how to represent links to
private or absent targets. A path covered by ignore rules may resolve
even if the file is absent under `design@model@ignored-targets-are-not-asserted`.

## Separating presentation from resolution

A dedicated renderer could choose page layout and link destinations
without pulling a site generator into extension builds. Investigate
whether the model's resolution data suffices without the checker.
For a static build, try this repository as an example and follow the
links from the reader's point of view.

## Historical material

Plan material can preserve obsolete references. Consider showing the
targets at the time or excluding historical files from publication.

## Per-crate changelogs

Each crate's changelog is matched by a glob of the citation-free level `all` in
knowledge-architect.toml, so it holds no reference and its spans name entries in words, per
`design@knowledge-architect@changelog-section-fixed-at-release`. A rendered changelog whose spans are
links needs its references back: the glob moves to another level, or out of `[walk.citation-free]`,
one line of the manifest. That head's two facts stand against it: a released section's content is
fixed at its release, per `design@knowledge-architect@changelog-section-fixed-at-release`, so a
released citation of an entry later renamed fails the check until that released section is
rewritten; and the published copies keep the stale span. This work weighs those facts if it renders
the changelogs as links.
