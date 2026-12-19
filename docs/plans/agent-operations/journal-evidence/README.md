# Keep a passive journal over typed transcripts and preserve selected history `##journal-evidence`

Read the milestone `plan@plans@agent-operations` first. This is phase 3 on the joint
branch. It relies on the phase 2 execution slices for operation, conversation, exchange
and attempt identities, the conversation binding, the execution identity in each worker's
environment and the local-state crate that locates a project within its clone and
publishes immutable bytes. Phase 4 relies on this slice to recover a delivered assignment.
Guidance on what deserves preservation belongs to `plan@plans@project-foundations`.

## Builds

1. In `path@transcript@src/reader.rs` and both provider readers, decode typed observations
   before any formatting. Today `Label` folds role, actor and presentation into one value
   and `Entry` carries preformatted text. Represent sources, actors, positions, events and
   relationships. Give missing information and an incomplete live tail explicit values.
   Keep tool arguments and results in their recorded form where the source has them.
   Separate the recorded role from what is known about the actor, since a native user
   message may carry an automated assignment. Distinguish a historical answer, a
   harness-generated message and a second rendering of one answer in another event type.
   A compaction summary only points to an exchange. A tool call without a result
   establishes no outcome. Render `klarch transcript` list, show and search from this
   model. Keep Git as the crate's only internal dependency.
2. Read a growing file without consuming a partial final record. Leave an undecodable tail
   pending and show the completed event once after the next write. Show a malformed
   complete row as a gap and report a file that ends permanently mid-record. Check source
   identity before reusing a position after replacement or truncation. On demand, show a
   running worker's recent messages and tool activity, the exchange where known and a
   position for the next read. Hold no database write lock across a wait. Distinguish an
   unavailable transcript from one with no new events.
3. Add the journal crate with one local journal per clone across its linked worktrees.
   Locate it through local-state so that two projects in one repository stay distinct.
   Keep its schema with the journal. Store original observations apart from disposable
   indexes and derived views. Refresh indexes on demand and allow full rebuilds. Retire
   nothing automatically. A report enters the journal as the journal's own reference to
   the artifact execution already published. Releasing the execution record then leaves
   the journal copy without duplicated bytes. Start with retained bytes. Reclaiming shared
   bytes must account for both owners and any publication in progress.
4. Give each meaningful invocation a local identity. Several can share one shell call.
   For the CLI capture arguments as received, relevant input and the output and diagnostic
   streams separately. For MCP capture the tool name, arguments and tool result. Exclude
   unrelated shell state and protocol traffic. Record known write failures. A successful
   write establishes nothing about what the model read. Add no receipts to ordinary output.
5. Let each capability contribute its observations while it holds typed inputs and
   outcomes. The shared delivery code attaches the actual response to the same invocation.
   A central list of CLI commands would duplicate each operation's knowledge and miss
   other interfaces.

   | Source | Contribution |
   | --- | --- |
   | Search or review | Scope, selection, assignments, exchanges, reports and combined result |
   | Worker guidance | The assignment actually delivered, including dynamic inputs |
   | Documentation query | Query and result |
   | Continuation | Link to the result and the portion returned, without repeating it |

   Leave journal and transcript consultation, help, polling and waiting out of capture.
   A new report learned through polling is still recorded.
6. The runner saves a correlated answer to execution first, then offers the journal a
   reference under the observation's identity, even with nobody waiting. Later collection
   from execution fills a gap under the same identity. A journal failure leaves the
   operation usable. A journal observation never authorizes a retry.
7. Keep project, session family, actor and tool call as separate associations. Use
   reliable harness identifiers and the inherited execution identity. A nested process
   with that identity links to the execution without proving which descendant called.
   Mark confirmed launch relationships apart from inferred ones and refine them as
   reliable identifiers appear. Leave ambiguous observations unresolved. Never match by
   similarity or checkout path. Preserve manual invocations that have no session.
8. Expose journal list, show, search and note on CLI and MCP through one implementation.
   Show gives each related item a short description and a usable identifier. Search takes
   text, regular expressions and typed filters. A note takes text and optional sources
   such as an earlier exchange or a saved artifact, with no later disposition. Make the
   links from shell call to invocations, assignments, report and native conversation
   traversable from whatever survives. Default to the current session family and require
   explicit selection for other sessions and sessionless observations. Keep the transcript
   verbs for sessions outside journal coverage, sharing model and rendering.
9. Fix a default scope for each review at dispatch and allow explicit access to later
   activity. Expose gaps in native positions. A source discovered later stays discoverable
   without counting as material available at dispatch. Applying the scope copies nothing
   and stops no observation. Give reviewers paths to original reports.
10. Add selection, export and redaction into a directory such as
   `path@elsewhere@example-project/.knowledge-architect/history/2026-12-19-worker-execution/`
   with a README on subject, circumstances and contents. Export readable Markdown keeping
   attribution, source positions, questions, qualifications and corrections. Include tool
   calls selectively and make omissions and gaps visible. Reuse the existing redaction.
   Screen under project publication policy with no approval ceremony. Document committing
   the directory, removing it in a later commit and keeping both through integration.
   Document retrieval with `git log --diff-filter=A -- .knowledge-architect/history/` and
   `git show COMMIT:PATH`. Add no automatic historical index or durable link to an exchange.

### Collecting after a crash

The executable connects execution and journal through their typed
interfaces. Execution never needs to open the journal. Journal never
reads execution tables directly. On later collection the application
can re-offer a saved result by identity. Test losing execution access
by withholding its store in a fixture after collection. There is no
production deletion command in this slice. Future maintenance must
reconcile pending offers or make the remaining gap explicit before
dropping the last recoverable copy.

Preserve invocation time, working directory, checkout, distribution
version and explicit session or worker identifiers where available.
These support manual investigation without silently attaching a call
to a guessed session. Keep the actual prompt, including role bytes,
role revision and source, protocol and dynamic inputs. The handbook
establishes availability of ordinary methods. Reading them directly
creates no journal requirement.

Keep historical exports outside ordinary citation checking. Exercise
an export quoting a retired reference in the commit that introduces
it and in a range after compatibility ends. Check the same citation
in maintained prose to ensure the exemption stays local.

## Claims

- Feed each reader a record split across two writes, a malformed complete row, a
  permanently truncated end and a replaced file. Each event appears once and each gap is
  visible. A Codex MCP call keeps arguments and result that the current rendering drops.
  A Claude interruption message reporting an unknown outcome stays harness-generated. One
  Codex answer in several event types remains one answer.
- Pipe page one of a three-page search through head. The operation result holds every
  page, the invocation response records page one and a later continuation links without
  repeating. A closed output stream leaves a recorded write failure.
- Run two sessions issuing identical commands in one checkout, a native child sharing its
  parent's session identifier and a manual invocation between them. Check default
  visibility and explicit retrieval before and after a transcript supplies identifiers.
- Withhold the execution store after collection, then lose the native source. The journal report survives
  with one copy of its bytes. Crash between the execution save and the journal offer.
  Collection records one observation. Two independent identical answers remain two.
- Make the journal unavailable. An ordinary review still finishes.
- Scope a review with an early report, a reviewer delayed behind a build and a transcript
  found after both start. Neither reviewer's default scope includes the other's findings.
- Exercise a whole change with no journal command from the main session. A reviewer finds
  each full original report, including sections a paged verdict would omit. Repeat after
  a rebase, a failed launch in another checkout and a later session inspecting an id.
- Reconstruct the index from journal entries and compare it with the maintained one.
  A deliberately corrupted index entry must fail the comparison.
- Export, commit and remove a history directory on an integrated test history. The files
  stay out of the current tree and both Git commands recover them.

## Fixtures

Use constructed Claude and Codex files in temporary homes, the phase 2 stand-in worker and
temporary repositories with linked worktrees and two projects. Include a native user
message carrying an assignment and an answer repeated across event types. Avoid
dependence on an authenticated harness.

## Audit subjects

Examine attribution, omissions and loss of source material. Check that no rendering
attributes a position to the owner without the original exchange and that a request is
never presented as an effect. Read `design@transcript@transcript-labels-in-code`,
`design@transcript@transcript-format-tolerated-and-reported` and
`design@transcript@redaction-refuses-before-printing`. Confirm that no operation needs the
journal or a development task to run and that execution keeps enough to reconcile attempts
without it. Inspect an export for hidden gaps and for text that could read as instruction.

## Fails alone on

Capture keyed on a CLI command list silently misses MCP calls. A journal of formatted text
loses tool arguments the transcript retained. Recording journal reads among the events
under investigation recursively duplicates results. Each shows in a single fixture.

## Premises that expire

Harness observations come from Claude Code 2.1.347 and Codex CLI 0.179.0 on Linux. Claude
Bash shared one session identifier with a native child, Claude MCP also supplied a tool
identifier and Codex exposed shell and MCP call identifiers. Nested launches could inherit
unrelated parent identifiers and redirected output lost printed receipts. Recheck before
relying on them. A prototype indexed about 102 MB of one session with about 3.6 MB of
offsets, kinds and identifiers. Measure the real representation before optimizing. Taking
one journal position before the first member of a review group is one possible scope
mechanism. Broad cross-session discovery, sharing, advanced retrieval and automatic
retention remain deferred.
