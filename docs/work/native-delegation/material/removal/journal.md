# What the journal, the MCP server and their transcript support know that would be lost

Investigated on 23 December 2026 at main 3073f9161, in pool slot 4. No paid run.

**Question.** What do `crates/journal`, the MCP and capture code of `crates/cli`, their tests, the
parts of `crates/transcript` they alone use, and the design subjects on them know that a future
contributor could need after the code is gone?

Labels. **O** observed by a trial or measurement. **D** documented by the harness. **A** assumed by
our code, with no evidence found. "T2" is
`git show b6ce331ed^:docs/plans/milestones/executable-methodology/transcripts/2.txt`. "WD" is
`git show 3cf8078f3^:docs/working-design.md`. Neither is in the tree, and nothing surviving points to
the lines cited here.

## Conclusions

1. The largest loss has already happened. The MCP trials of December 2026 live only in two retired
   documents in Git history. The surviving record keeps five lines of them, in
   `grounding@methodology@workflow-probes`, without the message Claude Code returns, the metadata,
   the approval setting or what a server cannot know. Deleting the code removes the last places that
   would lead someone to look (F1 to F6).
2. Nobody used our MCP server in recorded real work. The journal holds 53 operation requests, all from the CLI (F2).
3. Two facts about reading a transcript that is still being written are held by design subjects that
   leave. `transcript show`, which stays, gets both wrong today. I reproduced it (F7).
4. The journal database holds the only size distribution of our record queries. It answers the
   question the MCP design starts with (F3). Take it before the state directory goes.
5. About 500 lines of transcript, and the paging module of methodology, become dead. The compiler
   reports little of it, because the items are public.

## Proposed destinations

- **M** New grounding area `crates/knowledge/methodology/docs/grounding/mcp-clients.md`, "How Claude Code
  and Codex use an MCP server". It sits beside native-agents.md and handbook-reads.md. Holds F1, F4, F5, F6.
- **Q** New issue `crates/cli/docs/open-issues/record-queries-through-mcp.md`, kind question. Holds F2, F3, F8,
  the constraints and the Git pointer to the removed code. The plan retires, so the plan alone is no home.
- **S** New grounding area `crates/transcript/docs/grounding/session-identity.md`. Holds F9, F10.
- **L** New issue in `crates/transcript/docs/open-issues/`, kind defect. Holds F7.

# Findings, by value

## F1. What reaches the model when an MCP result is too large

**Finding.** Claude Code and Codex fail differently, and Claude Code treats MCP worse than its shell.

| 3,000 numbered lines, 120 KB | What the model received |
| --- | --- |
| Claude Code 2.1.347, Bash | `<persisted-output>`, the size, the path and the first 2 KB (50 lines) |
| Claude Code 2.1.347, MCP | `Error: result (119,999 characters across 3,000 lines) exceeds maximum allowed tokens. Output has been saved to ...`, how to read the file, and **no original line** |
| Codex 0.177.4, shell | Both ends, 996 lines, with `Warning: truncated output (original token count: 30039)` |
| Codex 0.177.4, MCP through its programmatic tool interface | Both ends, 974 lines, same warning |

8 KB and 30 KB arrived whole by all four routes. O, with the real programs, isolated configuration
and a local server playing the model, so what reached the model was read from its request
(T2 L128, sections 3 and 4). T2 does not state the versions beside this table. I take them from L118 and L123.

**Current documentation** (D, read 23 December 2026, copies in `web/`):

- Claude Code, https://code.claude.com/docs/en/mcp.md, "MCP output limits and warnings". Default maximum 25,000 tokens
  (`MAX_MCP_OUTPUT_TOKENS`). A successful text result over **50,000 characters** is saved to a file
  whatever its token count, and that variable does not change it. A tool can raise its own limit with
  `_meta["anthropic/maxResultSizeChars"]` in tools/list, up to 500,000. A result marked `isError: true` longer than
  about **11,000 characters** keeps its first and last 5,000.
- Codex, https://learn.chatgpt.com/docs/extend/mcp.md. `tools.<tool>.output_token_limit` sets a budget for one tool.
  `tool_output_token_limit` is the general one. Our reading of 21 December met a 10,000-token budget.

**Already held?** Partly. workflow-experience.md:19-25 has the counts. tool-responses.md:14-22 has the
consequence and leaves or changes. Nobody holds the error text, the per-tool settings, the character
limit or the `isError` cut. handbook-reads.md covers files and shells only.

**Who needs it.** Whoever designs record queries through MCP, or writes advice about tool output.

**Destination M, proposed wording.**

> ### A result too large for the client
>
> We sent 3,000 numbered lines (120 KB) through a tool and read what the model was given. Claude Code
> 2.1.347 replaced the MCP result by an error naming a saved file. None of the lines arrived, so an
> instruction at the top of the answer would have been lost with the rest. The same text through Bash
> gave the first 2 KB. Codex 0.177.4 kept both ends and dropped the middle on both routes, so a closing
> marker proves nothing there. Results of 8 and 30 KB arrived whole everywhere.
>
> The documentation read on 23 December 2026 gives Claude Code two limits, 25,000 tokens and 50,000 characters. The
> second applies first to our English prose. A tool can declare a higher one in its own listing.
> A result marked as an error is cut in the middle above about 11,000 characters. Codex accepts a
> token budget per tool. We have not measured these limits with a tool of ours.

## F2. Nobody used the server, and why that matters before building another

**Finding.** Between 19 and 23 December 2026 the journal recorded 2,173 klarch invocations. All came through
the CLI, 53 of them operation requests. It would have recorded an operation started or continued through MCP.
The state database has no MCP entry. No Claude Code transcript on this machine holds a call to a klarch MCP tool.
Codex holds two, to the prototype server `ka`. Neither the project nor the owner's Codex configuration
registers the server. O. Limits: journal tools never recorded themselves, and trials in disposable homes would not
appear.

Evidence: `state/operations/journal.sqlite`, grouped by `event.kind, event.channel`, `scan.py`, `mcpnames.py` and `cx.py` in this
directory. No `.mcp.json`. `~/.codex/config.toml` lists one unrelated server.

**Already held?** No. usage.md counts operations and not the channel.

**Destination Q, proposed wording.**

> We shipped an MCP server for the journal and for operations in December 2026. In five days of
> recorded work here every call went through the shell. No configuration registered the server, and nothing told a session to use it. A new server
> needs a reason for an agent to prefer it and someone who registers it.

## F3. How large our answers are

**Finding.** Bytes written by each query, 2,173 invocations, 19 to 23 December 2026. O.

| Query | Count | Median | 90th percentile | Largest | Over 14,800 | Over 30,000 | Over 50,000 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| show design@ | 1,021 | 3,135 | 6,191 | 13,264 | 0 | 0 | 0 |
| show register@ | 202 | 2,236 | 18,571 | 63,269 | 30 | 13 | 5 |
| show path@ | 162 | 21,369 | 69,614 | 124,642 | 89 | 59 | 28 |
| show issue@ | 143 | 2,995 | 7,800 | 33,492 | 1 | 1 | 0 |
| show principle@ | 104 | 1,632 | 2,777 | 4,454 | 0 | 0 | 0 |
| show grounding@ | 84 | 3,559 | 6,853 | 8,576 | 0 | 0 | 0 |
| show goal@ | 40 | 546 | 1,140 | 1,531 | 0 | 0 | 0 |
| show principles | 31 | 19,553 | 24,439 | 24,439 | 26 | 0 | 0 |
| issues | 66 | 8,673 | 84,773 | 84,773 | 32 | 32 | 32 |
| partition | 55 | 34,658 | 1,160,651 | 1,497,379 | 29 | 28 | 24 |

A reader who names one entry always got an answer that fits. The answers a shell cuts are inventories,
the incoming references of a file, and partitions. Selection helps there more than transport. The counts are weighted
by a few long sessions in one repository, and say what was produced, never what arrived.

**Already held?** Only the issue listing, in `issue@query@the-issue-listing-exceeds-one-tool-result`.

**Destination Q**, with a line in that issue. Proposed wording.

> Single entries fit any client we know. In 2,173 recorded queries no design subject exceeded 13,264
> bytes. `show path@` exceeded 30,000 in 59 of 162 uses and a complete `issues` in 32 of 66. Start with
> those two when asking whether MCP would deliver more than the shell.

## F4. Configuration, approval and time limits

- **Codex in noninteractive mode refuses an MCP call that needs approval, even with its approval policy set to `never`.**
  O twice, 0.177.4: T2 L123, and at integration, where approving the three read tools let the
  second trial run (`b6ce331ed^:.../final-integration/README.md`, "Recovery and access"). What worked is per server,
  `[mcp_servers.<name>] default_tools_approval_mode = "approve"`, or `tools.<tool>.approval_mode`. D: values are `auto`,
  `prompt`, `writes` and `approve`, and `writes` prompts for tools not marked read-only. **Our schema never declared
  `readOnlyHint`** (workflow/server/schema.rs), so a query server should.
- **A refused call can appear in the transcript although the server never ran it.** O, 2.1.347 and 0.179.0
  (WD "Evidence to preserve during planning", row Transcript fidelity). The transcript design keeps the general rule (a request is
  an attempt). It lacks this cause.
- **Claude Code asks for approval of a server in a committed `.mcp.json`** in interactive sessions. D.
- **Start.** Codex waits 10 s for a server and 60 s for a call by default, and 1 s for an optional server when it builds the
  first tool list. Claude Code allows 30 s (`MCP_TIMEOUT`). D. A Cargo alias launched the server from a nested
  directory and kept the caller's directory (O with Pi 1.10.0, T2 "The Cargo alias experiment"). A cold build can exceed those times.
  T2 asked this and nobody answered. A debug binary of 160 MiB took 2.4 s to hash on each call (O,
  public-interfaces/README.md).
- **Long calls.** Claude Code moves a call in the main conversation to a background task after two minutes. It does not for subagents or `claude -p`.
  A silent stdio call fails after 30 minutes. D.
- **A server that exits.** An interactive Claude Code marks it failed until someone reconnects in `/mcp`. `claude -p` restarts
  it at the next call. D.

**Already held?** One sentence in crates/cli/README.md:588-592, which leaves. **Destination M**, proposed wording.

> ### Approval
>
> A noninteractive Codex 0.177.4 refused every MCP call that needed approval, with its general policy
> set to `never`. Setting `default_tools_approval_mode = "approve"` for that server solved it. Mark
> tools that only read as read-only. Codex then distinguishes them under `writes`.
>
> ### Starting through Cargo
>
> A Cargo alias can start a server. Codex allows ten seconds by default and Claude Code thirty. A
> first build takes longer. Nobody has tried what a session sees then. Build before registering, and
> keep Cargo quiet, since stdout belongs to the protocol.

## F5. What a server can know of its caller, and which checkout it reads

**Finding.**

- A server learns the client's name and version. It learns neither the model, the conversation nor the task. O, Pi 1.10.0 and Codex 0.177.4 (T2 L118).
- With each call Claude Code 2.1.347 sent `claudecode/toolUseId` and a progress token. Codex 0.177.4 sent thread, session,
  window and call identifiers and `x-codex-turn-metadata`. O, names only (T2 L123).
- Those identifiers match the transcripts. `toolUseId` is the id of the `tool_use` and its result. Codex's `threadId` names
  the session, `itemId` the call and `callId` the finished event. O (T2 L128, "Transcript correlation works").
- Environment variables cannot replace them. A server inherits its environment once, at the start, so a call id read there
  is stale. capture.rs:22 and journal.rs clear it for MCP, and a test protects that (ground.rs `journal_captures_mcp_request_and_blocked_result`). A, sound.
- **The checkout.** A server keeps the directory in which it started. The agent's shell may since have moved to a feature worktree.
  `CLAUDE_PROJECT_DIR` holds the stable project root (D), so it does not follow either. We never tried a session that moves.
  The question stands at docs/plans/engineering-knowledge/investigation.md:1210-1220.

**Why it is dangerous.** A record query answered from main while the agent edits a worktree looks right. `former design server-binding (cli)`
detects a branch change in the server's own checkout. It cannot see that its client moved.

**Already held?** The binding rules are in a subject that leaves. The rest nowhere. **Destination M** for the facts, **Q** for the hazard.

> A server reads the checkout where it was started. An agent that moves to a feature worktree still
> gets answers from the old one, and nothing in them looks wrong. The client sends no working
> directory. Name the checkout in every answer, or take it as an argument.

## F6. The protocol moved on, and schemas can be refused

- Our server speaks 2025-11-25 and answers with it whatever the client offers (stdio.rs, `initialize`). Codex 0.177.4 settled on 2025-06-18 after a
  fallback. Pi 1.10.0 used 2025-11-25. O (T2 L118).
- Since 2.1.323 Claude Code first asks a server whether it supports revision 2026-07-28, then falls back to the older handshake. If a
  server exits when asked, it may not be asked again for seven days. `MCP_PROTOCOL_NEGOTIATION` controls it. D. Our server answers any request before
  `initialize` with -32002 and does not exit. A, untested against that question.
- Claude Code drops a tool whose property names leave `[A-Za-z0-9_.-]{1,64}` or whose schema is invalid under draft
  2020-12. It flattens a union at the schema's root and describes the groups in prose, so the server must still
  check the combination. D. Codex passed an argument the schema did not declare, because the schema allowed it (O, T2 L128). Ours set
  `additionalProperties: false`.
- Claude Code loads tool names and server instructions at the start and the definitions on demand. It cuts instructions at 4,096
  characters. Codex asks that the first 512 characters stand alone. D. Our server sent no instructions. Pi hid tools
  behind its code mode by default (O). So AGENTS.md or the instructions have to say when to call.

**Already held?** No. **Destination M.** Reimplementing the framing by hand is the thing to question. A maintained SDK would follow the revisions.

## F7. Reading a session that is still being written gives false gaps, today, in code that stays

**Finding.** `transcript show` reports two normal states of a live session as defects of the reader, and asks the reader to
report them in the retrospective.

- **Codex.** The call that runs `transcript show` has no result yet. Every read of one's own session therefore says
  `unrecognised Codex "call without recorded result"`.
- **Claude Code and Codex.** The last line can be half written. It is reported as `not JSON`.

O. Reproduced on this commit with two synthetic files, in `trial/`:

```
CLAUDE_CONFIG_DIR=trial/cfg CODEX_HOME=trial/cx target/debug/klarch transcript show codex:live1
# unrecognised Codex "call without recorded result": 1, first at sessions/rollout-x-live.jsonl:3
# each unrecognised value, ... is a gap of this command: report it as a finding on the checker in the retrospective
```

`show clau0001` prints `# not JSON: -p/clau0001-x.jsonl:2` and the same request.

**Already held?** Only in what leaves. `former design live-source (transcript)` explains the unfinished row, and
`former design review-evidence (transcript)` (the-transcripts.md:562-566) the unanswered call. live.rs and review.rs handle both. `show` never did.
Transcript reviewers normally read a live session, so they meet this most.

**Destination L**, or fix it with the removal. Proposed wording.

> # Reading a live session reports its unfinished end as a gap of the reader
>
> Read your own Codex session with `transcript show`. The call doing the reading has no result yet, and
> the header calls that an unrecognised value to report. A last line still being written is reported
> as no JSON, on both harnesses.
>
> The reader of managed workers told these cases apart. It left an unterminated last line pending and
> reported it only once the writer had stopped. A last line without a newline can still be complete
> JSON. See crates/transcript/src/live.rs before its removal.

## F8. What the server learned about safe delivery

For whoever writes the next one. Each was a defect found by review or a mutation, unless marked.

| Constraint | Source | Status without the code |
| --- | --- | --- |
| Put status and continuation in the text too. A text-only client missed warnings. | public-interfaces/README.md, server.rs | Leaves with `workflow-interface` |
| Sending both forms doubles the bytes. Nobody has checked which one either client shows the model. | tool-responses.md:123-130 | Leaves |
| Bind a continuation to a digest of the content. Even a completion message added by one command changed the digest and broke its second page. | a1d7a389f, crates/cli/docs/design.md, `grounding-pages` | **Already lost from the current text** |
| Compare open handles of the checkout and Git directory, not only paths. A clone replaced at the same path passed the first tests. | mcp.rs `replaced_repository` | Leaves |
| Hash the executable. A development build changes with no version change. | server.rs, mcp.rs `replaced_executable` | Leaves |
| Read and compare the manifest from the same bytes. | server.rs, comment in `locate` | Leaves |
| Reject an oversized line whole. Its end may be a valid request. | stdio.rs, `discard_frame` | Matters only if a call has effects |
| Refuse `null` for an omitted optional field with a message that says so. | server.rs | A, no recorded incident |
| The server is serial. A long call blocks every other, and a cancellation arrives after the end. | WD, stdio.rs | Leaves. No issue for short queries. |
| Bound echoed diagnostics (2,048 bytes). It also keeps errors under Claude Code's cut. | workflow.rs | Leaves |

`collect_output` in crates/knowledge/query/src/output.rs is what would let a server reuse the printing queries. capture.rs is its only caller.
**Destination Q**, with this pointer.

> The removed server is in Git before the commit that deletes crates/cli/src/cli/workflow/. Its tests in
> crates/testing/tests/mcp.rs show a changed branch, pin, executable and repository.

## F9. Session identity seen by commands

| Variable | Observation |
| --- | --- |
| `CLAUDE_CODE_SESSION_ID` | The same value in the main session and its native agents. O 2.1.347 (WD), again in my own shell, 2.1.354, an agent of session c751a0e2. It names the family and never the agent. |
| `CLAUDE_CODE_CHILD_SESSION=1`, `AI_AGENT=claude-code_2-1-354_agent` | Present in my shell. Whether the main session lacks them is unverified. |
| `CODEX_THREAD_ID` | Names the session, in 1,524 recorded commands of one main session. What a native child sees is unknown. |
| `CODEX_TOOL_CALL_ID` | Names the shell call. One call ran up to 124 klarch commands. It equals the `id` of the `CommandExecution` item in the rollout. O 0.177.4, 15 of 15. |

**Both identities can be present, and then neither is reliable alone.** A `claude -p` started from a Codex shell inherits the Codex variables.
The journal refused to guess and filed 243 commands without a session. They came from 15 Codex calls, of which 13 ran `claude -p` and account for 238.
O, 0.177.4. Anything that finds "the current session" from the environment has to handle this.

**Already held?** inventory.md:115 (a plan) for the first row. No surviving component. **Destination S**, proposed wording.

> A command can read which session called it from `CLAUDE_CODE_SESSION_ID` or `CODEX_THREAD_ID`. Claude
> Code gives its agents the same value as the main session, so it names the family and not who ran the
> command. A harness started from the shell of the other inherits its variables. Both are then set. In
> five days 243 of our own commands were in that case. Do not choose between them.

## F10. Codex and Claude Code transcripts, facts whose only home leaves

- **Codex writes one answer up to three times**, as a `response_item` message, as a completed `AgentMessage` and in
  `task_complete.last_agent_message`. O 0.179.0 (WD, "Transcript fidelity" and following). The only test is live/tests.rs:78.
- **A Codex MCP call is an `item_completed` of type `McpToolCall`** with `server`, `tool`, `arguments`, `status`, `duration`, and `result` or `error`. O, 13 local
  items, 0.177.4 and 0.179.0 (`cx.py`). Same single test. codex.rs keeps decoding it untested.
- **After a kill, Claude Code adds an interruption message reporting an unknown tool outcome when the session resumes**, while the
  command may have finished. O 2.1.347 (WD). It is on the user channel and nobody wrote it.
- **A file can be replaced under the same path**, and a byte offset then points at other evidence. A, tested by our own rewrite. Neither harness was seen doing it. `design@transcript@session-snapshot` survives and says as much.

**Destination.** Move the test to crates/transcript/src/reader/tests.rs, with a comment for the first two. Put the third in S, or in the labels design.

## F11. Why the journal failed

**Observed.** 4,734 entries, of which 4,346 are requests and responses of our own CLI, 388 come from workers, and none is a note.
1,976 of the 2,173 requests are `show`. Reviewers who tried it met these obstacles.

| Obstacle | Evidence |
| --- | --- |
| It counted hidden tool calls and offered no way to learn their ids. | `issue@cli@transcript-tool-discovery`, two readers |
| The helper existed only in scratch, while the shell moved to the checkout. | At least five reports, e.g. engineering-knowledge/material/review/testing-sensitivity.md:73 |
| Agents launched directly were absent. That was most reviewers. | method-handoff.md:84, planning-exchange.md:79 |
| An implementer in a new session made its reviewer default to the wrong session. | across/handoff.md:139-141, read in code |
| It could not follow subagents. | native-delegation/material/review/architecture.md:121 |

**Interpretation (mine).** The design began from what we could capture and defined kinds of entry, identity and scope with care.
It never followed one reviewer's task to the end. Its automatic content was already in the native transcripts. What transcripts lack was the full text of a cut
answer, and Codex assignments. Nobody used the first. The second now depends on saving the brief.

Two ideas were sound and unproven. A cutoff at dispatch keeps a late reviewer from reading an earlier reviewer's findings.
And recording consultation of the record would make each search find itself.

**Already held?** The plan, five lines. **Destination** a short passage in `design@transcript@transcript-command-reads-any-project`.

> We once kept a journal of our own commands and workers beside the transcripts. After five days it held
> 4,734 entries, almost all copies of what the transcripts had, and no note. Reviewers still lacked the
> id of a tool call and the agents launched directly. Start from what a reviewer has to find out, and add
> to this reader before opening a second store.

## F12. Smaller facts worth one line

- **A saved path to a program changes meaning after a rebuild.** On Linux, after a rebuild, the saved path started the new version, `current_exe` named a missing file ending in
  `(deleted)`, and `/proc/self/exe` still started the original. O, Cargo 1.98.0 (eb2069367). `former design operation-host (cli)` keeps half of it
  and leaves. Destination `design@cli@the-commands-are-a-library-module`, or drop if nothing long-lived remains.
- **MCP can distribute skills** (`skills/list`, `skills/get`), with restrictions in `claude -p`. D, December 2026. Destination M, one line.
- **What each stage proves.** Selected, assembled, delivered and applied are four different claims (T2 L128). tool-responses.md holds the
  middle of it. Keep the sentence "a successful send leaves receipt unknown" in M.
- **Loading the model takes about 0.4 s here**, 829 documents. O, T2 L133. A server that keeps it must notice edits. Destination Q.

# Design subjects

| Subject | Verdict | What must survive |
| --- | --- | --- |
| `former design bounded-answer (methodology)` | Leaves with delivery.rs | Both ends can arrive without the middle (F1). The marker format is recoverable. Its implementation gap (a plain ending) goes to Q. **`issue@query@the-issue-listing-exceeds-one-tool-result` cites it. Reword the issue to say a closing count alone is insufficient.** |
| `former design delivery-budget (methodology)` | Leaves | The figures 14,800 and 5,000 were cautious choices and no limit. State that in Q, or someone will copy them. |
| `former design grounding-pages (cli)` | Leaves | F8, digest row |
| `former design workflow-interface (cli)` | Leaves | F8. components.md:491 and naming-and-packaging.md:98 cite it and name the envelope as a public contract. |
| `former design server-binding (cli)` | Leaves | F5 and F8. The first subject of general.md cites it. |
| `former design operation-host (cli)` | Leaves | F12. "Which evidence can the investigator use?" is covered by `design@methodology@independent-judgement`. |
| `former design launching-routes-say-so (cli)` | Leaves mostly | The last lines cover `worktree take`, `release` and `prune`, which stay. Move them to worktree-pool. working-with-owners-and-agents.md:92 cites it. |
| `design@cli@the-commands-are-a-library-module` | Rewrite | Its MCP sentence. Decide `Embedding.prefix`, public and in the scaffold. |
| `design@cli@exit-code-ladder` | Stays | Nothing MCP in it |
| `former design passive-observations (journal)`, `former design review-scope (journal)` | Leave | F11. project-scope-and-adoption.md:126-128 cites both. The reason .knowledge-architect/history/ stays outside citation checks, in its last paragraph, is already held by crates/knowledge/check/docs/design/run-model.md:103-111. |
| `former design journal-component (knowledge-architect)`, `local-state-component` | Leave | Nothing |
| `design@knowledge-architect@supported-clients` | Rewrite | "Keep CLI and MCP as equal routes" becomes false. Keep "a shell alone reaches all operations" and "neither route prevents truncation". |
| `design@knowledge-architect@binary-bundles-workflow` | Rewrite | One word, "over CLI and MCP" |
| `assumption@main-session-coordination` | Rewrite | Two mentions of the journal |
| `former design live-source (transcript)` | Leaves with live.rs | F7. "A user channel can hold a dispatch, an interruption notice or a tool result" belongs in the labels design. |
| `former design review-evidence (transcript)` | Leaves with review.rs | F7. "A quoted or automated prompt cannot supply the anchor" is held by `show-bounds-by-the-owner-s-typed-text`. |
| `issue@cli@transcript-tool-discovery` | Close | `transcript show --tools --json` gives `tool_id` and direction, and `--tools --full` with a range opens a call. `former design operation-host (cli)` goes with it. |
| `issue@knowledge-architect@sharing-tentative-observations` | Stays, reword its first line | The owner's experience with autonomous memory is recorded there. |
| `issue@check@where-to-refuse-foreign-builds` | Reconsider | Its second paragraph is the journal's case. |

README and other text to edit: crates/cli/README.md:17-18, 40-44, 568-605, crates/cli/CRATES-IO.md:12, README.md:83-84,
.knowledge-architect/guide.md:3 and 139, .knowledge-architect/release.md:64, crates/create/docs/design/general.md:287, crates/knowledge/query/docs/design/interface.md:49,
crates/knowledge/query/docs/design/upgrades.md:152 ("`show` can leave a record in the project's local journal", with the comment at cli/mod.rs:589),
crates/transcript/README.md "Internal review extraction".

# What becomes dead code

I removed `live`, `review` and `redact_excerpt` in the slot, ran `cargo check` on the library, and reverted. Items marked * are what the compiler then reported as unused.

| Item | Callers today | After the removal |
| --- | --- | --- |
| `live.rs`, `Native`, `Observation`, `Position`, `Snapshot`, `Source`, `Tail` | journal/native.rs, operation/show.rs, ground.rs | Dead, 347 lines and tests |
| `review_evidence`, `ReviewEvidence`, `ReviewSource`, command/review.rs | **None already. Only its tests.** | Dead now |
| `History::review_inventories`* | review.rs | Dead |
| `claude::earlier_echoes`* | live.rs | Dead |
| `redact_excerpt` | journal/export.rs | Dead |
| Exports `Actor`, `Event`, `Evidence`* | journal/native.rs, live.rs | Make private. `actor` and `role` stay, `show --json` prints them. |
| `Evidence.event` and `values()` | Values read by native.rs and live.rs only | Written and never read. The compiler stays silent. Removing it also saves a copy of every tool input and result while a file is read, see `design@transcript@one-file-in-memory`. |
| `codex::decode` apart from `read` | live.rs | Fold back into `read` |
| `sha2` in crates/transcript/Cargo.toml | live.rs | Unused |

`PENDING_CALL`, `event_id` and `tool_use_id` stay in use.

Outside transcript: **crates/knowledge/methodology/src/delivery.rs** (`Cursor`, `Delivery`, `DeliveryBudget`, `Document`, public) has the CLI server as its
only caller. The plan does not name it. `collect_output` in query has capture.rs alone. `sha2` and `same-file` in crates/cli. Serde derives on `JournalCommand` and `Operation`.

**Tests to move first.** live/tests.rs:78 (F10). ground.rs `partition_without_workers`, which the plan already names. scaffold.rs:128 starts `klarch mcp`
in a generated project and has to change. The closed-stdout behaviour is still tested in binary.rs:1524-1582 and transcript/output.rs:354.

# Considered and not worth keeping

- **The SQLite schema, the rebuildable index and the conflict rule.** Sound and ordinary. Git has them.
- **Broken pipe and closed stdout.** Fully held by `design@knowledge-architect@sigpipe-stays-ignored` and the exit code ladder, with
  tests. capture.rs adds one idea, that a complete answer can coexist with a failed write. Three of 2,173 did.
- **Frame limits, repeated request ids, handshake phases.** The protocol specifies them and an SDK would supply them.
- **The wording and list of MCP tools, and the notice of cost.** Tied to workers.
- **`journal export`.** `transcript show --redact` and a redirect replace it. It refused to overwrite and wrote the circumstances. The plan covers that.
- **Token estimate of three ASCII bytes per token.** Our reading of 21 December measured better figures.
- **Q-numbered agreements on capture and attribution** (WD Q319 to Q334). They settle the shape of a store nobody wants. F11 gives the lesson.
- **The indexing prototype** (102 MB of session, 3.6 MB of offsets). It did less than our reader. Reopen it if reading stays slow.
- **Codex child files that open with the parent's metadata.** Already in `grounding@transcript@codex-history-discovery` and the design.

# Coverage and gaps

**Read whole:** crates/journal, journal.rs, journal/, capture.rs, stdio.rs, stdio/, workflow.rs, workflow/, dispatch.rs, mcp.rs and its client, ground.rs, live, review, history.rs,
event.rs, claude.rs, codex.rs, delivery.rs, crates/cli/docs/design/general.md, tool-responses.md, the-transcripts.md, the grounding of
methodology and transcript, supported-clients and the native delegation plan. **Read in part:** command.rs, inventory.rs, corpus.rs, redact.rs, delivery/tests.rs, components.md,
naming-and-packaging.md, and T2 and WD by search and by section.

**History.** I listed the commits of every path in scope and read the messages of 21 of them, and the plans they retire. I did not read every
patch in full. I followed the four retired documents that the messages led to. The journal phase's transcripts beyond WD were not searched.

- Nobody has tried a real klarch answer through MCP on Claude Code 2.1.354 or Codex 0.179.0. The probe with a scripted server in
  place of a model is free and would settle F1, F5 (a session that moves) and which of the two copies the model sees. The method is described
  in T2 L128 and docs/plans/native-delegation/material/harness-capabilities.md.
- The documentation facts are from one reading and were not tried.
- What `CODEX_THREAD_ID` holds in a native Codex child is unknown.
- crates/harnesses/docs/grounding holds two areas that surviving design relies on. Another reader has that part.

Files here: `web/` (documentation), `scan.py`, `cx.py`, `mcpnames.py` (counts), `trial/` (F7).
