# Slice 3 — Persist Work and pending effects

Read `milestone@plans@executable-methodology` first. Follow its “How the work is done”.

## Builds

1. Resolve local storage in the principal checkout. Allocate opaque independent Work and
   operation IDs. Associate checkouts, sessions, refs, revisions and artifacts with them. Expose
   candidates on ambiguity.
2. Implement pure transitions over state and an event. Return next state, requested actions and
   answer. Persist the transition and pending actions atomically before performing effects.
   Correlate returned events by operation, attempt and action, rejecting stale revisions.
3. Derive obligations from changed scope, unanswered questions and findings. Keep sources and
   reasons for explicit additions, resolution, retirement and reopening. Expose inspect,
   explicit resume and safe cleanup.

## Claims

- Kill after committing intent and again after launch. A restart can distinguish confirmed
  completion from uncertain execution. Replay a duplicate result and assert a single transition.
  Remove the attempt check to accept a stale result.
- Two sessions competing on one revision cannot both win. Rebase or rename without losing Work.
  Start unrelated Work on the same branch and require disambiguation.
- A resolution can address two concerns. Changing the reviewed input invalidates affected
  evidence only. A retired concern still explains why.

## Fixtures

Temporary SQLite database with two connections, linked checkout, alternate clone, missing
artifact, interrupted migration, duplicate event and expired lease. Feed event sequences
directly to pure transitions.

## Audit subjects

Journal ordering, retention, locking across platforms, accidental secret persistence and
authority for closing a question.

## Fails alone on

A resumed operation silently duplicates an effect or loses an open obligation.

## Premises that expire

If coordination must span machines, reopen the local assumption. Preserve readable recovery
information on an incompatible schema.

## What is already decided

Respect `principle@the-record-lives-in-the-repository`. The execution trial varies
`principle@branch-spans-one-session` only for this branch. Keep
`principle@discussion-in-one-session` for new decisions.

## Decided design

Store structured operational facts in SQLite under ignored `.knowledge-architect/state/`. Write
large immutable artifacts separately before publishing their references. Detect missing or
changed bytes. Record schema version and migrate transactionally. Never hold a transaction over
a worker call. Reconcile uncertain effects by inspecting external evidence or asking for
judgement before retry. Permit retry of known safe reads.
Create Work on substantive requests, permit independent queries. No ordered phase field. Inspect
exposes evidence, open matters, last actions and ways forward. Require durable decisions and
unresolved matters to have repository outcomes before discarding their only local copy. Clean
only owned, unreferenced resources and report leftovers.

## Harvest

Record `thread@executable-methodology@state-contract`. Define state schema policy, interruption table,
cleanup and evidence invalidation in Work and orchestration. Document local loss and the route
back from Git.
