# Independent investigation by managed workers

## Status and audience

Standalone specification for the session implementing the change and its independent
reviewers. Start from the reviewed plan on main. The design baseline is 867887013.
Reconcile later changes before relying on file or function names. The owner agreed
to the three stages in one implementation branch at L34640. This work precedes
the integration review of Stage I of `milestone@plans@project-foundations`.

## How the work is done

Open with “Implement independent worker investigation. Recover the last verified
stage and check the remaining premises against this checkout.” Read this document
before the [deliberation](deliberation.md) if implementing. A cold reader gets the
specification and project standards alone. Keep the plan commit separate. After
plan review and merge, implement all stages on one branch with independently
testable commits. Exercise the resulting workers during integration review. Leave
the foundations branch separate until this change lands.

## Names

A worker is a separately launched investigator, including a searcher, reviewer
or auditor. A slot is a pool-owned detached Git checkout. A lease reserves it for
one assignment. Scratch belongs to a particular take and worker and survives slot
reuse. A feature worktree holds project work on a branch. A report is a candidate
answer. The main session judges its coverage and decides how to act.

## What the work is

Let a worker follow a suspicion from a statement to its source, history, experiment
and relevant development evidence without having the main session relay each lookup.
The implementer still runs routine verification. The reviewer chooses counterexamples
and checks claims that require judgement. A passing test today cannot prove an earlier
run happened. Consult the corresponding evidence for a claim about that run.

Keep the existing review axes, ordering, retry limits, scope invalidation and
judgement points. Journal design, parallel scheduling, follow-up conversations,
new transcript ingestion and changes to search coverage would each change how work
is coordinated or retained. None is needed for this investigation.

## What is already decided

Existing design governs except where explicitly reversed below. The first
[search](search/discussion-1.txt) assumed workers restored edits. Q145–148 and
Q152 supersede that assumption. The [supplement](search/discussion-2.txt)
examines the disposal dependencies. See [discussion excerpts](transcripts/1.txt)
for the owner's qualifications. The two discussion ranges and backup follow-up
omit intervening work on the journal and foundations. The search results are judgements against the proposals at the
time, including the earlier preservation policy.

| Stage | Dependency or reversal |
| --- | --- |
| 1 | Revise `design@worktree-pool@take-resets-slot`, `design@worktree-pool@take-deletes-unignored-untracked-files`, `design@worktree-pool@clean-keeps-ignored-paths`, `design@worktree-pool@clean-needs-no-owner-word` and `design@worktree-pool@slot-pruning`. Keep lease identity, no timeout reclamation and separate scratch. |
| 1 | Explain the slot boundary in `design@knowledge-architect@no-operation-loses-content` and `design@mutate@discard-is-the-callers-word`. Preserve the recovery guarantees for live work in `design@mutate@record-survives-the-run`. |
| 2 | Change the execution environment of `design@agents@worker-request` and reverse the tool restrictions in `design@claude@independent-print` and `design@codex@independent-exec`. Preserve independent startup, cancellation evidence and provider selection. |
| 2–3 | Revise `design@orchestration@worker-invocation` and `design@orchestration@verification-pass`. Preserve the frozen scope, launch identity, independent assessment and main rulings. |
| 3 | Update investigative instructions under `design@methodology@review-axes`. Preserve `design@transcript@review-evidence` and `design@methodology@routine-tool-permissions`. |

The smoke test exhausted its code-claims attempts asking for evidence. In foundations checkpoint Work
09044477a9f15bce51e58df53b19647d the consistency reviewer reported “Only the combined patch was supplied and I had no git access.” Per-commit attribution remained unverified.
The owner wants reviewers to choose their own investigations while the
implementer remains responsible for routine checks. An earlier session
removed worktrees still in use after a dispatcher returned. The owner accepts
bounded process supervision and reserves isolation for the host.

At stage 1 extend the third category and update the slot example in
`principle@a-tool-s-writes-lose-nothing-the-project-wrote` and the slot
exception in `rejected@mutate@worktree-holds-the-mutation`. Both currently
rely on skipping modified slots. Include edits within the released copy itself
only after verifying that it is a disposable pool slot. Keep the standalone mutation decision
about cold builds. Align review guidance on project edits and intentional
experiments. An explicit prune can also delete scratch and still needs the
owner under the current review guidance.

In stage 1 reconcile “Never commit in a slot” in `path@agent-config@guide.md`
with disposable detached commits during experiments. Keep durable work out of
slots and protect shared refs. Clarify the discard rule in session guidance.
Only verified pool ownership and release authorize disposal of the slot contents.
Age and location alone establish neither.

Revise the slot paragraph of `design@knowledge-architect@scratch-worktree-outside-git-rules`.
In `design@worktree-pool@a-failed-feature-run-leaves-nothing-of-its-own`
keep unexpected edits and changed HEAD independently of the new slot policy.
Update `design@worktree-pool@pool-holds-no-format-version` for the loss
of the unreachable-commit guard. Missing or unreadable ownership or lease
information still precludes reclamation. Retain the target refusal, revising
its rationale to protect generated build output from tracking. No change to
the root adoption requirement follows from changing the cleanup mechanism.

The existing target refusal remains. History and the clean gate still need
ignored build output to judge a clean checkout after a build. Pool users
must also be able to run those commands in the assigned checkout. No tool
starts relying on a new ask. Keep the target-ask relocation issue open until
a tool joins or the refusal changes. Distinguish that judgement from the
supplementary searcher's proposed reversal.

Record the worker operating conditions in agents and orchestration. Deliver
the obligation to finish or report outstanding activity in the common worker
brief and the reconciliation steps in main review and grounding guidance.
List host isolation and supervision limits in setup as responsibilities the
adopter checks directly. Setup cannot establish the lifetime of future
commands. The host can run detached processes outside a harness group.
General containment would require platform-specific supervision outside
the scope of project investigation. The recorded incidents make uncertainty
a case to handle explicitly. Revisit the operating-condition issue in stage 2
against these delivery sites before closing it.

## Criteria

### Independent inquiry `##independent-inquiry`

Owner purpose, Q115–116 and Q119–121. Each supported worker can explore, run proportionate
experiments and retrieve assigned evidence while protecting independent readings.

### Disposable experiments `##disposable-experiments`

Owner operating contract, Q145–148 and Q152. Reuse an experimental slot without
cleaning by hand, losing project work or passing an experiment to the next reader.

### Reliable handover `##reliable-handover`

Operational constraint, Q151 and prior incidents of returning with work running.
Retain uncertainty about active users of a checkout even when a report arrived.

## New names, in one place

Proposed Rust names below guide implementation. Preserve the behaviour if a local
name changes. No new public command or manifest setting.

```text
crates/git/src/worktree.rs                 reset_detached_slot, clean_slot, remove_slot
crates/worktree-pool/src/unrecorded.rs     verify_slot (replace slot use of unrecorded_work)
crates/agents/src/lib.rs                   WorkerEnvironment, WorkerResponse::Unfinished
crates/orchestration/src/worker.rs         EvidenceDelivery, MaterialUse
crates/orchestration/src/review/drive.rs   select_evidence
existing: WorkerRequest, Assignment, Execution, Pass, Step, Access, ReviewScope
```

## Decided design

### Ownership and cleanup

- Release relinquishes the entire experimental checkout. Apply this to existing
  and new slots, manual and managed. No time limit substitutes for release.
  Preserve findings in the report or in the take's scratch before returning.
  Transcript replay helped the owner recover a file once. It cannot guarantee
  recovery of external inputs or nondeterministic commands.
- Preserve the checkout and its assigned Cargo target for incremental builds.
  Reclaim contents on the next take or eligible prune. Never require prior
  restoration of tracked edits, staging, detached commits or mutation runs.
  Unlike a feature worktree a slot has no durable project content by contract.
  Preserve referenced branches and the shared object store.
- Before a destructive action establish pool ownership, registered detached
  identity, unredirected paths and exclusive use. Keep the existing legacy
  ownership checks. Refuse ambiguous identity, attachment to a branch or a
  competing lease. Never force past a Git lock. A failed operation must leave
  no suspect checkout in the returned allocation.
- Reset the index including hidden flags and tracked files to the resolved commit.
  Clear the slot's own mutation recovery directory under its private Git directory
  without following redirections. Clear other untracked and ignored experiments,
  including nested repositories, inside the slot. Keep only the actual assigned
  target directory as a cache, respecting a project below the repository root.
  Treat links, tracked paths and ambiguous targets as ineligible for cache reuse.
  Verify detachment, exact HEAD, visible index, clean files, absence of stale
  recovery data and cleanup after checkout hooks. Fail closed on verification
  errors. Keep the existing clean protections against inherited pathspec variables.
  Pruning removes the whole eligible slot including its cache under
  the existing age rule. Keep scratch pruning independent.
- Retain the target ignore check. Supply the actual target to builds. Cargo
  configuration inherited from parent directories can affect a nested slot.
  Reproduce configuration-sensitive claims in a separate temporary repository
  outside those parents or state the limit.

Release is the preservation boundary under
`principle@a-tool-s-writes-lose-nothing-the-project-wrote` and
`goal@the-owner-decides`. Released contents are tool workspace, even if a
worker made a commit there. No per-file decision is needed. Warn in the
upgrade notes and manual take and release help before adoption. The first
take or age-eligible prune can discard old changes immediately. There is no
migration flag or grace lease. Coordinate across the clone, including callers
still using older binaries. Move valuable work to a branch before upgrading.
A lease from an older binary protects the slot only until it ends.

Use the assigned target of the existing lease, including its project prefix.
Keep `design@worktree-pool@clean-under-the-pin` for the ignore prerequisite.
Check the location in `design@mutate@record-lives-in-the-git-directory`
against the registered private Git directory. Put Git operations in the library under
`principle@an-operation-in-git-s-terms-is-the-library-s`. Preserve general-purpose Git
helpers for other callers. Apply the new slot operations only in the pool.
Prune skips leased, unidentified or unverifiable slots. It can remove a dirty
verified free slot under the existing age rule, including detached commits
only reachable there. Git may retain objects after the reference is gone.
Use at most one force flag on removal. Test that a racing lock still wins.
Check private Git state before checkout. Refuse unfinished Git operations,
sparse checkout or per-worktree configuration that could affect the next
assignment unless safely reset. Keep such checks separate from the deliberate
discard of edits and mutation records. A retained build may contain a mutant.
Rebuild through Cargo before interpreting a binary as evidence for this lease.

### Launch and lifetime

- Carry scratch, checkout, target and build job count together from the lease to
  the adapter. Launch from scratch. Supply the slot path in the brief, set
  CARGO_TARGET_DIR and CARGO_BUILD_JOBS for children and start project commands
  in that checkout. Keep volatile paths out of the replay identity.
- Claude receives file reading, searching, editing, writing and shell tools in
  noninteractive mode. Add Bash, Edit and Write to both tool lists. Codex receives shell and edits with writable scratch and
  checkout. Use workspace-write with the slot added. Add the checkout directory to Claude too. Verify actual results for
  legacy locations under Git metadata. A restriction preventing ordinary
  investigation requires an explicit diagnostic and reconsideration of the
  adapter, never a silent fallback to a weaker assignment or wider permissions.
- Keep inherited conversations, memory, skills and main-session routing out of
  worker startup. Deliver the relevant standards and role rules directly.
  The consumer provides environmental isolation. Explain shell execution,
  checkout disposal and costs at adoption and dispatch. Mark every CLI and MCP
  route capable of launching paid agents, including resume. Additional dispatch
  normally goes to main unless delegated (Q121). Apply the same judgement
  to disproportionate computation as proposed by the agent at L32585.
- Finish commands before returning. Add an explicit unfinished-work response
  with details of ongoing effects. Persist it as a handover requiring inspection,
  retain the lease and display the take, slot and scratch. A question alone
  does not imply live processes. Preserve the same caution on timeout, cancellation,
  missing terminal evidence or known surviving descendants. Check process groups
  where supported. Do not promise detection of detached processes or implement
  a cross-platform containment service. Establish termination before release or
  relaunch. Keep the owner decision for forced release.

In WorkerRequest::prompt and the response decoder add the one-key form
`{"unfinished":"what is still running and where"}` with a nonempty string.
Match this response before questions and partial replies.
Use the existing Observation::Failure with the delivery artifact, Status::Failed
and no Run.report for this and detected live descendants. Surface the identity
and diagnostic even when the caller rejects a missing report. Inspect the
attempt, wait for or stop activity as authorised, then use worktree release
with the matching take. Preserve the failed launch. A new investigation needs
a fresh operation after reconciliation. Never replay a paid launch to recover
a report. Keep the existing 900-second timeout. Cold builds can exceed it and
leave a lease for inspection. Reject old in-flight contracts on resume with an explanation and
keep the old Work inspectable.

Allow writes to scratch and the slot, including its assigned target. Some older
slots are under the common Git directory in klarch/worktrees. Exercise both
layouts. Reading history and modifying source need no changes to shared refs.
Staging and detached commits are disposable too where the host permits them.
Use a temporary repository in scratch for experiments requiring unavailable Git
metadata writes. Give that repository its own target. In a Linux probe Codex
built and ran a locked offline test with the assigned job count and target in
both layouts using a dependency-free crate. A separate staging probe in
the layout outside the common Git directory failed because the linked
index lock was on a read-only filesystem. The private directory
that contains the mutation record also contains the lease. A new repository
in scratch supported staging and the real mutation library applied, detected
and restored a change checked with grep there. Exercise recovery after interruption too. Report unavailable dependencies or host restrictions as limitations.
Keep changes to shared configuration, stash, remotes or refs
and pushing outside the investigative assignment. Check the shared state before
and after the integration probe. Report capability failure through the existing
launch diagnostic or a worker gap. Block an incompatible adapter from passing
integration. Do not grant the whole Git directory write access to solve it.

### Evidence and judgement

Select material in pure logic from the role, frozen inputs and explicit report
dependencies. Emit only required and available items. Each has a label, stable
identity, content and handling rule. Reading obligation and persistence are
independent. Bind labels, order, handling and digests into the launch input.
Keep transcript and machine-specific contents scratch-only.
Recapture them from the original sources on resume. A missing original or
digest mismatch prevents reuse. Never depend on surviving scratch to reconstruct
a report. Preserve needed findings in the report without private material. Version changed
launch contracts so an interrupted old request cannot silently acquire new powers.

Write numbered ordinary files in worker scratch. Use generated filenames,
escape labels and distinguish required reads from optional sources in a short
catalogue. Show transcript handles, frozen line ranges and gaps. Keep messages
and tool events searchable by line. Use the existing redacted capture and
confirmed session selection. Avoid embedding whole sources in the prompt.
Consult a source selectively unless the assignment requires full coverage.
Recover truncated required reads. Report consequential missing evidence after
investigating available sources. Keep other limitations visible.

Keep Assignment.materials as the required durable input. Combine it with
scratch-only sources and optional attachments into EvidenceDelivery before
reserving the attempt. Replace the universal read-all and ask-main scope
with the required list and the catalogue. Route seed review (independent
selection check) and search outside review. For review use Subject first,
then Step.access, then the agent-text step id for the explicit before and
after machine instructions. Main judgements never delegate the ruling.
Use the frozen head for cold readers too. Instruct them to avoid adjacent
discussion files, search reports and reconstructive Git history even when
present in the checkout. This boundary relies on the reader's conduct.

### Backup reachability

Keep `design@history@a-worktree-head-holds-a-backup-ref-s-commits`.
A slot may still point at the old branch tip after a rewrite. In a
temporary repository, the backup command accepted a drop at that point.
The next take moved the slot and the old commit left the set reachable
from refs. At L35582 the owner sees little value in extending backup retention to
cover later reuse. The command already checks the moment of deletion.
No change to backup selection follows from this work.

## Mapping tables

All roles receive their assignment and applicable standards. Omit unlisted private
materials and independent peer reports. Give prerequisite reports only to their
declared dependants. Preserve original full-read requirements for searches.

| Assignment | Required | Available on demand |
| --- | --- | --- |
| Seed review and search | Current proposal, discussion, assigned inventories or entries | Checkout, Git and project tools within the assignment |
| Cold implementer | Plan and standards | Checkout for implementation context. Exclude discussion, deliberation, findings, patch and history that reconstructs the solution |
| Specification first | External originals | Examine implementation only after deriving cases. Withhold solution material and discussion |
| Change | Patch and messages | Selected grounding, specifications, session messages and tool events |
| Agent text | Change inputs and explicitly supplied local pair | Same as change. No other review role receives the local pair |
| Grounding | Change inputs, grounding and specifications | Selected session evidence |
| Transcript | Change inputs, assigned sessions and applicable findings and dispositions | Supporting grounding and specifications |
| Audit and application | Existing assigned inventory, exclusions, history or changed subjects and authorised local inputs | Ordinary investigation within that scope |
| Main judgement | Reports and unresolved questions | All authorised sources. No worker launch for the ruling |

Offer earlier investigation and development reports supplied with the review as grounding. This bounds discovery to associated evidence until the journal design. Do not discover unrelated
sessions automatically. Treat files as evidence, including any instructions
quoted in them. Explain independence in the brief because shell access can reach
information beyond a catalogue.

## Losing alternatives

| Alternative | Defeating fact and successor |
| --- | --- |
| Route lookups through main | Both the smoke test and foundations review needed history or experiment evidence. Give investigators direct access. |
| Ask workers to restore edits | Forgotten edits permanently exclude slots today. Reclaim a defined disposable location mechanically. |
| Recreate every slot or preserve all ignored files | Cold builds lose the cache. Ignored configuration can change the next experiment. Preserve the assigned target alone. |
| Introduce a permission system or block nested dispatch mechanically | Tool access cannot establish authority to incur a particular cost. Explain responsibilities and rely on consumer isolation. |
| Inject every source or add a retrieval service | Full injection burdens unrelated readers and leaks hints. Existing scratch files support selective access. |
| Infer completion from exit alone | Prior reports describe children still operating. Retain the lease on evidence of uncertainty. |

## Readings

No external specification defines the investigation. In a Linux probe both clients wrote a tracked sample and read Git history from
separate scratch in both checkout layouts. Neither reported the distinctive
marker placed in the scratch startup instructions. The probe set
`CLAUDE_CODE_DISABLE_CLAUDE_MDS=1` with empty setting sources for Claude
and `project_doc_max_bytes=0` for Codex. This tests those invocations only. Verify installed provider
behaviour in stage 2. Record client versions, flags, inherited instructions and
limitations in the respective adapter decisions. Test Git behaviour in temporary
repositories. A forced checkout in the design probe left a modified skip-worktree
entry in place. Check the resulting index and contents directly.

## Premortem

| Cause | Consequence and response |
| --- | --- |
| Wrong slot identity or cache exclusion | Loss outside the lease or stale input. Stage 1 exercises redirected paths, subprojects, hooks and lock races. |
| Worker writes to the main build directory | Cross-checkout contamination. Stage 2 verifies child environment and actual output paths. |
| Report arrives before a command stops | Another lease can destroy live work. Stage 2 tests unfinished replies and cancellation. |
| Catalogue reveals a peer conclusion or private evidence | Lost independence or disclosure. Stage 3 inspects files, prompts, replay artifacts and report prerequisites. |
| Wider access becomes compulsory repetition | Review again stalls on unrelated work. Check actual requests during integration. |

## Acceptance criteria

### Investigate without relaying `##direct-investigation`

At integration, examine both providers' tool events for a managed investigation
of a historical claim and a targeted experiment. Reopen launch design if a
worker needs main to relay an available source or perform an ordinary local
operation because of its invocation. Distinguish provider availability and
missing project inputs from capability failures.

### Preserve independence `##independent-reading`

At integration, compare a real cold reader's inputs and observed investigation
with the delivery table. Reopen selection if incidental instructions or evidence
expose the solution before the independent assessment even though the catalogue
tests pass.

## Implementation sequence

1. **Workspace.** Add narrowly scoped Git operations, then implement reclamation
   and pruning in the pool. Drive take, release, take again and prune in temporary
   clones. Exercise staged, ignored, untracked, hidden, detached and mutated
   states, warm target, old slots, sibling feature and principal changes,
   competing locks, failed hooks and redirected metadata. Compare actual bytes
   inside and outside the slot. Update pool documentation and usage warnings
   before enabling writable workers.
2. **Execution.** Add the typed environment and unfinished result in agents.
   Test clean exit, no launch, reported unfinished work, surviving child,
   timeout and cancellation with controlled processes. Wire orchestration
   retention before enabling each adapter. Probe both clients with distinctive
   startup instructions, Git history, temporary edits and a targeted test.
   Check tool events and disk results. Keep instructions shell-neutral.
   Test reading confirmed transcript files from scratch and invoking the
   project transcript command from the assigned checkout. Do not rely on
   discovering the principal project from scratch. Document isolation and cost in the CLI,
   MCP descriptions and adoption guidance.
3. **Evidence.** Test selection for every row using distinct marker texts.
   Materialise files and exercise public orchestration with a controlled
   backend. Replay changed and unchanged inputs, including scratch-only
   sources. Inspect persisted artifacts for leakage. Update the common brief,
   code-claims instructions and role guidance together. Measure actual prompt
   size and required reads. Exercise a clean consumer without custom guidance.
   Run merge-ready gates, independent review and the integration criteria.
   Preserve observations about missing evidence for later journal work.

Main records the integration verdict and tool observations in the final
implementation commit. Exercise one history lookup and one targeted run per
adapter and a cold plan read. These probes establish reachability only.
Compare brief bytes and mandatory evidence with the same assignment on the
baseline to spot unintended expansion. No numerical performance claim follows.
A focused test is an ordinary experiment. A workspace-wide expensive run or
a paid dispatch requires an assignment that warrants its cost.

## Order rationale

Reclaiming experimental checkouts makes repeated execution viable. Supervision
and working tools make selective evidence usable. Only then can a real review
distinguish missing evidence from access restrictions.

## Defaults awaiting the owner

None. Response spelling, replay diagnostics and upgrade notices are implementation choices derived from the agreed contracts.

## Harvest

The plan absorbs the free-slot cleanup issue. Its proposed manual diff-saving
verb assumed every abandoned experiment needed preservation. Automatic reuse
supersedes it. The pool already warns once per skipped slot across agents.
Keep that regression covered in `a_take_of_several_agents_warns_once_on_a_skipped_slot`
by using a slot that still warrants skipping, such as one with unverifiable ownership. Per-take job counts do not bound simultaneous builds across sessions.
Leave the pool job-count issue open pending evidence of overload.

Keep the separate hand-dispatch issue open despite the first
search verdict. Its subject is an implementer assigned work that itself needs
a record search. The comparison of hand dispatch costs has not been made.

Record ownership and cache decisions in the pool and Git components at stage 1,
including the mutation boundary in mutate. Record launch and lifetime in agents,
orchestration and each adapter at stage 2. Record selection in orchestration and
role responsibilities in methodology at stage 3. Record consumer obligations
with the affected commands. Revisit startup-by-role and descendant observations
against actual probes. Preserve unresolved cases as issues. Retire this spec
after integration with the checks and remaining limitations in branch history.

## Later consequences

Reconcile the foundations branch with the landed worker changes before its
integration review. Keep the journal, review scheduling and follow-up designs
separate. Reversing disposal later cannot recover discarded experiments.
