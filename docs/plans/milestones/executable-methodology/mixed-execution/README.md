# Slice 9 — Exercise both worker backends

Read `milestone@plans@executable-methodology` first. Follow its “How the work is done”.

## Builds

1. Implement the remaining execution adapter (normally Codex) against the common request and event boundary. Keep
   provider metadata separate. Verify available launch, resume and stop semantics on installed
   versions.
2. Resolve the allowed set and worker choice from project configuration and explicit requests.
   Check capabilities before allocating. Correlate reports and sessions independently of
   provider-specific identifiers.
3. Run the grounding checkpoint with each backend and mixed assignments. Suspend during a
   partial failure and resume after a main-session change.

## Claims

- Colliding native session IDs remain distinct. Drop the harness field to detect
  cross-attribution.
- Run with either provider absent. A supported single-provider project needs only its own
  provider. A missing requested backend yields a visible blockage. No silent substitution.
- One mixed report can fail without discarding the other valid result. A resumed blind review
  cannot inherit the parent conversation.

## Fixtures

Two scripted backends with identical IDs, real harness action probes, a disabled provider, mixed
sessions, no available workers and a changed authentication context.

## Audit subjects

Session identity, selection versus history, provider-specific configuration, cost, credentials
and evidence of independence.

## Fails alone on

The result of one harness can satisfy another worker’s outstanding request.

## Premises that expire

Revalidate versions and allowed invocation paths before live use. Surface gaps in session
evidence explicitly.

## What is already decided

Preserve `design@transcript@transcript-runs-whatever-the-declared-harness`. Revisit
`design@agent-skills@dispatch-fixed-only-on-a-step-property` for equivalent role assignment.

## Decided design

Keep Claude as the implicit selection, allow either supported harness or both explicitly and
retain empty selection for projects using only independent facilities. Selection governs enabled
integration. Discovery of older transcripts stays independent. Keep model choice configurable
within the role requirements. No nested dispatch prerequisite.

## Harvest

Record `thread@executable-methodology@execution-contract`. Record supported combinations, prerequisites,
dispatch and correlation under harnesses. Reconcile `principle@ask-by-reliance` and its Claude
example with the actual reliance.
