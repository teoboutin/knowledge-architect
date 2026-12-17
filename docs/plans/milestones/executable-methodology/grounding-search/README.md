# Slice 6 — Run one real search from the CLI

Read `milestone@plans@executable-methodology` first. Follow its “How the work is done”.

## Builds

1. Expose orient, inspect, ground and resume through typed commands. Accept a purpose and its
   existing discussion or spec evidence. Discover candidate Work and load the configured
   project. Save seed selection with its revision.
2. Run independent seed review, present unresolved selection questions and incorporate justified
   changes. Partition with the existing worklist rules. Acquire slots, supply the relevant
   context and collect each report by identity.
3. Check each report and send malformed reports back for repair with diagnostics. Verify the
   complete set. Store the generated lines, closing sections, verdicts and unresolved demands.
   Return a bounded answer with drill-down by subject and source.

## Claims

- Compare selection, quotes and generated lines against a direct verified worklist on the same
  inputs. Omit a report or duplicate an identity and require a block.
- Suspend on a seed question, restart and answer it. A changed input invalidates affected
  reports. Duplicate answers never launch a second search.
- Remove a demand from the summary of a light verdict. Inspect must still expose the open
  matter. Resolving a group needs a scoped reason.

## Fixtures

One real project search, deterministic scripted workers with a malformed quote and a repair, a
repeated question and a slot unavailable during retry.

## Audit subjects

Unrelated verdicts on seeds, accounting for omissions, who decides relevance, opaque generated
text, abandoned leases and manual recovery.

## Fails alone on

A verified-looking search can hide a missing report or unresolved demand.

## Premises that expire

If the verifier cannot consume typed reports without weakening quote checks, preserve its file
boundary until equivalence is demonstrated.

## What is already decided

Rewrite `design@agent-skills@search-runs-a-saved-workflow`,
`design@agent-skills@search-workflow-ships-installed`,
`design@agent-skills@the-session-runs-the-worklist-commands` and
`design@agent-skills@fallback-dispatch-line`. Retain the repair obligation in
`design@agent-skills@failing-report-goes-back-to-its-searcher` and the content of
`design@query@closing-sections-file`.

## Decided design

The engine coordinates independent judgements. The main agent evaluates implications and settles
questions within its authority. Include the evidence behind the work in search inputs to avoid
replacing discussion with a lossy synopsis. Keep direct access to detailed results without a
mandatory reply per entry. Treat incomplete evidence, mechanical failure and judgement as
separate outcomes with actionable recovery.

## Harvest

Record `thread@executable-methodology@state-contract`. Record the transition table and search outcome
contract. Resolve the light-verdict issue by tracking substantive demands independently of
verdict weight. Demonstrate a full search before widening coverage.

### Verification investigation

Can the worker route keep the file verifier's quotation checks and
recover demands from its output files? Inspection of
`path@query@src/worklist/judge.rs` found a subjectless verdict can carry
a reason absent from every output file. Use the checked rows before
projection. The two-partition fixture compares every file against direct
verification and exercises that case. The legacy output format stays
unchanged. A row is evidence for judging a demand. The orchestration
step still owes that judgement and its persistence across summary loss.

### Selection investigation

Can the worklist command write its control files inside ignored Work
state? The output guard in `path@query@src/worklist/inputs.rs` refuses
any directory inside the project. Preserve that command's guard.
`SearchRequest::prepare` shares selection and rendering with the writer
and returns the materials without filesystem writes. The title listing
and the proposed assignments share an indexed record. Retain the text
used to count the work's words so a later read cannot replace the
original discussion. Recheck the revision before dispatch after a ruling.

### Demand accounting review

Can a shortened reply hide a requirement while still passing checks?
Independent review dropped one of two demand lines. Requiring a single
assessment for the partition let the omission through. Require the
searcher to account for every graded identity, with an explicit empty
assessment where applicable. No main-session reply is owed per entry.
This checks structural coverage. Independent review must still look for
requirements the searcher overlooked.

The reviewer also removed a seed mark from the assignment while keeping
the snapshot's seed. Check agreement before accepting either control text.
The restart fixture publishes two verified reports, omits a light demand
from every rendered file and still recovers it as an open obligation.
Replay preserves its identity. The real search and user-facing inspection
remain necessary before closing the light-verdict issue.

### Search recovery transitions

| Observation | Next operation |
| --- | --- |
| New request | Save the proposal and reserve independent review |
| No slot | Keep the launch queued |
| Explicit absence | Retry that operation on continuation |
| Unknown launch or uncertain termination | Preserve evidence and investigate |
| Worker question or incomplete response | Return the source for main-session judgement |
| First rejected report | Reserve a repair with original evidence and diagnostics |
| Further rejection | Await explicit direction |
| Complete seed review | Request a justified ruling on selection |
| Selection settled | Collect each partition in assignment order |
| Complete checked set | Publish coverage, files and obligations |
| Changed evidence | Invalidate derived checks and require new selection |

A scripted run with real slots removed the ignore rules between a bad
quotation and its repair. The repair resumed from a reopened journal
after restoring the rules. Replaying the ruling caused no additional
launch. A mutation bypassing initial proposal validation survived a
test that changed the discussion after publication because the later
partition check caught it too. Changing the discussion during seed
review isolated the earlier guard and caught the mutation.
