# Slice 10 — Serve the same operations through CLI and MCP

Read `milestone@plans@executable-methodology` first. Follow its “How the work is done”.

## Builds

1. Keep one pinned klarch executable with an mcp subcommand. Use the existing consumer command
   or Cargo alias. Exercise launch from a linked checkout with project extensions. Keep build
   output off protocol stdout.
2. Define documented request and result schemas. Parse CLI arguments and MCP inputs separately
   into the same validated request. Bind project and build identity on every operation. Use
   explicit inputs for unknown client, task or model information.
3. Expose task tools, help, guidance and bounded retrieval. Persist before returning questions,
   interruption or failure. Resume by ID through either interface.

## Claims

- Round-trip the same requests through CLI JSON and an actual stdio client. Compare normalized
  results, errors and continuations. A malformed input reaches neither backend.
- Switch checkout, project pin and development build in separate cases while a server lives.
  Remove per-call validation to expose the stale server. Keep historic tree reads independent of
  the current pin.
- Disconnect after dispatch, resume by CLI, then fetch the remaining page by MCP. Protocol
  output must parse even on startup failure.

## Fixtures

Temporary pinned consumer, development self pin, concurrent clients, stale cursor, invalid
manifest and a server whose binary remains open during rebuild.

## Audit subjects

Public compatibility, version refusal, cache invalidation, Windows executable lifetime,
configured project extensions and sensitive local fields.

## Fails alone on

Changing transport alters a decision or continues against a different project.

## Premises that expire

If Cargo launch cannot isolate server lifetime, test a versioned copy before requiring another
installation mechanism.

## What is already decided

Update `design@cli@the-commands-are-a-library-module` and
`design@knowledge-architect@cli-crate`. Retain
`design@knowledge-architect@printed-output-internal-unless-named`. Keep
`rejected@knowledge-architect@machine-readable-checker-output` for general checker output.

## Decided design

Publish documented commands, JSON fields and MCP tool schemas explicitly. Keep Rust internals,
prose and database layout private. A workflow envelope can identify a failed check without
serializing every checker diagnostic. Return normal tool results for questions and blockages.
Keep protocol errors distinct. Expose active build identity through inspect and require restart
on stale development builds.

## Harvest

Record `thread@executable-methodology@delivery-contract`. Record protocol, compatibility and pin
contracts. Document CLI-only discovery and recovery from truncation and stale server errors.
