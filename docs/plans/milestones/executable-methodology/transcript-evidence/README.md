# Slice 7 — Keep Claude behaviour while separating transcript evidence

Read `milestone@plans@executable-methodology` first. Follow its “How the work is done”.

## Builds

1. Capture the existing Claude fixtures through the command binary, including list, search,
   show, JSON, line bounds, branch filters and redaction. Split the transcript binary tests
   by discovery, classification and output before adding cases. Keep shared builders in support.
2. Extract a backend boundary around discovery and decoding in `path@transcript@src/reader.rs`.
   Move Claude directory selection, chain reconstruction and labelling behind it. Keep
   corpus relationships in a separate module. Preserve original session coordinates.
3. In `path@transcript@src/command.rs` separate `root_filter` and `read_project` from `header`
   and `print_entry`. Feed a single ordered stream to list, search and show. Retain one
   redaction boundary for every string the redacted command emits, including errors.
4. Compare the old and new results over the same fixtures, then expose the evidence needed
   to distinguish an attempted action from a result. Document unavoidable differences before
   enabling a second provider. Exercise the inventory tool against the adapter.

## Claims

- Compare decoded events and user-facing output for the Claude corpus before and after the
  move. Relabel an injected summary as owner input to demonstrate the owner filter catches it.
- Match bounds on the raw owner's message before redaction. Put a synthetic private path
  in that message, an attached child, a header and a failure. Move the redaction step before
  matching or omit one output site. The fixture must catch each defect.
- The same chronological subset survives the split at a clear, a fork and a compaction.
  Attach a child to the wrong parent and require a failure. A partial write or an unknown
  event must yield a visible gap. Remove the warning to demonstrate the negative control.

## Fixtures

Keep the existing Claude mock histories. Include queued input, a question answer, a shell
command, interruption, a dispatch with identical text to a later user message, a partial
tool result, a fork and a nested report. Use invented private terms for redaction tests.
Preserve existing CLI spelling and examples while only one reader is live.

Split the tests in a move-only commit before changing fixtures. Keep cases spanning
verbs together by behaviour.

### Persisted tool results

Include a Claude tool result beginning with `<persisted-output>`, a size and a “Full output
saved to” path under the session's tool-results directory, followed by “Preview (first 2KB):”
and the preview. In every header for the selected sessions, name each such cut and its path
under `design@transcript@cut-text-reported`, even when tool bodies are hidden. Redact the
path on redacted output. Compare a complete result, an excluded session and a command that
merely prints similar text. Keep the preview visible with tools enabled.

At the 2026-11-14 intake, the full display of session 2a29314b named one ordinary truncation
and omitted a persisted block from its header. The block itself appeared with tools enabled.
A local scan of top-level Claude transcripts found 84 persisted results, 82 from Bash and
two from WebFetch. All 106 path mentions pointed inside session directories. At the
2026-11-07 intake, three reports reached the session as previews. The reviewer found a
major finding in one full report. Which tool delivered those previews remains uncertain.

Do not assume the full file survives as long as the transcript. Before considering automatic
inclusion, measure retention and revisit the reading boundary in
`design@transcript@transcript-directory-resolution`. Preserve the distinction between
a missing file and a complete result.

## Audit subjects

Read `path@transcript@src/reader.rs` from `transcript_dir` and `project_files` through `Label` and
`Corpus`, `path@transcript@src/command.rs`, its redaction code, the CLI option mapping and
tools/xtask's transcript inventory. Read the transcript reviewer, planning procedure
and retrospective reporting instructions with the output open.

## Fails alone on

A Claude-only result changes with the adapter but no second backend present, or a displayed
message loses its source coordinate.

## Premises that expire

There is one backend during the differential test. Keep that test runnable with the Claude
backend selected after introducing Codex.

## What is already decided

Preserve `design@transcript@transcript-runs-whatever-the-declared-harness`,
`design@transcript@show-bounds-by-the-owner-s-typed-text`,
`design@transcript@transcript-format-tolerated-and-reported`,
`design@transcript@from-and-to-match-the-raw-text`.
Rewrite `design@transcript@show-redacts-private-data` to cover errors in redacted mode.
A diagnostic can enter a tool result or stored report even when emitted on stderr.
Keep raw matching before redaction. Update `design@knowledge-architect@transcript-crate`
and `design@transcript@transcript-command-reads-any-project` for adapters while preserving
the command in every project binary.
Scope `design@transcript@transcript-session-split` and
`design@transcript@subagent-file-attached-to-its-dispatcher` to their Claude evidence.
Keep the existing Claude classification in `design@transcript@transcript-labels-in-code`.

### Characterise the reader before changing it

Compare the existing Claude results before changing any classification. Then test each
intentional difference separately. A recognised noninteractive `claude -p` prompt has an
unattributed origin. Keep it distinct from both an owner turn and an unknown event.
For `--containing`, show linked fork and continuation handles without attributing inherited
text to the later author. Count cuts only for selected sessions and fields in which the
harness reports a cut. A command printing an identical marker is the negative control.

### Decisions to check at harvest

Revisit each premise below. Retain the rule wherever the reason still holds. Numbers name
current citing files to check alongside the decision. A dash means no other literal citation
in the scanned Markdown outside issue records and indexes. Repeat the lookup at execution.

| Record | Change to assess | Sites |
| --- | --- | --- |
| `design@transcript@transcript-session-split` | Scope the measured split and compaction rules to Claude and establish Codex session boundaries separately. | 3, 4 |
| `design@transcript@subagent-file-attached-to-its-dispatcher` | The common relationship model must extend the Claude file and dispatch metadata rule with Codex evidence and account for unattached children. | — |
| `design@transcript@transcript-labels-in-code` | Adding Codex event mappings extends the ordered Claude mapping. Preserve field priority and prevent quotations from changing attribution. | 1, 3, 4, 5 |
| `design@transcript@transcript-format-tolerated-and-reported` | Extend known event sets and omission reporting beyond Claude chain lines while keeping unknown values visible and nonfatal. | 2, 4, 5, 6 |
| `design@transcript@cut-text-reported` | Visible omissions across harnesses require extending the Claude marker rule while retaining source locations and distinguishing cuts from reader gaps. | 4 |

1. `path@agent-skills@docs/design/owner-and-intent.md`
2. `path@agent-skills@docs/design/retrospective.md`
3. `path@agent-skills@docs/design/reviews.md`
4. `register@transcript@design`
5. `register@transcript@rejected`
6. `path@knowledge-architect@docs/principles/the-checker.md`

## Decided design

### Evidence behind the four changes to Claude output

- `design@transcript@transcript-labels-in-code`. The SDK
  origin identifies a known input channel but cannot identify its caller. Display an
  unattributed prompt without an unknown-format finding. Keep the warning for unknown
  shapes.
- `design@transcript@transcript-session-split`. A shared opening
  message can lead to divergent outcomes. Show the related handles in both directions
  where the derivation is known. Merging would hide which branch received a later
  instruction. Keep the split and let the reader choose the continuation.
- `design@transcript@cut-text-reported` now distinguishes possible quotations
  from harness omissions. Session filters also select the notices. Warnings
  about failures that could prevent selection still cover the input.

### Evidence belongs to the event

A session carries its harness, opaque source identity, project and branch evidence,
parentage when known and ordered events. Each event carries a source coordinate, its
content, provenance, completeness and any relation to a dispatch or call. Retain the
native event identity where present. Keep the public view independent of provider storage.

| Evidence | Common interpretation |
| --- | --- |
| Attributable user action | Owner input with its original subtype and words |
| Generated response | Agent message, with visibility unknown unless established |
| Agent invocation | Dispatch and child relation when supported |
| Harness context, summaries and delivered reports | Injected material with kind |
| Tool request or result | Tool event with direction, identity and outcome when known |
| Unclassified, missing or cut material | Preserve the available text and report uncertainty |

Owner filtering uses positive evidence. An unknown event never becomes approval. Absence of
a result leaves the outcome unknown. A label shared with owner text in a provider's protocol
does not by itself prove who wrote a message. Preserve the choice to include tools and the
separate choice to expand text. The reviewer can inspect action evidence without putting it
into the transcript committed with a plan.

## Harvest

Record `thread@executable-methodology@transcript-model` in the transcript design. Split the
common query contract from Claude storage rules. Update the crate purpose, inventory and
redaction references where the extracts move. Preserve the rationale for transcript review
under `design@agent-skills@transcript-reviewer-agent`.

### Claude characterization before classification changes

Keep the shared labels and entries in `path@transcript@src/reader.rs`.
Discovery, decoding and the chain rules now live in
`path@transcript@src/reader/claude.rs`. Session and child relationships
live in `path@transcript@src/reader/corpus.rs`. The inventory tool compiles
the same files through the reader module.

Does this move change existing evidence? Captured exit status, standard
output and error from the original binary on the ten fixture directories.
For each, run list, JSON list, branch, containing and all-projects filters,
owner search, full tool search in JSON and branch search. For each listed
handle add plain show, full JSON with tools and children, lines 2 through
7 and redacted show with tools and children. All 220 comparisons matched
after the move, including 37 negative results. The 39 binary cases and
10 redaction cases also passed after the move-only test split. The
maintenance inventory over 4,862 files matched byte for byte. It reported
31 top-level user lines with no field placing them, versions 2.1.337 and
2.1.347, each carrying promptSource and turnOrigin. Presence alone
does not identify the values or establish who sent the prompt.

### Claude evidence after the split

Harvested `thread@executable-methodology@transcript-model` in
`design@transcript@transcript-command-reads-any-project`. The two live
fork records both linked a copied run to the continuation by parent uuid.
Listing all projects returned two links in each direction. The test
keeps an earlier root of the same id separate. Mutation probes caught
a clear treated as a fork, a wrong parent, a summary counted as an
owner message, children attached to the wrong run and a suppressed
malformed-line warning.

The same 220 invocations now differ in tool JSON and cut notices.
Known SDK input and linked forks have separate fixtures. The survey
including children found 2,965 persisted previews. Of 84 older markers
58 were retained and 26 indicated possible cuts. A first pass missed
real report endings with usage and diagnostics after the result.
Check the closing result tag inside task notifications even when
those fields follow.
