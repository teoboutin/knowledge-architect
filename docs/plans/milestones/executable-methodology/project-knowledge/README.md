# Slice 1 — Construct and select project knowledge

Read `milestone@plans@executable-methodology` first. Follow its “How the work is done”.

## Builds

1. Characterise the current model loader and query selection on this checkout. Trace the
   configured manifest through both. Record public reexports, feature flags, generated indexes
   and downstream crate paths before moving code.
2. Extract constructors for project, Component, register, entry and reference identities. Feed
   them from the loader and a small builder. Index only after collecting identities. Report
   duplicate identities and unresolved edges with locations. Preserve partial evidence needed by
   checker diagnostics.
3. Provide typed selection over the smallest needed view. Given seeds, explicit additions and
   scope rules, return ordered entries, reasons for inclusion, omitted scope and source revision.
   Adapt existing query and worklist callers. Move names and publish dependencies together when
   callers can follow.

## Claims

- The same project built in memory and scanned has identical identities, edges and source order
  after normalizing paths. Drop the Component from an index key to make the test fail.
- When two seeds select C, retain both causes. Replace union with last-writer wins. A
  missing target produces a located diagnostic even beside a valid edge.
- Compare real search selection with the existing command at the same revision. Ordinary
  citations cannot confer the meaning of an explicit reliance.

## Fixtures

Two Components share a slug for an entry, one points forward, another back. Add an orphan and a
duplicate separately. Use a temporary real project for path and manifest checks.

## Audit subjects

Public extension consumers, typed command boundaries, deterministic iteration, invalid input
handling and cross-crate lints.

## Fails alone on

A worker would see the wrong entry for a valid identity.

## Premises that expire

If legacy diagnostics require invalid intermediate structures, distinguish raw observations from
validated values before moving callers.

## What is already decided

Preserve `design@knowledge-architect@a-typed-command-returns-its-outcome`. Revise
`design@knowledge-architect@cli-crate` for the new composition boundary as needed.

## Decided design

Use knowledge for representation and exploration for selection. Keep the existing loader usable
throughout. Select over borrowed views where copying a corpus would dominate. Test bad internal
representations via an explicit invariant test path. Public builder stability is outside this
change.
Use Model for data, Input for a typed request and Logic for small pure functions composing
outcomes at one conceptual level. Render projects outcomes to text, JSON or another display and
may write them. Decisions belong in Logic. Keep adapters at the edges. These are
responsibilities within domains, independent of crate count.

### First cut through the existing code

Start with `path@model@src/model.rs` and the existing Model construction paths. Follow
the configured loader to the record graph in `path@query@src/graph.rs`. Characterise
`path@query@src/selection.rs` before extracting anything. Its Asked and Selection types
already separate the selection from the worklist's printing and file creation.

Use a seed A cited by B and citing C. Add a second seed D citing C. Include a stand-alone
pull-in E citing F. Absent another rule, C must retain both causes, E cannot bring in F,
and dropping A removes B while retaining C. Add one attached issue, a scoped principle,
a goal and a register selected by Component. Compare the graded set, per-seed causes,
always-in-scope entries and context-only entries separately. Retain
`design@query@seeded-selection`. Exclusions are output only. Reject an exclusion input even for a
pull-in. An explicit pull-in always contributes its entry.

Use the existing checked spelling plus project scope as the logical key. Resolve it to
graph-local indices only within one snapshot. Keep the revision and source coordinates
beside the key so a changed record does not inherit a prior judgement by name alone.
Start the builder with project and Component identity, register declaration, named entry
body and references. Derive indexes and back-links from those inputs. Exercise the small
graph directly before comparing the real loader with the builder. Keep extensions supplied
through the configured manifest. Move packages only with a tested downstream build.

### Joining the workspace

Use the published crate checks in project development guidance for the workspace inventory. The separate
checklist branch put these sites where a crate author reads them. Earlier audits each
found more sites, so trace a sibling as well as running the listed checks.
Before the first edit to `path@testing@tests/binary.rs`, split
by command in a move-only commit with shared support. Include directory counts and
foreign builds alongside the clean build in the subsequent crate inventory checks. Trace the
workspace members, version, package include and repository metadata, seed documents and
root instructions. Check `linked` in `path@cli@src/main.rs`, the clean build in `path@testing@tests/binary.rs`,
the package inventory in `path@testing@tests/package_include.rs` and both verification and publication
order in `path@knowledge-architect@.github/workflows/release.yml`. Update comments that enumerate the graph. Exercise
packaging from the published inputs before relying on a workspace build.

For `issue@methodology@re-exported-interface-items-are-hard-to-see-from-the-defining-crate`,
keep an interface map in each defining Component's README. Show every public facade and
its path to the definition, including feature conditions. Require tracing public uses in
both directions when adding or moving an export. Compare the map with the consuming
crate's generated API and exercise a downstream import. Carry the rule into development
guidance when the old suite retires.

### Retrieval cost

Transcript 2 L133 reports release model walks of 405, 403 and 407 ms on this repository.
Reconstructing a prototype index from existing observations took about 18 ms. Reading
115 records with individual show commands and eight concurrent processes took about
6.7 seconds. Batch requested records in one model walk. Count walks on the fixture.
Revisit persistent caching only if measured reuse warrants handling invalidation across
edits and worktree changes. The prototype timing excludes observation collection.

### Interface inventory before moving packages

- `path@model@src/lib.rs` exports Manifest, Model, Document and finding types at the
  root. Its public modules are declared, document, listing, table, resolve, generated,
  foundation, changelog and extension. The table facade joins the anchors and entities
  from `path@model@src/entity.rs` with records, edges and inbound sites from
  `path@model@src/records.rs`. The loader lives in `path@model@src/model.rs`.
- Check, create, query and CLI depend directly on model. Follow the extension paths
  through `path@check@src/lib.rs`, `path@check@src/document.rs` and
  `path@check@src/extension.rs` to `path@cli@src/lib.rs`. Compile
  `path@cli@tests/public_paths.rs` and exercise `path@testing@tests/extension_api.rs`.
  Testing reexports the run interface through check and uses model directly in tests.
  `path@testing@tests/public_paths.rs` checks that Phase and Stop retain type identity.
- `path@query@src/lib.rs` exports component_dir, anchors, changelog, id, issues, tripwires, show,
  worklist and the associated requests, filters, range and mode. Graph and selection
  stay internal. Only CLI depends directly on query. Follow its imports in
  `path@cli@src/cli/mod.rs` and the compiled package names and directories of both
  libraries in `path@cli@src/main.rs`.
- Neither `path@model@Cargo.toml` nor `path@query@Cargo.toml` defines Cargo features.
  Both pin git and cargo-reader. Query also pins model. Model uses agent-skills only
  for tests through a path dependency. Both release loops in
  `path@knowledge-architect@.github/workflows/release.yml` place model before check
  and query, and query before CLI.
- The generated facade exposes file_register_indexes and generated_paths from
  `path@model@src/index.rs`. Check uses them for live and historical trees in
  `path@check@src/check/generated.rs` and `path@check@src/commands/history/tree.rs`.
  Both Components have a generated open-issues index. Regenerate affected listings
  with `cargo klarch index` when moving entries.

### Investigation during construction

What distinguishes two revisions of the same selected entry in a working tree?
The two writers in `path@query@src/worklist/titles.rs` and
`path@query@src/worklist/write.rs` read live files. The latter uses a git revision
only for change marks. A commit misses uncommitted edits. The canonical dump in
`path@model@src/model.rs` records observations and can miss prose edits.
The display in `path@query@src/show.rs` can hide a changed issue supplement.

Keep the declared project name and the scoped entry key as identity. Compare the
borrowed complete record, including its site, for in-memory revision equality.
This covers the wrong-entry claim even when the displayed words stay the same.
A saved search will also need its checkout, configured rules and input fingerprints
when Work binds the operation. Two checkouts can declare the same project name.

The first comparison of worklists before and after the writer edits showed four
moved source lines in the snapshot. Running both binaries against identical sources
gave byte-identical titles and worklists across all twelve files. Hold the input
tree fixed when testing changes to commands that list their own source citations.

## Harvest

Record `thread@executable-methodology@structure-contract`. Update model and query design, builder
invariants, README examples, crate topology, publication order and extension tests. Record any
counterexample to the proposed code design method.

The knowledge Component owns constructor and index invariants. Exploration owns selection
and evidence of inclusion. The root design owns domain boundaries and crate dependencies.
Keep the method itself in the open experiment. The CLI owns composition of configured
dependencies. Give the crate checklist to project-specific development guidance.
