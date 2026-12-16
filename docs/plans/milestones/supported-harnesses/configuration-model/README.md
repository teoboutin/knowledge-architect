# Slice 1 — Extract the shared configuration model

Read `milestone@plans@supported-harnesses` first. Follow its “How the work is done”.

## Builds

1. Capture the existing bundle with a test that enumerates `FILES` and `SNIPPETS` by path,
   renders a custom command and captures the source view separately. Compare each path
   and form byte for byte with that same form from the parent using identical inputs.
   Keep the source comments and inclusion markers in the source baseline. Compare installed
   bytes with the installed fixture after command substitution and comment removal.
   Record the existing build cost with the same toolchain and a clean target directory.
2. Introduce `planned@knowledge-architect@crates/agent-skills-model/` as a workspace crate.
   Add its manifest, Component documents, tests, package metadata and release ordering.
   Prove an empty input produces no files. Give it no dependency on the workspace model,
   checker, bundled instructions or binary. Check the normal and build graphs separately.
3. Move generic parsing and assembly functions in isolation. Keep syntax recognition in one
   place for the source view and the rendered view. Move path mapping apart from snippet
   accounting. Keep script-specific checks and the project's substitution list in the bundle.
   Repoint callers and every prose reference to a moved path in the move.
4. Switch `agent-skills` to the build dependency. Switch the source viewer in tools/xtask
   to the same parser. Keep embedded output ordered and readable without the checkout.
   Compare the parent baseline and package contents before harvesting.

## Claims

- For identical inputs the ordered path and byte lists, including snippets and the result
  for a non-default command, match the baseline. Change a single expanded heading and
  require the comparison to fail.
- Build from the packaged sources in an empty target directory. Omit a required fragment
  in a copy and require the build to name its source. A checkout fallback would mask it.
- A dependency inspection using `cargo tree` on the new package must find no edge back
  to a consumer. Build the documentation model without the bundled text as a normal dependency.
  Add an unwanted edge to a scratch manifest to demonstrate the inspection catches it.

## Fixtures

Use the full versioned content tree, an empty tree, an indented shared paragraph, a comment
at column one, a snippet and an unused fragment. Keep a project-specific command in the
fixture to catch substitution at the wrong phase.

## Audit subjects

Read `path@agent-skills@build.rs` functions `main`, `install_path` and `substitute`,
`path@agent-skills@src/render.rs` functions `shipped_text` and `source_view`, `path@agent-skills@src/lib.rs`
and `path@xtask@src/skill.rs`. Inspect the package include lists, publication order,
workspace release tooling and the consumers of `FILES` and `SNIPPETS`.

## Fails alone on

A clean rebuild changes an installed byte before any authoring syntax changes, or a library
consumer needs this repository's content tree to compile.

## Premises that expire

The old layout remains the comparison oracle through this slice. Preserve its fixture when
the delivery slice changes destinations. No new public Rust guarantee arises at either step.

## What is already decided

Keep `design@knowledge-architect@version-lockstep` and `design@knowledge-architect@binary-bundles-workflow`.
Rewrite `design@knowledge-architect@installed-text-crate` for the build dependency and
`design@knowledge-architect@internals-included-not-exported` for the source viewer only.
Retain `design@knowledge-architect@shipped-set-tests-in-the-model` until the tests no longer
need the bundle. Review the paths in `design@agent-skills@content-mirrors-the-install-layout`
and the root Component table at the move.

### Joining the workspace

Before this slice, handle `issue@knowledge-architect@the-sites-a-new-published-crate-joins-are-listed-in-no-text`
on its own branch. Put the checklist in the project's development skill so the next
crate author has one inventory. Before the first edit to `path@testing@tests/binary.rs`, split
by command in a move-only commit with shared support. Include directory counts and
foreign builds alongside the clean build in the subsequent crate inventory checks. Trace the
workspace members, version, package include and repository metadata, seed documents and
root instructions. Check `linked` in `path@cli@src/main.rs`, the clean build in `path@testing@tests/binary.rs`,
the package inventory in `path@testing@tests/package_include.rs` and both verification and publication
order in `path@knowledge-architect@.github/workflows/release.yml`. Update comments that enumerate the graph. Exercise
packaging from the published inputs before relying on a workspace build.

### Decisions to check at harvest

Revisit each premise below. Retain the rule wherever the reason still holds. Numbers name
current citing files to check alongside the decision. A dash means no other literal citation
in the scanned Markdown outside issue records and indexes. Repeat the lookup at execution.

| Record | Change to assess | Sites |
| --- | --- | --- |
| `design@knowledge-architect@installed-text-crate` | The shared build dependency invalidates the dependency-free argument for the text crate. Retain the package and revisit the graph. | — |
| `design@knowledge-architect@model-crate` | The new shared parser expands the recorded dependency list. Preserve model ownership of entity trust and projection. | 1, 2, 3, 4, 5, 6, 7, 9 |
| `design@knowledge-architect@xtask-crate` | Using the shared source parser changes the maintenance tool dependency and file inclusion list. Check transcript inventory imports after the reader split. | 8 |
| `design@knowledge-architect@internals-included-not-exported` | The source view can call the parser needed by model and the build directly. Revisit the render file include and preserve private inventory access without maintenance-only exports. | 7 |

1. `path@check@docs/design/changelogs.md`
2. `path@check@docs/design/run-model.md`
3. `path@model@CLAUDE.md`
4. `path@model@docs/design/changelogs.md`
5. `path@model@docs/design/the-crate.md`
6. `register@query@design`
7. `path@knowledge-architect@docs/design/components.md`
8. `path@knowledge-architect@docs/design/naming-and-packaging.md`
9. `path@knowledge-architect@docs/design/versions-and-releases.md`

## Decided design

### One internal library serves both uses

The library accepts relative paths and bytes as well as a directory. Discovery feeds the same
parser as in-memory inputs. Keep original bytes and locations, typed instruction, skill and
agent records, and supporting files. Keep the rendering result separate from the input.
Scanning installed text cannot recover comments removed at build time.

The build needs these operations without the documentation model. The model needs them
without the shipped content. A module in either existing crate would force the other to take
that dependency. One crate keeps the shared syntax and transformations together. Its modules
separate parsing, assembly and harness rendering. The checker retains filesystem policy.
Another project's own build script is outside the Rust compatibility commitment.

## Harvest

Record the Component test and dependency edges in the root Component design. Put source
forms, bundled forms and the limits of scanning in the new crate's design. Update the bundle
and xtask design records with the locations of the retained passes. Keep the independent
distribution use case open in the bundling issue. See `thread@supported-harnesses@agent-skills-model`
and `thread@supported-harnesses@bundler-boundary`.
