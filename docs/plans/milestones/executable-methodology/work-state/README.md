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

Store structured operational facts in SQLite under ignored `path@knowledge-architect@.knowledge-architect/state/`. Write
large immutable artifacts separately before publishing their references. Detect missing or
changed bytes. Record schema version and migrate transactionally. Never hold a transaction over
a worker call. Reconcile uncertain effects by inspecting external evidence or asking for
judgement before retry. Permit retry of known safe reads.
Create Work on substantive requests, permit independent queries. No ordered phase field. Inspect
exposes evidence, open matters, last actions and ways forward. Require durable decisions and
unresolved matters to have repository outcomes before discarding their only local copy. Clean
only owned, unreferenced resources and report leftovers.

### Minimum transition cases

Apply these cases to grounding first. Validate project, Work, operation, revision and
attempt before applying an event. Report foreign events without advancing anything.
A request can carry several workers. Suspend only the affected work when safe.

| Observation | Durable consequence | What the main session sees |
| --- | --- | --- |
| New request | Bind scope and input fingerprints, reserve operation | Identity and next action |
| Worker needs judgement | Keep its question, alternatives, source and blocked continuation | A question with enough context to answer or ask the owner |
| Mechanical failure | Preserve evidence and affected resources | Cause, safe recovery and known side effects |
| Matching answer | Record respondent, authority, evidence and decision linked to the question | Work enabled by the answer |
| Duplicate event | Keep prior outcome, reject different content under the same identity | Prior result or conflict |
| Input changed | Invalidate dependent evidence, retain its provenance | Which checks need repeating and why |
| Interrupted effect | Reconcile a known external ID or keep the uncertainty open | Evidence needed before another attempt |
| Reports verified | Retain coverage, findings and their outstanding obligations | Result and still-open matters |
| Cancellation | Stop new dispatch, account for active workers and release safe resources | Outstanding effects and artifacts |

Test the interruption case by recording intent, simulating a successful launch with a lost
reply and then reopening the database from another process. Exercise both a discoverable
worker and a backend that cannot establish launch. A lease's age alone never proves that
a resource can be reclaimed. Keep cleanup explicit at first.

## Harvest

Record `thread@executable-methodology@state-contract`. Define state schema policy, interruption table,
cleanup and evidence invalidation in Work and orchestration. Document local loss and the route
back from Git.

### Storage investigation

Can the workspace build bundled SQLite and isolate its state from other
projects? The cross-Clippy gate already stubs C compilation for type checks
on a non-native target. The package check built the Git library and Work
from their packaged inputs. Neither the checker nor CLI needs to depend
on the state store to read a project. Check native builds in integration CI.

Review of the first store found that lossy decoding of a Git prefix
could alias two projects, hard links can give a database two journal paths,
and opening an empty SQLite database can remove a surviving journal.
The Git prefix query, index listing, SQLite open path and snapshot decoder
now guard those cases. A directory symlink test initially passed with the
metadata guard disabled because Git had already refused the path. A separate
fixture at the database file caught that mutation. Keep the fixture when
the open path changes.

### Interruption review

Can a stored status authorize a duplicate effect? The reviewer found that
changing an uncertain action to queued in a canonical snapshot left its
ticket intact and enabled a second dispatch. Derive status from the ticket
and receipts and validate those receipts. The reviewer also found that
rewinding the schema number while constructing both versions with the same
serializer could hide a compatibility failure. A frozen version-one row
now catches an incompatible serialization change. The process fixture
covers loss of the reply on either side of a simulated launch. The worker
adapter still owes the live probe.

### Cleanup review

For `thread@executable-methodology@state-contract`, can matching content
authorize cleanup? Independent storage review compared the publication,
reference and restore paths. A nested project could take ownership of an
earlier project's backup. A case variant or a mismatched length could hide
a live name. Schema 5 now records the location, both moves recheck a common
inventory under the writer lock and a conflict asks for investigation.
The first mutation omitting references from the inventory seed survived
because classification still checked actual usage. Bypassing that check
exposed the cross-project reference test.

Explicit retention preserves bytes and cannot reclaim space. No operation
discards Work. Grounding and orchestration must still present inspection,
recovery and verification choices in context. Project adoption must add
the state ignore rule before consumers open the store.
