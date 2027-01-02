# How Claude Code and Codex store their sessions

Both write each session to local files as it runs. Codex offers an interface that reads
stored sessions, still experimental in December 2026. The counts below come from one machine, on
24 December 2026 unless a finding says otherwise. Our own work fills most of it, so they say nothing about
how common something is elsewhere.

`cargo x transcript-kinds` lists every kind of line stored on a machine, with its keys and the versions
that wrote it. `--codex` does it for Codex.

## Where are the files, and which session is in one? `subject:session-files`

### Claude Code names a directory after the working directory

The [documentation](https://code.claude.com/docs/en/sessions), read on 25 October 2026, places a session at
`projects/<project>/<session id>.jsonl` under `$CLAUDE_CONFIG_DIR`, or under ~/.claude. `<project>` is "your working directory
path with non-alphanumeric characters replaced by `-`". Beyond 200 characters it is cut and a hash is added. `CLAUDE_CODE_PROJECT_DIR_NAME` replaces it.

- A session started in a worktree is in another directory than those of the main checkout. So are the sessions from before a project moved.
- The page also says: "The entry format is internal to Claude Code and changes between versions, so scripts that parse these
  files directly can break on any release."
- Files are deleted after 30 days by default. The setting is `cleanupPeriodDays`.

### `/clear` starts another file

The owner tested it on 25 October 2026 by asking for the path before and after. The new file has a new session id. The process keeps the
old id in the paths it gives and writes it in `session_id`, beside `sessionId`. An agent that works out its transcript from its own identifier
finds the earlier one.

| What happens | What the files show | How often seen |
| --- | --- | --- |
| Compaction | The same file goes on. A `compact_boundary` line has no parent. | 7 of 7 in October, 145 of 145 in December |
| Resuming | The same file and id go on. The first new line has a parent. | 3 of 3 in October, 2.1.306 to 2.1.310 |
| Fork | A new file starts with a copy of the earlier conversation, under the old ids. | 2 files |
| Anything else | One session in one file | 675 of the 677 files with messages |

One of the two files with several ids holds copies of five earlier sessions. A `derived-from` line names the session it came from, with
`via` one of `clear`, `compact`, `fork`, `resume`, `subprocess` or `launch`.

### Agents have files of their own

An agent's file is `<session id>/subagents/agent-<agent id>.jsonl`. A `.meta.json` beside it gives its type, its description and
the call that started it, as `toolUseId`. Among 2,573 files on 12 November, 515 lacked that field. Each carried the session id of its parent. The agents
of a workflow are one directory deeper, beside a `journal.jsonl` that holds their replies. A forked agent's file opens with
`fork-context-ref`, which names the last line it inherited.

One session of December 2026 had 54 agents in both places, with the same messages, so counting files counts them twice. Only the
deeper files had a `.meta.json`, and `version`, `entrypoint` and `userType` on their messages. The shallower files were all written in
the same second, two days after the agents ran and 25 seconds before the first new line of the session after a fork. This suggests
that the fork copied them. We saw it once and did not test it.

A session under remote control also has a copy in `<session id>/remote-control/` with other line numbers. Of 11 sessions on one machine in December 2026, the copy had more lines in 8 and fewer in 3. The summary after a compaction named the copy in 80 of 81 cases. In one project a main session gave a reviewer line numbers of the copy, and `klarch transcript show`, which counts in the main file, then left out the messages of the owner. In the sessions compared, every message
in it was in the main file too. A plain `grep -r` finds them twice.

### Codex sorts them by date

Files are named `rollout-*.jsonl`, in `sessions/<year>/<month>/<day>/` and in `archived_sessions/`, under `$CODEX_HOME` or
~/.codex. The first line holds the thread id, the working directory, the version and, for an agent, its parent. We found no documented limit on how long they stay.

## Which fields say who wrote a line? `subject:recorded-authorship`

### Claude Code 2.1.306 to 2.1.354 `tag:applicability`

Read in the files. None of it is documented. Kinds and values were added with most releases, and none that we use was renamed.

### A `user` line is rarely the user

It can be a message, a tool's result, a text of the harness or a message from another agent. Among 48,115 top-level `user` lines, 1,166 were messages of a person.

| Field | What it says |
| --- | --- |
| `origin.kind` | `human`, `peer`, `task-notification` or `coordinator` |
| `isMeta`, `isCompactSummary` | The harness inserted it. |
| `promptSource` | How a message of a person arrived: `typed`, `queued`, `sdk` or `suggestion_accepted`. A fifth value, `system`, marks what the harness delivered. All but 10 of its 3,517 lines were messages of other agents or notices that a task had finished. |
| `turnOrigin` and `promptSource` both `sdk`, without `origin` | A prompt given to `claude -p`, by a person or a script |
| `interruptedMessageId` | The user stopped the turn. Many interrupts lack it and hold only the text `[Request interrupted by user]`. |
| `toolUseResult` with `questions` and `answers` | An answer in a dialog |
| A `queued_command` attachment | A message typed while the agent worked |
| None of these, in an agent's file | The text its caller gave it |

`/compact`, `/restart` and commands run with `!` can come without any field. Their text then opens with a tag such as `<command-name>` or `<bash-input>`.
A command that the client refuses can lack the tag too. `/exit` under remote control was a `system` line of subtype `local_command` with the text as typed and a `submitUuid`. We saw one, in 2.1.346.

### A message of a person need not be in their words

- **32 messages were suggestions that the user accepted**, marked `suggestion_accepted`.
- **32 messages of 2.1.354 carry `textNotTyped` and `mayNotBeTyped`**, counted on 25 December. We could not find out what these mean. All are in one session under
  remote control, with `sdk` as the `promptSource`. Many other messages with these two properties lack the fields.
- **An edited message stays beside its replacement.** Seven did. Both have the same `parentUuid`, and the later lines follow the replacement. No other two messages of a person shared a parent.

The chain of `parentUuid` that leads to the end of a file does not tell which messages were replaced. On 25 December, 140 of 1,222 messages of a person were off it. We followed
`logicalParentUuid` where a line had no parent, and the chain still broke at compactions and between the sessions copied into the file of a fork.

### The harness writes in the agent's place

An error such as "You've hit your weekly limit" or "Not logged in" is an `assistant` line, with `<synthetic>` as the model and
`isApiErrorMessage` true. "No response requested." has the same model and `isApiErrorMessage` false. We counted 22 in sessions and 19 in agents' files.

### Messages copied to agents

The owner's messages reach running agents too. `grounding@harnesses@native-agent-definitions` tells how that was noticed. The copy is a `queued_command` with
`isMeta`, `origin.kind` `unclassified` and a `forwardedIntent`. Among 377 of them, from 2.1.347 and 2.1.354, 356 held exactly a message of the user from the main file. The other 21
held a text of the harness such as "Tool loaded.", with `unattributed` as the `source` in `forwardedIntent`. That value also occurred on 40 real messages.

### A refusal need not come from a person

A refused call has a `toolDenialKind`. It said `user-rejected` for 46 calls whose result gives the reason of a rule, for example "This command requires approval".
All but one came from 2.1.353. They are all in sessions, none in an agent's file.

Ten other results open with "The user doesn't want to proceed with this tool use", five in sessions and five in agents' files. These need not be refusals either:

- The five in sessions and one of the others go on with "Correction to the text above: this call was stopped while running, not refused before it ran". They add "No permission prompt was
  involved."
- The other four lack that correction. Three came from 2.1.332 and one from 2.1.333, all in agents' files. We cannot tell what happened.

The line after each of the ten says `[Request interrupted by user]` or the same with "for tool use". None held a message from the user, so we have no confirmed refusal by a person.

### `gitBranch` is the branch of the checkout

It names the branch that the checkout had when the line was written. On 13 November one session finished in the main checkout two seconds after another had
switched its branch. Its last six lines carry the new branch. Lines written in a linked worktree have carried the worktree's branch in some places and `HEAD` in others, per
`grounding@harnesses@a-branch-filter-can-miss-a-worktree-session`. We once wrote that some carried the main checkout's, and can no longer find the case.

## What is missing from a stored session? `subject:texts-cut-from-a-session`

### Claude Code cuts long results in two ways

| Mark | Where | What is left |
| --- | --- | --- |
| `... (truncated <N> chars, full result in <path>)`, sometimes without the path | At the end of a notification that a task has finished. 60 seen, from 2.1.328 to 2.1.354. | The beginning |
| `<persisted-output>`, then the size, "Full output saved to" and a path | A tool's result. 4,085 seen, over the same versions. | "Preview (first 2KB)" |

The second path leads to `tool-results/` beside the session. The first leads to a temporary directory, so the file can be gone. A command that prints
one of these marks from elsewhere produces the same text. Several of our sessions took test data for a real cut.

### Codex cuts the middle

A shortened result holds `Warning: truncated output (original token count: <N>)` and, where the text was removed, a mark such as `…<N> tokens truncated…`. In versions 0.177.4 to
0.179.0 this was the case for 6,545 of 21,137 results. The median original had 1,581 tokens.

The result is a list of texts. The first gives the running time, and the warning opens a later one. In about 120 of the results it stood further inside. In the ones
we read, a script had printed a shortened result as JSON, or a file that quotes one.

A `CommandExecution` record before the result can hold the whole. Of the 6,426 results that open with the warning in one of their texts, 1,630 were history that an agent inherited. These carry no such
record. Of the other 4,796, 4,437 had a record of the original size, taking four bytes for a token. 312 had none. The longest records held exactly 65,536 bytes, so longer output seems to be cut there without a mark.

Codex encrypts what one agent writes to another. A reader sees the answer and not the assignment.

### Some progress messages are stored as thinking

Claude Code stores short texts between tool calls in blocks of type `thinking`. Among 26,149 such blocks of top-level sessions, 2,549 held a
text, nearly all under 400 characters. The rest were empty. The owner sees some of these messages on screen and not others (Q1477, in `grounding@methodology@exchanges-with-the-owner`). Nobody has compared a screen with its file.

## What does the interface of Codex leave out? `subject:codex-history-discovery`

### One installation with Codex CLI 0.177.4 `tag:applicability`

Measured on 2026-12-17 with Codex CLI 0.177.4. The local inventory
also contains children written by 0.178.0. These are observations of
one installation and one long conversation. The API can change.

### Read-only comparison

The [app-server protocol](https://learn.chatgpt.com/docs/app-server)
documents stored history access without resuming a session. Generate
the installed protocol with `codex app-server generate-json-schema --out <scratch>`.
Inspect the v2 thread list, read, turns list and items list request and
response definitions. Start `codex app-server --listen stdio://` and
initialize with experimental API access. Send no resume or turn request.

| Probe | Observation |
| --- | --- |
| Page thread/list with defaults | One interactive thread |
| Repeat with every ThreadSourceKind and an empty modelProviders array | Two threads, no children of the active thread |
| Repeat for archived threads and for two explicit child ids | Neither query returned the children |
| Read those children individually by id with thread/read | Both named the expected parent |
| Read the active thread's metadata | Working directory, Git evidence and path present |
| Page thread/turns/list ascending with itemsView full, five turns per page | 43 distinct turns, including eight compactions |
| Page thread/items/list ascending with limit 250 | 2,136 distinct non-reasoning item ids in the same order as the turn pages in a paired measurement |

The thread was active. Compare counts within one capture. In the first
comparison all 222 assistant messages matched in order and all 53 projected
user messages matched local text exactly. Four additional local messages
with the user role were environment context. In the paired item comparison
the projection included 215 child activities naming 76 child ids. It
had 1,540 command executions and no item id matching any of the 1,626
completed local exec call pairs. Projected effects alone cannot reconstruct
the request and its returned value. Five paired spawn requests also had
no corresponding item id. This comparison checks identity and text, never
the quality of an agent's work.

### Local cross-check

Run `cargo x transcript-kinds --codex --json`. Count the first session
metadata record per file separately from repeated headers. Of 78 files,
76 were children. Seventeen children carried the parent's metadata in
line two. Before the first task start in those files all 1,968 records
with a call id matched an id in the parent. Counting those actions again
would misattribute them to a child. In the child files the inventory
found 70 user-role messages and no completed UserMessage items.
A separate exec session had a completed UserMessage. Even completion
does not establish human authorship in a programmatic session.

Keep probe output private. Compare identifiers and message text in
memory and retain only aggregate results. Do not copy a session into a
fixture. Recheck the protocol when the inventory changes or a review
finds missing evidence.
