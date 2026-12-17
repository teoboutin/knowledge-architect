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

## Checkpoint evidence

For `thread@executable-methodology@execution-contract`, see
`design@harnesses@worker-selection`, `design@agents@client-readiness`,
`design@codex@independent-exec` and `design@orchestration@worker-invocation`.
The claim here covers grounding. Workflow replacement and project adoption
still own the installed Claude assumptions and shared entry point.

Can an interrupted worker accidentally continue its parent's conversation?
Codex CLI 0.177.4 offers native conversation reuse through `exec resume`.
The adapter always starts a separate execution. The caller resumes Work
through saved evidence. The marker probe checked instruction loading,
response phases and replay. The shared process tests cover cancellation
and timeout. Stopping a local process gives no guarantee of remote
cancellation or of descendant termination on Windows.

In a disposable Git project carrying the actual harness goal, separate
invocations reviewed the seed and resumed after a reasoned ruling. Codex
alone and Codex reviewing before Claude searched both reached checked
partition coverage. Each replay reproduced the same page byte for byte.
With Claude reviewing first, a repair returned a partial response citing
a safety intervention. The question and evidence remained available.
That run stopped there. These are observations of delivery and recovery,
without grading generated work. Scripted clients exercised the missing
executable, changed sign-in, withdrawn permission and successful resume
without repeating a delivered seed review. A failed slot prerequisite
in the first fixture exposed a missing target ignore rule before launch.

Independent review found two resume problems. Checking permissions before
rechecking evidence could leave stale coverage visible. Resolving missing
historical choices against the new manifest could switch providers. Recheck
the selection first and refuse unpinned launches. Transcript review from
line 12417 through 15678 of the main session found no missed ruling in
the public exchange. It covered no tool events. The live mixed runs above
and review fixes came later.

Record review also found that a command could outlive its manifest's
permission. Reload the manifest and check the pin and provider after
each sign-in check before allocating. A scripted status command now
withdraws permission during that interval. Both test clients issue the
same session id, alongside a replay test that holds the attempt constant
and substitutes only the provider. Neither the status probe nor the
manifest check locks the installation against a later change.
