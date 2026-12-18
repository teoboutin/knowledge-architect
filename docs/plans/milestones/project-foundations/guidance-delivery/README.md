# Deliver methodological references independently

Read the milestone `milestone@plans@project-foundations` first. Build on the harvested `spec@project-foundations@structural-migration` and hand off to `spec@project-foundations@foundations-activity`.
This is a checkpoint on the joint methodology and migration branch. Use the milestone
for cross-slice decisions, review and final reconciliation.

## Builds

1. In `path@methodology@src/guidance.rs` separate selection of an activity from retrieval of
   one reference. Give each reference a stable id, title, short use case and Markdown source.
   Keep the catalogue and lookup over the same identities. Start with an empty catalogue,
   exercise it with supplied test documents and measure ordinary answers before adding content.
   A reference may serve several activities. Give the assembler access to the same source
   for inclusion, conditional delivery and a recommendation with the retrieval id.
2. Keep the existing required, observed and explicitly requested material for activity calls,
   including role restrictions and project additions. A recommendation alone contributes
   no body. A requirement belongs in delivered guidance, including an explicit trigger and
   how to obtain any required detail. Preserve source identity through selection, bounded
   delivery and the complete corpus of `audit_guidance` even for a never-requested reference.
3. In `path@cli@src/cli/mod.rs` and `path@cli@src/cli/workflow.rs` expose `klarch reference --list`
   and lookup by id, through one request implementation shared with MCP. Add discovery to
   `path@cli@src/cli/ground.rs` and expose the equivalent list, lookup and continuation in
   `path@cli@src/cli/workflow/server/schema.rs` and server dispatch. Reject unknown ids and
   ambiguous requests. Return only the requested material, without starting Work.
4. Document discovery and examples on both surfaces. Record the delivery and compatibility
   choices, including how additions to the activity continue to arrive. Leave the first
   production documents to the design and recording slices. Verify their actual rendered
   sizes and discoverability again when both are present.

## Claims

- Extend `path@methodology@src/tests.rs` with a selection matrix. Supply an instruction
  with a condition, an optional explanation and an unrelated project addition. Verify
  membership, ordering, source and reason on ordinary, triggered and explicit reads.
  Making every optional body unconditional or omitting the mandatory trigger must fail.
- Run a CLI and MCP round trip for the same document. Force several pages, reconstruct
  the body from payload ranges and compare with the bundled Markdown. Changing id or
  content must invalidate a previous cursor. Check catalogue identity, unknown-id
  errors, unchanged Work inventory and equal content under both transports.
- Check the bundled sources seen by `path@cli@src/cli/ground/verify.rs` against catalogue
  membership. A reference omitted from the audit must fail even when ordinary answers
  and lookup still pass.

## Fixtures

Use in-memory Markdown with headings, a table, fenced code and multibyte text near a
page boundary. A second document with the same title and different id catches title-based
lookup. Exercise both an adopting project without additions and one with a conditional
addition. Avoid a dependency on an authenticated harness.

## Audit subjects

Read `design@methodology@guidance-selection`, `design@methodology@bounded-answer` and
`design@methodology@project-additions`. Check how a caller recovers a missing range and
how `path@cli@src/cli/workflow/server.rs` identifies the request. Compare ordinary delivery
before and after, by bytes and the existing token estimate. Review mandatory instructions
from the viewpoint of a caller who consults no discretionary material.

## Fails alone on

A reference-only request implemented as an extra topic repeats the activity. An inactive
reference omitted from the corpus makes a later guidance audit blind to advice agents
can retrieve. Both failures are visible with a single test document.

## Premises that expire

An empty catalogue is temporary. Replace any empty-only integration assertion when the
first reference ships, retaining the empty input as a unit case. Revisit request identity
before admitting project-authored reference ids or extending the catalogue format.

## What is already decided

Start the audit with these decisions. Recheck their current scope before relying on them.

- `design@cli@workflow-interface`
- `design@methodology@bounded-answer`
- `design@methodology@guidance-selection`
- `design@methodology@project-additions`
- `design@model@foundations-read-typed`
- `design@orchestration@search-input`
