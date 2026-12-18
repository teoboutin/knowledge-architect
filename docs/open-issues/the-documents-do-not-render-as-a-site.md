---
kind: todo
---
# The documents do not yet render as one linked site

## Summary

`goal@documents-render-as-a-linked-site` asks that the documents of each target
project render as one site of that project, each reference rendered as a link to what it names, and
that a project can host that site when it releases. So the tool that builds the site is one that
knowledge-architect provides to every target project, not a build of this repository's documents
alone. Nothing builds it yet.

## Details

### What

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

Two consequences of the goal for that work. A resolving `path` reference to a source file must render as a link, where the site
holds Markdown documents, so whether the site holds source files or links out of itself is that work's to decide. And the documents of a project
take in its plan documents, its guidance and its open issues, so as written those are rendered; a narrower set is a design decision that
work argues against that rival, or a change of the goal that the owner rules. A `path` reference
to a target the ignore rules cover resolves whether or not the target exists, per
`design@model@ignored-targets-are-not-asserted`, as the reference to a project's machine-local
instruction file at its root does, so the site may hold no page to link it to: how such a reference
renders is that work's to decide too.

### Why it matters

It is the work that fulfils `goal@documents-render-as-a-linked-site`. Until it exists, a
reader follows a reference by searching for its entry, not by a link.

### What would close it

The pass and the build, provided to every target project, and run over this repository's own
documents as a target project's, producing a site in which every reference is a working link.

### Leads from the design of the Component split

These are leads for this work's own design session:

- **A Component of its own, `render`**, a published crate in crates/render, created by this work,
  after the milestone has landed. It depends on the milestone's `model` Component alone, plus
  mdbook: the milestone separates the resolution of a reference from the lints that report a
  broken one, so the pass that rewrites each reference into a link reads the resolution with no
  check attached.
- **It is a Component of its own because it decides a layout**: the page tree, each link's target,
  and the book's summary. Its mdbook dependency also stays out of every crate an extension builds.
- The premise that the renderer needs no check is this work's to keep: its design session judges
  it, as the milestone's acceptance criterion judges it for the commands over the model, and
  `cargo tree -p knowledge-architect-render` listing no `knowledge-architect-check` would check it.

### A question from the milestone on plan directories

Some files of a plan's directory are frozen, per `design@model@a-harvested-slice-is-frozen`: they leave the walk by construction, so no check judges their references after they are
written, and one may name an entry a later commit removed. This work decides whether a frozen
file's links point to their targets as of the commit that froze it, or the frozen files stay out of
the site, for `goal@documents-render-as-a-linked-site`.

### A question from the milestone on per-crate changelogs

Each crate's changelog is matched by a glob of the citation-free level `all` in
knowledge-architect.toml, so it holds no reference and its spans name entries in words, per
`design@knowledge-architect@changelogs-hold-no-citation`. A rendered changelog whose spans are
links needs its references back: the glob moves to another level, or out of `[walk.citation-free]`,
one line of the manifest. That head's two facts stand against it: a released section's content is
fixed at its release, per `design@knowledge-architect@changelog-section-fixed-at-release`, so a
released citation of an entry later renamed fails the check until that released section is
rewritten; and the published copies keep the stale span. This work weighs those facts if it renders
the changelogs as links.
