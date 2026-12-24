# What `klarch transcript list|show|search` gives today, and when it can mislead

Checkout 767ec17aa (pool slot 8), binary built there. Stores on this machine on 2026-12-24:
Claude Code 7.0 GB, 683 top-level files plus subagent files, versions 2.1.328 to 2.1.354. Codex 227 files,
0.177.4 to 0.179.0. Oldest session listed: 2026-11-23. Scripts are beside this file, and
their outputs were deleted because they held private text.
`compare.py` and `scripts.py` need `out/all.json`, `out/everything.json` and `out/usage.jsonl` made again:
`list --all-projects --limit all --agent-runs --json`, the `search` quoted below, and `usage.py`.

## 1. Answer

The base is sound. On 677 of the 683 top-level Claude files (the command lists no session for the other 6, which I did not open) I read every user and assistant line with a separate
Python reader and compared it with `search '(?s).*' --tools --json --all-projects` (`compare.py`).
- All 1,164 user lines with `origin.kind` human came out as `owner`. None was missing or relabelled.
- The only text lines missing were 70 echoes of commands, which another line prints.
- No compaction summary, peer message or task notification came out as the owner's.
- For Codex, the 41 top-level threads' user messages were read raw. What the reader leaves out begins with
  `<environment_context>` or `# AGENTS.md instructions` in every case (`codex.py`).
- Text typed during a turn: of 1,232 queued texts that were neither notification nor agent message, 5 were never
  delivered (2 `/clear`, 3 withdrawn or re-edited). The reader ignores `queue-operation`, so it does not say so.

It misleads in five ways: an answer that is silently partial, an empty answer read as "nobody said
it", a few wrong or unqualified attributions, a header that buries the result, and copies that look
like separate sessions.

## 2. Defects, most consequential first

**D1. One unreadable Claude file removes all Claude history, and the command can still exit 0.**
Reproduced: `chmod 000` one top-level `.jsonl`.
- With a Codex store present, `list` answers from Codex alone, prints
  `unrecognised Claude "unavailable history": 1, first at local store`, exits 0, and names no file or cause.
- Without Codex it exits 2 and names the file.
- `list` does the same for a dangling `agent-*.jsonl`. `show` and `search` without `--subagents` were not affected.
- By reading: a file deleted between listing and opening takes the same path. Not provoked.
- The issue `an-unreadable-store-leaves-a-success-exit` speaks of an unreadable store. One file is enough.

**D2. The header of `show` buries the result.** `show c751a0e2 --from-line 2320 --to-line 2330` printed 62
header lines, 15.6 KB, before 732 bytes of text. It names every cut result in the session, wherever it lies
and even though tool lines are not shown. With `--subagents --conversation` there were 398 such lines. Piped
into `head`, only the header is visible. 204 of 1,336 agent calls strip `#` lines with grep, which also
removes the lines that report gaps.

**D3. An empty answer does not say what was not searched.** `search X` with no hit prints the header and exits
1. It does not say that tool lines and subagent files were skipped or that other projects exist. By trial on a
fixture:
- `list --containing` and `show --from` do not find words typed in a question dialog (`owner-answer`). This
  machine holds 10 answers in the owner's own words rather than an offered option. `search` finds them.
- The words in a refused call are found only with `search --tools`.
- `--containing` is case-sensitive, and a doubled space or a line break in the quotation defeats it. Neither
  its help nor the handbook says so. The handbook gives `(?i)` for `search` only.
- `search` does not look in results that the harness saved to `tool-results/`.
- Sessions from before the project directory moved (`dev/code/...`) are found only with `--all-projects`. For
  this project that is 19 sessions, 9 with owner messages. Nothing hints at them.

**D4. A subagent cannot be opened by the name the tool prints.** `search --subagents` prints
`c751a0e2/a4cc84d7... L30`. `show c751a0e2/a4cc84d7` and `show <agent id>` both answer `no session is named`. The only
route is `show --subagents`, which prints all of them (89 subagents, 71 MB as JSON with tools) and which
`--from-line`/`--to-line` do not bound: the ten-line range above became 501 KB.

**D5. Attribution that is wrong or unqualified.**
- API errors ("You've hit your weekly limit", "Not logged in") and "No response requested." print as `agent`. The harness
  wrote them (`model` is `<synthetic>`). 22 top-level lines, 6 in the subagent files of knowledge-architect projects.
- 32 messages are suggestions the owner accepted (`promptSource: suggestion_accepted`). They print as `owner`, and help
  calls such lines "typed". The owner sent them but did not word them, which matters when quoting a ruling.
- 9 owner lines carry `textNotTyped` and `mayNotBeTyped` (2.1.354). The reader ignores both. The four I read look like
  the owner's own sentences, and I could not establish what the fields mean.
- 7 owner messages were edited and resent. The withdrawn one prints as an ordinary `owner` line just before its
  replacement. `parentUuid` tells them apart: the first is not on the path to the later lines.
- A message holding only an image prints as an empty `owner` line (fixture only).

**D6. The same conversation can be listed twice.** One Claude file starts with copies of five earlier sessions. Each
is listed as `xxxxxxxx` and `xxxxxxxx#2`, with the same dates and owner counts, and `search` returns each hit twice. Only
the last copy and its continuation are linked.

**D7. A session still running is reported as a defect of the reader.** Reproduced with a half-written last line: `not JSON`,
then a request to report it. Reading the live session itself worked each time.

**D8. Some messages of the agent are dropped without a count.** Thinking blocks are left out. 2,547 of 26,138 hold text,
nearly all under 400 characters. `--conversation` lists what it left out but not these. The owner has accepted
their absence (Q1477 in the design). The silence is what can mislead.

**D9. Every use asks for a report nobody needs.** `budget_usd` and the origin kind `unclassified` make each `list` end with the
request to report a gap. A warning that always fires stops being read.

## 3. Real tasks

| Task | Result |
| --- | --- |
| Find a session by the owner's words | Works for typed and queued text, 28 to 35 s. Fails for dialog answers and other case. |
| Exchange around one line | Correct lines, about 9 s a call, under the header of D2. |
| A branch's sessions | Works for recent branches, including Codex reviewers with `--agent-runs`. The two issues about false and missed sessions could not be rerun: their sessions are no longer on disk. |
| Answer given in a dialog | `show` prints question, options and answer well. All 24 were labelled `owner-answer`. Finding one needs `search --role owner-answer`. |
| Follow a subagent | D4. Attachment is right where checked. |
| Session still running | Works. D7 appears only for a half-written line or a pending Codex call. |

Default `list`: 6 of its 20 rows had `owner 0` and no preview. They are sessions holding only a command such as `/clear`.

## 4. Time and memory (busy machine)

| Command | Time | Peak |
| --- | --- | --- |
| `list` | 21 s | 1.03 GB |
| `list --all-projects` | 46 s | 1.24 GB |
| `list --branch`, `--containing` | 23 to 35 s | 1.0 to 1.2 GB |
| `search`, no subagents | 7 s | 0.24 GB |
| `search --subagents --tools` | 26 s | 1.03 GB |
| `show`, any range | 9 to 11 s | 0.24 to 0.57 GB |
| `grep -r` over the project's store | 3 s | small |

- `list` always reads subagent files, only to count them and their cuts. The peak comes with one 261 MB subagent file.
- `show` reads every top-level file of the project to resolve a handle, so each page of a session costs the same 9 s.

## 5. How agents used it

`usage.py` and `scripts.py` read the Bash calls in the Claude store. The regular expression also catches mentions in
heredocs, and this project tests the command on itself, so treat the counts as orders of magnitude.
- 1,336 calls mention a verb, in 403 sessions or subagents. 454 outputs are recognisably the command's.
- In those 454: `show --full` 159, `--from` 131, `list --containing` 113, `--from-line` 99, `--to-line` 82, `list --branch` 77,
  `--conversation` 73, `--all-projects` 71 with `show`.
- Rarely used: `show --subagents` 4, `list --before` 1, `list --agent-runs` 2, `search --since` 2, `search --branch` 3.
  `search --tool` appears in no recognised output.
- Options guessed that do not exist: `search --session`, `search --containing`, `search --from`. Agents want to search one session.
- 78 of the 403 ran a raw script over the JSONL after using the command. The ones I read wanted one subagent, one whole tool call,
  one long message, token counts, or fields the reader does not expose. About 259 commands post-process `show` with awk, sed or Python,
  for instance to keep only the owner's paragraphs, which `show` cannot select.

Callers: `crates/cli` for the verbs, and `cargo x transcript-kinds`, which includes the reader's files. No CI job runs the verbs. The handbook sends
readers to them from investigate, record, review and the transcript reviewer's role. Without the command, each of these would need its own
script, and the raw file does not make attribution obvious: a `user` line is far more often a tool result or an injected text than the owner.

## 6. Rules, dead code, tests

- `Inventory::unknown_lines` is written and never read. Its comment speaks of "incremental reads", a use that is gone.
- `--json` prints `actor` and `recorded_role`. No code outside the tests reads them.
- The comment on `critical_system_reminder` in `inventory.rs` describes one line about elapsed time. There are now 216, and the
  ones I read are the notice that a background event is not user input. Ignoring them is still right.
- Nothing enforces that a new *field* is noticed. Values are checked, keys are not, which is how D5's fields went unseen.
- Mutations (`mutate.py`): 14 tried, 12 caught by the transcript tests. One more, dropping unattached subagent files, is caught by
  xtask's test. One survived everything I ran: ignoring the `cwd` in a Codex `turn_context`, which is how a
  Codex thread that moves into a worktree matches `--branch`.
- No test covers D1 with a single file, D4, D5's harness fields, or D6's copies.
- I found no test I would call pointless, but I did not judge each of them.

## 7. Open issues

| Issue | Today |
| --- | --- |
| an-unreadable-store-leaves-a-success-exit | Reproduces, and is worse than written (D1). Keep, as a defect. |
| a-live-session-reports-its-unfinished-end-as-a-gap | Reproduces. Keep. |
| class-the-values-new-in-claude-code-2-1-354 | Reproduces, counts higher. Keep. Easy to close. |
| show-s-header-counts-the-session-s-files | Reproduces. Best solved with D2. |
| owner-words-in-a-refused-tool-call | Reproduces on a fixture. I saw no real refusal with words. `toolDenialKind` separates `user-rejected` from `permission-rule` and `automode-blocked`. |
| the-header-s-gap-line-reads-as-covering-the-harness-cuts | No longer in `list`, or for cuts alone. In `show` the line still follows the cuts when there is also a gap. |
| a-session-cron-carry-with-tasks | 10 lines now, all with empty or absent `tasks`. Little reason to keep. |
| two `--branch` issues | Not reproducible from surviving data. |
| Windows | Not tested. |
| worker-activity-beside-reports, project-level redaction file | Wishes, not checked. |

## 8. The current subjects (`the-transcripts.md`, opened after the trials above, while the mutations ran)

False or overtaken today:
- "one session per file, agrees with every file measured": two files here hold several session ids, and the same subject later describes forks.
- "every run reports each" line it does not know: unknown fields, dropped thinking text and withdrawn messages are not reported.
- "A failed store leaves a visible gap": true of a store, but one file fails the whole store.
- `list` has a "count of lines the owner typed": accepted suggestions are counted too.

Describes something I could not find: the "nonprinting review operation" said to share the readers.

Questions left open for a contributor: which options search what, and what an empty answer means. How to read one subagent.
Which harness fields bear on authorship. What to do with withdrawn messages and copied sessions. Why `show` must read the whole project.

## 9. Behaviour of the harnesses seen here

- Claude Code keeps `<session>/remote-control/<session>.jsonl` with its own `subagents/`. In the sessions compared, every message
  and agent file there was also in the main store, so ignoring it loses nothing. A raw `grep -r` counts them twice.
- Codex writes user text both as a `response_item` and as a completed `UserMessage`. Only the second is free of environment text.
- `/clear`, compaction, fork, resume and subprocess all write `derived-from`, with the kind in `via`.

## 10. Not established

Meaning of `textNotTyped`. Windows. A file vanishing during a run. Whether `--branch` finds every session of a branch: I compared it with nothing
independent. Agent use inside Codex sessions was not counted. Subagent files were compared for line kinds only, not text by text.
