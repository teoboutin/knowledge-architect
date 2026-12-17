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
   exclusions return ordered entries, reasons for inclusion, omitted scope and source revision.
   Adapt existing query and worklist callers. Move names and publish dependencies together when
   callers can follow.

## Claims

- The same project built in memory and scanned has identical identities, edges and source order
  after normalizing paths. Drop the Component from an index key to make the test fail.
- A cycle terminates with each record once. Remove visited tracking under a bounded test. A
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
`design@query@seeded-selection`. Exclusions explain omitted scope and cannot suppress a
required entry.

Use the existing checked spelling plus project scope as the logical key. Resolve it to
graph-local indices only within one snapshot. Keep the revision and source coordinates
beside the key so a changed record does not inherit a prior judgement by name alone.
Start the builder with project and Component identity, register declaration, named entry
body and references. Derive indexes and back-links from those inputs. Exercise the small
graph directly before comparing the real loader with the builder. Keep extensions supplied
through the configured manifest. Move packages only with a tested downstream build.

## Harvest

Record `thread@executable-methodology@structure-contract`. Update model and query design, builder
invariants, README examples, crate topology, publication order and extension tests. Record any
counterexample to the proposed code design method.
