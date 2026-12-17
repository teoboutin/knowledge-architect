# Slice 8 — Read Codex sessions alongside Claude sessions

Read `milestone@plans@executable-methodology` first. Follow its “How the work is done”.

## Builds

1. Establish an evidence matrix from the installed Codex app-server schema and a private
   comparison with known exchanges. Use `codex app-server generate-json-schema` in scratch.
   Compare the stored conversation with the history API without resuming or sending a turn.
   Record the CLI version, probes and observed limits in the transcript grounding home.
2. Implement the Codex backend at the boundary proved in slice seven. Exercise discovery,
   decoding and parent linkage independently. Prefer the documented interface where it
   supplies the required evidence. Record any need to read local session records directly
   against a specific omission and test the narrow reader on that shape.
3. Merge candidate sessions into the common queries. Keep source identity before filtering
   and handle generation. Bind searches to the requested project and branch. Refuse an
   ambiguous handle with enough information to choose. Extend inventory and redaction.
4. Exercise planning and transcript review against a mixed branch in a disposable project.
   Only release an affirmative support claim after the final slice's evidence check.

## Claims

- Retrieve a session started below the checkout and one started from a feature worktree.
  Use an unrelated sibling with the same basename as a negative control. A single exact
  root filter must fail the first case. Include deleted worktree paths and both pool layouts.
- A session with multiple turns, repeated words, an answer, a tool call, a child and a
  compaction produces ordered evidence. Compare pagination with a single complete fixture.
  Duplicate a page and drop one result to expose missing deduplication and gap detection.
- The same short identifier on both backends cannot silently choose a session. Switching
  the manifest to an empty list leaves discovery unchanged. Disable one reader and check
  the other remains usable with the failure visible.
- Keep a synthetic private marker out of every redacted output including a malformed input
  error. A backend passing a raw diagnostic straight to stderr must fail the test.

## Fixtures

Use sanitised shapes derived from the probe, including absent parent identifiers, missing
branch metadata, a refusal, a queued instruction and an injected copy of an earlier owner
message. Add one fixture using only an older Claude history and one with no Codex installation.
Do not place real personal session data in a test.

Check both branch verbs from an arbitrary linked worktree outside the pool and with a
deleted Windows checkout path. Preserve uncertainty when no branch can be established.

## Audit subjects

Read the common evidence contract, `path@transcript@src/command.rs` functions `list`, `show`,
`search` and `root_filter` and the transcript CLI arguments. Check the current protocol at
https://learn.chatgpt.com/docs/app-server and the generated definitions for thread listing,
turns, items and child links. Confirm the filters include the relevant child sources and
that a projected conversation retains the distinction between an injection and user input.

## Fails alone on

A known Codex owner message cannot be recovered exactly or a mixed query silently selects
a different session with the same prefix.

## Premises that expire

An experimental API may omit evidence or change with the installed version. Keep schema
and fixture checks separate. Reassess the backend when an inventory or review finds an
unclassified event. Disclosure of a gap does not satisfy a missing mandatory capability.

## What is already decided

Extend `design@transcript@transcript-runs-whatever-the-declared-harness`. Rewrite
`design@transcript@transcript-directory-resolution`, `design@transcript@one-handle-per-session`
and `design@transcript@branch-sessions-by-git-branch-or-worktree` for multiple sources.
Update the library README, CLI help, inventory, planning, review and retrospective consumers.
Keep project scope by default and the existing explicit all-projects boundary.

### Decisions to check at harvest

Revisit each premise below. Retain the rule wherever the reason still holds. Numbers name
current citing files to check alongside the decision. A dash means no other literal citation
in the scanned Markdown outside issue records and indexes. Repeat the lookup at execution.

| Record | Change to assess | Sites |
| --- | --- | --- |
| `design@transcript@transcript-runs-whatever-the-declared-harness` | Adding a Codex reader widens the explicit Claude-only decision. | 1 |
| `design@transcript@branch-sessions-by-git-branch-or-worktree` | Multiple pool locations and differing branch evidence widen the single caller-supplied feature path and Claude field rule for both verbs. | 1 |
| `design@transcript@transcript-directory-resolution` | Codex adds another store and project evidence. Include main and linked checkout histories across the pool move. | 1 |

1. `register@transcript@design`

## Decided design

### Search all available history for the selected project

List and search span supported readers regardless of the harnesses selected for execution.
Show identifies one session. Preserve unambiguous Claude handles. Qualify ambiguous handles
with the harness and keep the original source coordinate within each session. Use an opening
message to verify identity before extracting a discussion. Keep missing storage distinct
from an unreadable source and an empty result. Never present an incomplete search as exhaustive.

### Evaluate the provider interface against evidence

Check `thread/list`, `thread/read`, `thread/turns/list` and `thread/items/list`. A directory
filter alone can miss descendant sessions. Verify project membership after discovery. A backend
that cannot recover action evidence must surface the limitation. If the API and a direct
reader overlap, choose one authoritative source per event and compare the other as a control.
Do not concatenate duplicate projections. Avoid any new dependency on a running model.

## Harvest

Record `thread@executable-methodology@transcript-access` and
`thread@executable-methodology@transcript-completeness` in the transcript design. Record the
chosen reader, rejected alternatives and evidence gaps. Keep the distinction between
observed behaviour and a documented guarantee in the grounding document.

### Source investigation

The probes for `thread@executable-methodology@transcript-access` and
`thread@executable-methodology@transcript-completeness` are recorded in
`path@transcript@docs/grounding/codex-history.md`. The two paginated
views agreed for the measured thread. Neither established complete call
identity. Use `design@transcript@codex-history-source` for the reader.

### Mixed history checkpoint

Can review recover an action while planning omits tools? In a disposable
copy of the pinned core fixture, created a separate linked worktree and
a branch with two sanitised histories sharing their first eight id
characters. From that linked checkout, branch listing by opening words
found both qualified handles. Each redacted excerpt included the
checkpoint and omitted tools. Search found both owner checkpoints.
The separate action query recovered both sides of the Codex call.
This checks command behaviour only.

The local command recovered all 53 completed user messages and 227
agent messages in order in one live capture. With tools included, the
JSON display exceeded 17 MB. Compare bounded ranges in scratch. The
Claude control still has only the fourteen changed invocations from
the intentional evidence changes in the preceding slice.

An independent code review found stale registrations, orphan attribution,
escaped command paths, duplicate ids and incomplete-store handling.
The fixes and tests cover reused checkout paths, child task boundaries,
linked root redaction, duplicate suppression and separate failure of a
reader. Negative controls also removed qualification, required exact
roots, mislabelled a peer, skipped a missing result and accepted a
foreign task start. Each failed its test. The tests use local files
because the app-server is a comparison source. Repeated ordinals exercise
replay at that boundary. The installed protocol was paged in the live
comparison. There is no runtime API pagination to retry.

The host exercised Linux. Windows-target Clippy passed. Native Windows
execution remains an integration check. History availability does not
enable worker execution. The next slice owns that selection and its
correlation with launch evidence.
