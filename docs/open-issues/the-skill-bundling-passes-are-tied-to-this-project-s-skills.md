---
kind: todo
---
# The passes that build and bundle installable agent text are tied to this project's own skills, so no other project can reuse them

## Summary

The agent-skills crate holds two things: the build passes that turn a source tree of agent text
into the files a binary embeds and installs, and this project's own skills. The owner reported an
interest in reusing the first in other projects, and that the crate could later be split into a
skill-bundling utility and the skills themselves.

## Details

### What

This project delivers its agent text through a binary of a pinned version, which writes the text
into a project and checks the installed copies against the text it ships, line endings apart, per
`design@knowledge-architect@binary-bundles-workflow`. The owner reported that the usual harness
plugin marketplaces do not offer this. It is the delivery that text telling an agent how to use a
tool needs, since that text must match the version the project pins. Any project that ships a tool
together with the skills that describe it has the same need.

The parts that would form a reusable utility, and where each sits now:

- the build passes of `path@agent-skills@build.rs` and `path@agent-skills@src/render.rs`: the
  `%%` comment pass, `strip_comments`, per `design@agent-skills@shipped-text-line-comments`; the
  section slug pass, `render_slugs`; the fragment pass, `render_fragments`, per
  `design@agent-skills@shared-text-fragment`; the snippet pass, `Snippets::render`; the
  substitution pass, `substitute`; the workflow name check, `check_workflow_name`; the
  placeholder readers `fragment_placeholder` and `snippet_placeholder`; and the source view,
  `source_view`, which `cargo x skill` prints, per `design@xtask@source-view-in-the-tool`;
- the mapping from the source layout to the install layout, `install_path` in
  `path@agent-skills@build.rs`, per `design@agent-skills@content-mirrors-the-install-layout`;
- the generated lists `FILES` and `SNIPPETS` of `path@agent-skills@src/lib.rs`;
- the install and the deletion of unshipped owned files, in `path@check@src/agents.rs`
  (`install_into`, `owned_on_disk`), the fixes of the installed copies the check attaches, in
  `path@check@src/check/agents.rs`, and their write, in `path@check@src/commands/apply.rs`, which
  the owned-namespace check of `design@check@owned-namespace-check` uses.

What ties them to this project now:

- the installer's prefix, in three constants: `PREFIX` of `path@agent-skills@build.rs`,
  `OWNED_PREFIX` of `path@model@src/manifest.rs` and `PREFIX` of `path@xtask@src/skill.rs`; and the
  paths `PRIMER` and `IMPORT_LINE` of `path@check@src/agents.rs`; all are this project's values;
- the rows of `SUBSTITUTIONS` are this project's own literals;
- the build script and `path@xtask@src/skill.rs` include `path@agent-skills@src/render.rs` with
  `#[path]`, the second per `design@knowledge-architect@internals-included-not-exported`, and its
  functions are `pub(crate)`,
  so the passes are no library a crate outside this repository can call, and a move of the file
  breaks both includes;
- the install lives in `check`, and its public API is the command's entry, `commands::install_agent_skills`, and what `create` calls of it, `shipped`, `install_into`, `Installed` and `IMPORT_LINE`.

`milestone@plans@executable-methodology` schedules dynamic guidance and project additions.
Revisit public API support when another project needs to distribute its own bundle
through its own binary. A project that invokes klarch to combine its sources with the
pinned bundle depends on the authoring syntax, diagnostics and assembly behaviour.
It needs no Rust build script or supported Rust API. Publishing the internal crate as a
dependency does not by itself commit the project to that interface.

Consider exposing the shared representation, scanning, assembly and renderers as a
library that accepts an in-memory source tree and returns files with source locations.
A consumer could reuse comments, fragments, extensions and multiple output formats while
supplying its own content. Keep the option of using these passes without the checker's
Git, ownership and repair policies. Evaluate a separate crate only if the distribution
use case needs a different dependency or compatibility boundary.

This issue retains the separate question of distribution by another binary. What it must decide includes: whether a consuming project
calls the passes from its own `build.rs`, and how the prefix, the layout and the substitutions
become parameters. Which crate holds the passes and the install, and that the checker keeps its
check of the installed copies, are leads of the Component split, below.

The milestone of the consumer interface left this later consequence here: once the owner takes the
bundler in, part of it enters this repository's consumer interface, and
`design@knowledge-architect@this-repository-s-consumer-interface`, which lists the crates of that
interface, gains it.

### Why it matters

A project that wants to ship its own skills with a pinned version has to copy these passes, and the
copy then drifts from this one. The owner reported an interest in reusing this capability in other
projects. No
decision of this project is strained by the split. `goal@generic-tools-and-procedures-are-shipped`
has knowledge-architect ship the generic part of a tool once knowledge-architect's owner takes it
in, and the owner has not taken this one in.

### What would close it

A design discussion under `skill@knowledge-architect-design` that settles the shape of the split,
and writes what the new Component is for as the statement of the head of the root's design home
that argues its existence, per `skill@knowledge-architect-decision-recording@owning-component`;
then the split built: a
utility crate that another crate's `build.rs` can call with its own prefix, layout and
substitutions, and this project's skills built with that crate.

### Leads from the design of the Component split

On the owner's word, the split of the Components placed this work, and planned nothing of how it is
built, so these are leads for this work's own design session:

- **A Component of its own, `bundle`**, a published crate in crates/bundle, created by this work,
  after the milestone has landed. It holds the build passes of `path@agent-skills@build.rs` and
  `path@agent-skills@src/render.rs`, and the generic part of the install: rendering a text for a
  project, writing it under a prefix, and deleting the owned files a version does not ship.
- **agent-skills keeps the content** (content/, fragments/, snippets/, `FILES`, `SNIPPETS`) and
  depends on `bundle` as a build-dependency.
- **The checker keeps the comparison** of the installed copies, as a check family of the last
  phase, `path@check@src/check/agents.rs`, and the command
  `install-agent-skills`, which would call the install of `bundle`. A lead the owner reported, at
  the milestone's D3: the logic that verifies every shipped text is installed may belong to `bundle`
  rather than to the checker.
- A lead the owner reported, at the slice that moved the installed-file check to the last phase,
  for a later session to discuss:
  the model, and perhaps the checks, of the content and the structure of an agent skill may belong in a small crate of
  their own, which both `model` and `bundle` depend on. The three tests of `path@model@src/shipped_set.rs` and the family
  `agents` of `path@check@src/check/agents.rs` stay where they are until then. The argument for that discussion: the
  comparison of the installed files bears on a consumer at a version bump alone, and the owner reported that it is nearly
  never unmet in practice, so it has no need to run early.
- The level `entries` of `[walk.citation-free]` reads an installed copy for its references, per
  `design@check@installed-copies-read-at-the-level-entries`, and so is the check that a bundling
  crate would reuse on the text it builds for another project. A premise this work's design
  discussion weighs: the owner reported, in the design discussion of the per-crate changelogs, a
  shape where a project bundles a skill that only its
  consumers use, such as the usage instructions of a command-line tool it ships, and does not use
  the tool itself, so it holds no installed copy for the level `entries` to read. The owner
  reported a judgement of expected use, open to challenge: such a project should install the skill
  locally anyway, since its tests would likely have agents use the tool under the skill's guidance.
- What the Component is for is written when it is created: a Component states no goal; that is the
  statement of the head that argues its existence, written in the root's design home with the
  Component.
