# Integrate investigation and review with the handbook and retire Work `##workflow-integration`

This slice is the phase 6 checkpoint. It builds on the concurrent, resumable operations of
phase 2, the typed transcripts and passive journal of phase 3, the discoverable handbook of
phase 4 and the redesigned investigation and review methods of phase 5. It follows the
execution journal slice and the handbook slice and relies on their interfaces as landed.
The project foundations milestone owns the method text and register migration. This slice
supplies the drivers, transports and checks those methods describe, then removes Work.

## Builds

1. Complete the phase 2 investigation driver in orchestration as an ordinary synchronous Rust driver
   over execution. Use one operation for exploratory search and systematic examination and
   express the difference in the briefs. Accept ordinary text, references to existing
   documents and supplementary files from the main session. A question with no selected
   corpus reaches an investigator without a worklist. For a partition, write navigable
   scratch files with an inventory of subjects, titles, identifiers and locations and a
   searchable collection of the selected entries. Keep the question and the route to
   these files in the initial prompt without filling it with the partition.
2. Prepare a proposed distribution mechanically before paid dispatch. Show scope,
   assignment sizes and worker count. Let callers bound the total requested and the number
   running concurrently as separate limits. Return individual reports to the main session
   without an aggregating worker. Report which assignments returned, which are incomplete
   and the gaps workers named, separately from findings. A concrete operation that needs a
   classification per entry supplies its own file format and a validator shared by the
   worker's local check and the collector.
3. Retire the seeded expansion policy, mandatory verdicts, demand declarations and the
   `search-whole-for` rule machinery. Keep listing, showing, textual search, citation
   navigation in both directions, selection and partitioning available without any launch.
4. Complete the phase 2 review driver beside it, sharing assignment preparation, partitioning,
   evidence access, execution, reporting and continuation where that helps. Resolve the
   subject and any comparison to concrete commits for each assignment. Let the session
   choose assignments directly and replace the change classification from which
   former crates/methodology/src/review.rs infers mandatory reviewers. Accept an ordinary review
   with no scope file and a review of an existing subject at a revision without a diff.
5. Deliver the complete reusable role from the reviewed revision's committed handbook in
   the initial prompt, followed by the assignment and execution protocol from the invoking
   executable. Support project-defined roles and extensions of shared roles through the
   handbook's sources and validation. When a role is missing or unreadable, explain the gap
   before dispatch and offer an explicit alternative. Never substitute another edition.
   Preserve what each worker actually received with the exchange.
6. Assemble transcript review material with the owner-facing exchange in order and
   distinguished from tools, injected context and dispatches. Offer a compact inventory of
   worker assignments and outcomes with access to reports. Support partitioned and
   incremental reading with a route to earlier and later exchanges. Preserve uncertainty
   where the source is incomplete or attribution unclear.
7. Report execution status separately from reviewer text. Recognize `[klarch:question]`
   only on the first nonblank line of a final reply. Keep each conversation available for
   follow-up through native continuation and record the revision, comparison, role text
   and checkout of every exchange. Tell a returning reviewer which instructions changed.
8. Retire the dedicated multi-stage audit orchestration in
   former crates/orchestration/src/review/audit.rs. An audit uses investigation and review over
   existing subjects, including a request to examine a whole declared scope.
9. Expose both operations identically through CLI and MCP. Separate starting, waiting,
   inspecting, answering, continuing and cancelling. Lookup of an operation, report or
   earlier exchange never launches a worker. Let callers discover recent operations of the
   current session when a response with an identifier was lost. Bound MCP waits and allow
   a longer background CLI wait. Ending a wait leaves the operation running. Keep the paid
   launch notice on every tool that can launch, as `path@cli@src/cli/workflow/server/schema.rs`
   tests today.
10. Remove the Work tools and commands `record`, `verify`, `resolve`, `orient`, `guidance`,
    `inspect`, `ground` and `resume` with their argument types and the `work` field of the
    response envelope. Replace former crates/cli/src/cli/ground/verify.rs with paths that need no
    Work. Run the checker and commit checks directly on any selected tree. Static guidance
    lookup gives way to reading the handbook.
11. Delete the work crate once no caller remains. Leave earlier Work data on disk untouched
    and never read its obligations as queued operations. Before the new executable uses
    the pool, report any outstanding workers and leases left by the old store.
12. Bring help, tool descriptions, diagnostics and the generated handbook into agreement
    with the remaining command surface. Coordinate any wording change in the methods with
    project foundations.

## Claims

- Feed a review transition a question and a completed report in either order. The
  independent report stays visible and neither order relaunches the questioning worker.
  Supplying an answer yields the requested continuation for inspection without running it.
- Run investigators A, B and C at capacity two. A asks a question while B runs and C takes
  the released place. Stop and restore the coordinator while A waits. B and C remain
  available and answering A continues that conversation alone. A failed validation leaves
  a usable draft with its diagnostic and requests no paid launch.
- Dispatch a review at A with unrelated edits in the invoking checkout. Move that checkout
  to B while the reviewer runs, then send a targeted follow-up at B in a replacement slot.
  Each exchange records the expected revision, comparison, role text and checkout. The
  report against A survives and other completed reviewers are left alone.
- Change a shared reviewer between A and B. Using B's executable to review A delivers A's
  committed brief. Reassessing at B delivers B's brief and names the change. The role
  portion of a captured prompt equals the generated handbook document for the same inputs.
  Assignment material never appears in the committed handbook.
- Marker recognition ignores unmarked prose, markers quoted in code or later in a report and
  tool output. It signals a question accompanied by findings and exposes an empty marked
  reply or a damaged annotation as ambiguous. Every original reply remains retrievable.
- A correctly delivered reply followed by an execution error shows the reply and the
  failure together. A clean exit with no reply stays distinguishable in CLI and MCP views.
- Reading a report after a lost response performs no launch. Two identical new briefs
  produce two investigations. Recovery of an identified request reuses its identity.
- A partitioned preview reports scope, sizes and worker count with no launch and no paid
  confirmation round. Ending a wait leaves workers running. Cancellation is a separate call.
- A fresh session completes a planning change and a code change with no journal command and
  no Work. A merge preview with no session attachments succeeds, and reviewers still find
  the reports and transcript evidence they need. No workspace crate depends on the work crate.

## Fixtures

Exercise drivers first over constructed inputs and typed events, then with controlled stand-in
processes and a real leased checkout. Keep selection, validation and aggregation testable as
ordinary functions. Use the existing per-report check and ordered combination in the query
library as a test case for the programming model without its old selection or reporting policy.

Repeat the trial of three conversations with a disconnected caller. Collect a partial answer,
continue A and interrupt C while B runs. Prepare another assignment with a filesystem operation
on the results, then reconnect and verify what can still be collected. Try the cross-activity
example where a reviewer's reproducer is copied into a new attempt's scratch to test a repair
at a changed revision. Keep both observations.

Compose small project fixtures with the existing helper for selection and partition tests.
Use real Git trees for revision resolution and edition selection. Use real work on the
foundations migration as the trial of cost and failure handling. Prepare a prompt for a fresh
session where familiarity would obscure whether a newcomer finds the right capability.

## Audit subjects

Read former crates/orchestration/src/review/drive.rs, former crates/orchestration/src/ground/drive.rs,
former crates/orchestration/src/review/report.rs, former crates/orchestration/src/worker.rs,
`path@cli@src/cli/workflow.rs` and former crates/cli/src/cli/ground/verify.rs before replacing them.
The current review type owns a Work and continuing reloads the original request. Replacing the
command surface alone would keep that unit of progress.

Inspect `path@transcript@src/command/review.rs` for the separation of tools from other events.
Recheck the adapter fix in commit 5d7cc192e and its regression test before relying on that path.
Recheck the fourteen issues recorded in 99c5adced (corrected in 4f3025769) against the new tools, including the
stalled review. Inspect the worker briefs and help text an agent actually receives, beyond the
main methods.

## Fails alone on

A join that waits for every worker to succeed strands a question that must be answered before
the group finishes. A transport that parses prose to find a question or a continuation can
trigger effects from quoted text. A reviewer handed the invoking checkout's edition reviews
under instructions the revision never had. Removing Work before its last caller moves leaves
commands that compile against nothing. A check that still demands a Work identifier passes
unit tests while blocking every fresh session. A long MCP wait blocks inspection and
cancellation from the same client.

## Premises that expire

The execution, journal and handbook interfaces are those landed by the preceding slices.
Recheck harness behaviour observed with Claude Code 2.1.347 and Codex CLI 0.179.0 before
relying on version-sensitive details. The default of 20 concurrent workers is the owner's
starting preference without measurement. The MCP server handles calls serially today. The
method text delivered to workers comes from phase 5 and is reconsidered in phase 7, so
compare the delivered briefs again after that revision. Judgements about whether the original
reviewer is best placed to reassess a repair remain to be tried in practice.
