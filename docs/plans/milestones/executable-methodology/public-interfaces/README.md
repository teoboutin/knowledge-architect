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

## Checkpoint evidence

For `thread@executable-methodology@delivery-contract`, see
`design@cli@workflow-interface` and `design@cli@server-binding`. The current
task set covers orientation, main-session grounding guidance, inspection,
grounding and resume. Independent verification and workflow port add the
remaining activities. Project adoption owns installation and discovery.

Can a long-lived alias keep the extension and the intended project?
A disposable path consumer pinned to 0.12.0 launched a custom binary
from a linked checkout with Cargo's quiet locked alias. One server process
resolved a custom manifest table once per call, with the expected linked
root and marker. All frames parsed. Concurrent CLI requests returned the
same orientation and guidance objects. A 160 MiB debug binary took about
2.4 seconds to hash in that build. Prefer the release alias for regular
use. Python MCP SDK 1.30.0 also initialized the development server through
this repository's alias, listed five tools and read both pages. Their text
and structured envelopes agreed with direct CLI JSON.

After a scripted dispatch, a disconnected client lost its reply. Another
client found the saved Work, the CLI resumed it and a server retrieved
the remaining page. The old cursor failed identically on both transports.
Changing branch at one commit, editing the pin and replacing an executable
blocked later calls. Review exposed a same-path repository substitution
missed by the initial tests. Retain the directory identities and exercise
replacement separately. A text-only client could also miss recovery
warnings. Mirror the envelope and bound diagnostics even on invalid input.
Tests catch dropped identity, framing, continuation and fallback checks.

The replacement and disconnect experiments ran on Linux. Native Windows
executable locking remains for integration. A blocking call completes
before the server reads another frame. Interrupting a provider promptly
through protocol cancellation remains outside this implementation.
