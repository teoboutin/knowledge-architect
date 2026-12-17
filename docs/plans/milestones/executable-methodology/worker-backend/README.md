# Slice 4 — Run an independent worker

Read `milestone@plans@executable-methodology` first. Follow its “How the work is done”.

## Builds

1. Define a typed request with role, input revision, working directory, instructions, permitted
   scope, output contract and attempt identity. Define start, observation, reply, failure and
   cancellation events.
2. Implement a scripted backend and one real supported backend. Prefer Claude Code after
   verifying the intended use and authentication path. Keep transport, configuration and
   transcript access specific to the provider.
3. Record launch identity, exit and result separately. Support questions, partial answers,
   timeouts, missing executables, refusal and ambiguous completion. Return unresolved matters to
   the main session.

## Claims

- Feed the same event sequence from a script and a backend capture. A clean exit without the
  required report stays incomplete. Mutate the exit handler to synthesize success.
- A blind worker receives only its explicit inputs. Plant a unique parent marker and inspect the
  request. Kill a worker after its first write and verify recovery keeps its scratch.

## Fixtures

Scripted event stream, temporary process that exits before or after a write and opt-in real
invocation with an observable read. Omit credentials from captures.

## Audit subjects

Independent context, current provider terms, cancellation, process trees, cache assumptions and
scope of worker tools.

## Fails alone on

A missing worker result looks like an independent verification.

## Premises that expire

If an account cannot lawfully run this mode, expose the limitation and prove a permitted path
before claiming support. Revisit interface versions at release.

## What is already decided

Retain `design@agent-skills@at-least-one-independent-verification` and
`design@agent-skills@routine-tool-permissions`.

## Decided design

An Action is data. A Backend performs it and returns Events. Test most Logic without launching
anything. Put common execution contracts in agents and group provider implementations beneath a
code-free harnesses Component. Keep the common transcript model separately consumable. Wire
adapters at the binary edge.
Main session controls dispatch. A worker can ask for judgement without spawning another. No
custom approval system. Use ordinary harness permissions. Stable common prefixes can help
caching. Measure reported usage where available and ensure a cold run still works.

## Harvest

Record `thread@executable-methodology@execution-contract`. Record backend support matrix, execution
prerequisites and failure semantics. Recheck evidence for authentication and cache behaviour
without promising provider policy.

### Cache experiment

Transcript 2 L102 reports historical Opus 5.5 cache reads as a share of input. Among 1,241 record searchers
the initial and later shares were 14.81% and 91.15%. Among 960 reviewers they were 4.34%
and 97.08%. The median first reviewer request read zero cached tokens and wrote roughly
39,286. Separate first calls from follow-ups. Compare simultaneous starts with one early
start followed by peers after cache creation. Put shared instructions before individual
directories. Hold model, scope and tool definitions constant and compare time as well as
reported usage. Preserve context independence. Treat missing counters as unknown.
