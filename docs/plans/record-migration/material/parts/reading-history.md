# How the transcript reader came to work as it does

Question: how did our tool for reading harness transcripts come to work as it does? What did the owner and the agents need from it, what misled them, and what did we learn about the formats? Redaction was left out, as asked.

Checkout: slot 7 at 767ec17aa. Written 24 December 2026.

## 0. What I read, and its limits

- **Git from 1 October** (commits, deleted issues, the design spec of 25 October, the design page at v0.12.0, goals and rejected designs).
- **Local sessions of all projects**, Claude Code and Codex, by owner words and by agent words. The local files start at the end of November 2026, because Claude Code deletes after 30 days. So **the owner's words from October and most of November survive only as quoted by agents in Git**. I mark those "quoted in the spec". I could not check them against a session.
- **150 workflow retrospectives** by heading, and the ones on this tool in full.
- **The kernel log** of 21 to 23 December.
- **The raw JSONL files**, for four counts of my own (scripts `usage.py` here; the others are short and described where used).
- I read the current subjects after the search. I skimmed neither the code nor the tests for correctness; another agent has today's behaviour.

Session references are `session L<line>`. Session `01a27ad6` is the long Codex session, `c751a0e2` the current main one.

## 1. The story in short

| When | What happened | Who was sorry without it |
| --- | --- | --- |
| Before 25 Oct | Each transcript reviewer wrote its own script over the JSONL, from a page of rules in its role | Every review. One script filtered by text and dropped a message of the owner. |
| 25 Oct | `list`, `show`, `search` built, at the owner's request | |
| 31 Oct to 14 Dec | A new kind of line every week or so. Each run asks for it to be reported. | The owner ("quite the burden"), and 41 retrospectives |
| 11 Nov | Cut texts named, `--from-line` | A reviewer read a preview as a whole report. Another extracted 12,209 lines to reach the start of the work. |
| 7 Dec | `--branch` also looks at the working directory | A reviewer who got no session for a branch |
| 17 Dec | Codex, once the owner used it | |
| 19 to 23 Dec | A second reader, inside the journal and the worker manager, built and removed | |
| 23 Dec | `--conversation`, 20 recent sessions, one file in memory | The owner, whose day-old session ended when memory ran out |

## 2. What the owner needed, in their words

### The tool itself (25 October, quoted in `git show 703bbb477:docs/plans/specs/transcript-command.md`, arguments 1, 15, 16, 17)

- "It usually writes a script for that, however this is a lot of work, and prone to mistakes."
- "The command should not just handle extracting the content, but also make any task that requires consulting the transcript simpler to carry, including surveys of past behaviors for example."
- "In particular, one pain point is that when I clear a session to start a new one, the same transcript file is reused by the harness, which often confuses the transcript reviewer." **This premise was wrong**, see 4.1.
- On relying on the format: "Overall, I believe we can rely on the general shape, as long as we report anything not recognized so no one misses one such item."
- On keeping files longer than 30 days: "no need for transcript to be kept longer, this use case only happens occasionally when I have doubts about agent behaviors, and recent usage is usually enough (older than last release of klarch would have little meaning most of the time)".
- On Claude alone: "I only use claude code, so its fine for this command to only handle transcripts from claude code" (criterion K1). It lapsed when the owner took up Codex on 15 December.

The rest of that design was the session's proposal, answered thread by thread with "accepted" or "agreed". That covers the three verbs, the split into sessions, labels in code and finding files by `cwd`. **The owner gave no reason of their own for those.**

### Why it matters to them

- "Actually I believe the transcript reviewer is probably the single best idea I got in this project. It is miraculous in term of the ability to make sure an agent has 1. not forgotten to fix or record anything of value, 2. not overstated my words or invented any fact and 3. not taken any action that I should have been informed of, which are all three extremely important so that a project that is developed fully by agent does not "crumble" due to all sort of documentation and knowledge debt." (01a27ad6 L382, 15 Dec)
- **A request to record.** "I think the reasons for which I value the transcript reviewer have never been recorded in the project actually. We must not forget to do that." (01a27ad6 L461). The current subject paraphrases the three purposes without saying they are the owner's. They are the best answer to "what is this tool for" and deserve the first paragraph.
- "q1454 agreed. The only truly valuable tool we have is being able to easily discover, extract and render transcripts for investigation and storage in git history." (c751a0e2 L335, 22 Dec)
- "I would just keep the transcript extractors tbh." (c751a0e2 L270)

### What they limited or doubted

- "For instance, our claude transcript extractor has been quite the burden, as anthropic adds new kinds of metadata to it close to weekly, often more." (01a27ad6 L2605, 16 Dec). The same complaint is at L337.
- "We'd still need to provide transcript parsing just like we already do though. I can accept that cost given all the other capabilities we are gaining. Also, it seems that cost will soon go down with harnesses starting to all provide stable API to access those transcripts." (L3196). They expected the parser to shrink.
- "there's no need to get the exact usual format for the transcript, as long as you can get something that holds the useful content" (L983). This was about storing one discussion.
- "Recovery through transcript is already fairly efficient without the need for additional tooling." (L32618, on session continuity)
- "Honestly, it would be rare enough that I would still question the practical value of maintaining a search for it." (L38306, on searching *historical* data by the journal, not on `transcript search`)

### Backends

"yes we'll need to refactor the transcript crate to a shape that fits a generic notion and output shape of "transcripts" while pluging in various "backends" for each harness." (L382). This agrees with an agent's proposal.

### Other projects

"extending transcript to other projects would be fairly convenient too tbh" (7a1532b1 L836, 5 Dec). **This asks for something that still does not exist.** The agent understood it as running outside a project that uses our tools and left it as "a separate piece of work". I tried it today from ~/.cache. It answers "no knowledge-architect.toml at or above". No issue holds the wish. `--all-projects`, from 25 October, reads every project but must be run from inside one of ours.

### The list (23 December, c751a0e2)

- L2366: "Maybe it should have a limit and show only the few most recent sessions first btw, with options to show older ones or search through them". The number 20 and the order by last line are the agent's.
- L2477: "yes, hide sessions without owner messages by default. The sessions worth accessing for transcript reviews and for keeping in history are main sessions that exchanged with me so we should give those the most visibility." The "yes" answers an agent's suggestion and the reason is the owner's. That agent decided to keep sessions with lines of unknown author (L2480).

### The conversation view

- 01a27ad6 L90902: "A version with only the texts that were shown to owners, and not tool calls, would be appropriate I think." This is the origin of the need, two days before `--conversation`.
- Q1477, c751a0e2 L2051: "I see some of them but not all. I think the current show should be right". This keeps the short progress messages stored as thinking out of `show`. The hedge matters. Nobody has compared a screen with its file.

### Windows

"I don't know the shape of what claude code on windows does" (1e82b811 L309, 25 Nov). Kept out on purpose.

## 3. The incidents, and what each behaviour protects

### 3.1 Labels: who wrote a line

| Incident | Date and source | What it changed |
| --- | --- | --- |
| A script filtered on text and dropped one of the owner's messages | before 1 Oct, c557d35fa. Written into the first version of the reviewer. No session or date is given, so it probably comes from an earlier project. | Select by fields |
| Counting compactions by searching for the marker also counted lines that quoted it | 2 Oct, 19312941d | Same lesson, a second time |
| The first draft labelled every workflow agent's task as the owner's | 25 Oct, 1e77f453a, found by running it on real files | Lines without fields in a subagent file are `dispatch` |
| Interrupts and `!` commands had no label, so a reader filtering on the owner missed them | 25 Oct, retrospective C1 | `owner-interrupt`, `owner-shell`. The second was a default the owner accepted. |
| An issue said no field marks an interrupt. A count of keys found `interruptedMessageId`. | 31 Oct, d1f26c261 | Count keys before saying that a field is missing |
| A brief carrying that key with a null value read as the owner's | 31 Oct, 122fab0a1 | The key must hold a string |
| Two sessions spent a finding on `claude -p` prompts, which the reader left unlabelled on purpose. One could not locate them. | 14 Nov to 17 Dec, 316101f46 | `unattributed`, no warning |
| A message typed mid-turn, an answer in a dialog | known before the tool, in the role's rules | `owner-queued`, `owner-answer` |

The two early incidents and the design's own trial support one rule: **use the harness's fields, and read text only where no field places the line.** The long argument in the current subject about which text rows are not "substrings" came from defending a goal's wording (its ruled-out case, 6 November). No reader ever met that distinction. It can go, leaving a table of labels.

### 3.2 Sessions, files and handles

- **The split at a change of id or at a new root was built for a fear.** The owner believed `/clear` reused the file. The session showed on two files of the owner's own test that it does not (spec, arguments 4, 7, 12, 13). It kept a rule that works either way. **Every file measured held one session.** Its only real payoff came later, by accident: a forked session copies an earlier conversation, and that file holds two roots. Two such files were seen (eefb894e3 and `design@transcript@transcript-session-split`).
- **`#2` handles** follow from that split. An adversarial reviewer first built the collision by hand (5711208f5, F2). On 11 November no two sessions on the machine shared a prefix. This is a constructed case.
- **Subagent placement by `toolUseId`.** Measured over 2,573 files on 12 November: "no file measured needs the call or the fallbacks". Constructed.
- **Forks.** A real incident. A review missed the work of a session because `list --containing` listed only the file it had been forked from. The reviewer found the rest by searching for later messages (retrospective, then `list-containing-misses-a-fork-s-continuation`).
- **Reading the file once.** The issue of 16 November says "Reasoned from the code, not reproduced". Nobody had the panic. The change of 17 December reproduced it with a test that replaces the file.
- **Reports from a workflow's agents** are in a journal the reader ignores on purpose. A reviewer could not check them (retrospective C2, "invisible to the transcript command"). The harness side is in `grounding@harnesses@claude-workflows`. Nothing in this crate says so.

### 3.3 Finding a session

- **By the owner's words.** This is what people use. In about four weeks of local sessions I counted 428 `list --containing` against 172 `list --branch`, 344 `show --from`, 255 `--from-line`, 230 `--conversation` (two days old) and 446 `--full`. Of 2,261 calls 1,795 were by subagents. The count takes commands as typed, so a loop counts once and quoted commands count too.
- **A non-breaking space** in the owner's message once made `--containing` find nothing (retrospective of 31 Oct). Hence the tolerance for spaces. That is a real failure.
- **By branch.** A real miss: work from a worktree, the filter printed nothing, exit 1 (thaum, 3 Nov). A real false hit: three reviewers read a session that had only shared the checkout. Both follow from one fact. `gitBranch` is the branch of the checkout when the line was written. It says nothing about who worked on what. Both issues stay open, less often met since sessions got their own worktrees.
- **By directory.** Matching `cwd` was chosen over recomputing the harness's directory name. The argument was sound and documented. On 25 October the last transcript reviewer found that a review running in its own worktree saw no session of the main checkout (252c28c67), which is why the principal checkout counts too.
- **A project that moved.** Still a trap, and it cost this migration: "The project had been cloned under several names, and the first search missed most of the owner's words" (process-notes.md). I tried it. `list --containing` for words of 5 December finds nothing, exit 1, and gives no hint. With `--all-projects` it finds the session, under ~/dev/code/. **No issue holds this.** A line "nothing here; try --all-projects" would have been enough.

### 3.4 Unknown formats

- The owner's condition is in section 2. The rest is the session's: a header that ends by asking for a finding in the retrospective.
- **What it cost.** 41 of 150 workflow retrospectives have a heading that reports an unrecognised or unlabelled value. Often several files report the same one. Issues were opened, classed and closed about eight times.
- **What it brought.** Most values were classed "ignored on purpose". Some changed what a reader sees: the model's refusal of a turn, a fork's first line, the owner's `!` commands, `/compact` and `/restart` without `commandRun`, and task notifications without an origin. So the report does find things.
- **Nobody weighed** whether a new metadata type, which cannot be a message, deserves the same alarm as an unknown author. The owner said "anything not recognized" in October and complained of the burden in December. No one put the two together. See question 1.
- **Today** the header reports `budget_usd` (134 lines) and `origin.kind` `unclassified` (169) in every run, a day after both were filed.
- The incident of the pipeline that read 42 of 963 files is real (31 Oct). `find` had `-mindepth` and `-maxdepth`, which apply to the whole command. It explains `cargo x transcript-kinds`.

### 3.5 Text the harness cut

- **Real.** Three reports reached a session as 2 KB previews. The transcript reviewer read the whole files by hand, and one held "the item met outside the task that became its first major finding". Nothing in the extraction showed the cut.
- **The remedy then buried the answer.** From 25 November at least eight retrospectives complain of notices about other sessions' files. On 23 December an agent whose output is shortened saw 2,609 notices and no session. `list` and `search` now count them.
- **`show` still has the problem.** `show c751a0e2 --from-line 2324 --to-line 2324` prints one message under **60 cut notices, 16 KB in all**, none in the range asked for. It hid the answer from me twice today, since I read the first 14,000 characters. The current design states that a bound does not remove a notice. It gives no incident for that. No issue holds it.
- **A false alarm.** Test output that quoted the marker was reported as a real cut with impossible paths, and several sessions kept it for their retrospectives (0cd7bacd L2978, c2ce8874 L3909, a3408280 L1775). Hence the "possible" cuts.
- **Codex cuts are never reported.** The reader has no code for them. I counted 6,545 tool results in local Codex files that open with "Warning: truncated output (original token count: N)", versions 0.177.4 to 0.179.0, median 1,581 tokens originally, largest 264,621. The header of a range holding two of them says nothing. The separate `CommandExecution` record can hold more of the text, up to 65,536 characters in what I saw. Neither the design nor an issue says that this part covers Claude only.

### 3.6 Memory

- **21 or 22 December**, first sign: a klarch process killed at 6.6 GiB, cause not established (c0935cac5).
- **23 December, 13:54:48.** The kernel killed `klarch` with 15,535,952 kB resident (14.8 GiB). The terminal and the owner's day-old session went with it. The commands show how: **two of the four reviewers we had just launched ran `transcript list` within half a second**, at 12:54:18.997 and 12:54:19.303 UTC (agents aed18bd7 and a470204d). The design says that listing "once ended" the session. It leaves out that it took two at once.
- The owner: "fix the transcript list memory use in priority, because it caused the interruption of this session last time by oom and I had to restart it by hand." (c751a0e2 L2324)
- **Cause.** Every line of 4 GB was kept until the end. **Repair** 193b4e7d9: 12.9 GB down to 1.1 for `list`. Another reader compared old and new on 12,684 pairs of commands without a difference that mattered, and found that `cargo x transcript-kinds` still had the defect (616e3ead3). My own search by owner role over all projects peaked at 257 MB in 10 seconds.
- The current page says that memory "ran out twice more … Those times other programs were the largest" in `design@worktree-pool@…` (slots.md:41). For 23 December the other program was this one. True there, and easy to misread.
- Under a memory limit one harness's history was reported "unavailable" with exit 0. That is the open issue on an unreadable store, and it came from a real run.

### 3.7 Codex

- The owner started with Codex on 15 December. An agent hoped to use the app-server API instead of the files. Trying it changed the plan: it listed no children and lost the ids of tool calls (e6382df82).
- The reader then missed tool arguments and results of MCP calls (01a27ad6 L38460, 18 Dec) and the mark of an aborted turn (2b9a11488). Both were found in use or review.
- Codex's briefs to its agents are encrypted, so a reviewer sees the answer and not the question.

### 3.8 The second reader

From 17 to 23 December a journal, a "review operation" and a live follower also read transcripts. Usage before removal: 4,240 of 4,628 entries were copies of our own commands. The owner: "It was overengineered due to unsufficient thought put into what are the responsibilities and tools of a transcript reviewer." (c751a0e2 L335). The lesson is in the current subject and is worth keeping.

## 4. What describes the harnesses, and where it belongs

`grounding-area@harnesses` is "What we observed, measured or read about the harnesses", and names the transcript reader as a user. I searched it for each fact below. Except where marked, **none is there**. They sit inside design arguments of this crate, so they would leave with it.

### 4.1 Claude Code

| Fact | How known | Already in harnesses? |
| --- | --- | --- |
| Files are at `$CLAUDE_CONFIG_DIR/projects/<dir>/<sessionId>.jsonl`, else ~/.claude. `<dir>` is the path with other characters as `-`, cut at 200 with a hash. `CLAUDE_CODE_PROJECT_DIR_NAME` overrides it. | Documentation, 25 Oct | No |
| "The entry format is internal to Claude Code and changes between versions, so scripts that parse these files directly can break on any release" | Documentation | No |
| `/clear` starts a new file and id. New lines carry the old id in `session_id`, and the process keeps the old id in its paths. | Owner's test, 2 files, 2.1.306 to 2.1.310 | No |
| A resume appends to the old file, a compaction stays in the file with a `compact_boundary` whose parent is null | 3 of 3, 7 of 7, same versions | No |
| A fork copies the earlier conversation into a new file with a `derived-from` line `via` `fork` | 2 files | No |
| A subagent's file is `<sessionId>/subagents/agent-<id>.jsonl`, with a `.meta.json`. A workflow's agents are one level deeper, with a `journal.jsonl` holding their replies. | 2,573 files, 12 Nov | Only that workflow replies stay out of the conversation |
| A forked agent's file opens with `fork-context-ref` | 8 lines, 7 Nov | No |
| Which fields tell the author: `origin.kind`, `isMeta`, `isCompactSummary`, `interruptedMessageId`, `turnOrigin`/`promptSource` `sdk`. A typed message has `origin.kind` `human`. | Counts of 31 Oct, 7 and 11 Nov, 17 Dec | No |
| Owner's messages copied into agents. They arrive as `queued_command` with `isMeta`, `origin.kind` `unclassified` and `forwardedIntent`. | My count today: 525 lines, all in subagent files, 2.1.347 and 2.1.354 | The copying is there, "documented nowhere". The marks are not. |
| `gitBranch` is the checkout's branch when the line is written | 80036d81, 1,282 lines, 14 Nov | In part, `grounding@harnesses@claude-worktree-transcript` |
| Two kinds of cut: `... (truncated N chars, full result in <path>)` in 2.1.316 and 2.1.321, and `<persisted-output>` with a 2 KB preview and a file in `tool-results/` | 4,862 files, 17 Dec: 2,965 previews | No. The 30,000-byte limit of Bash is in `grounding@methodology@handbook-file-reads`, which also describes a harness. |
| Short progress messages can be stored as `thinking` | 31 of 167 blocks in one session, 2.1.354 | No |
| Transcripts go after 30 days (`cleanupPeriodDays`) | Documentation, and the files here | Yes |

### 4.2 Codex

| Fact | Already in harnesses? |
| --- | --- |
| The whole of `grounding@transcript@codex-history-discovery`: the API omits children and call ids, 17 of 76 children start with the parent's history, a user-role line can be environment text | No. It is in this crate's grounding. It describes Codex only and belongs there. |
| Files are under `CODEX_HOME` or ~/.codex, in `sessions/YYYY/MM/DD/` and `archived_sessions/` | No |
| Results shortened with "Warning: truncated output", see 3.5 | No. One measurement of the budget is in methodology's grounding. |
| Assignments to agents are encrypted | Yes |

`grounding-area@transcript@xdg-base-directory` serves redaction and is no harness fact.

## 5. The current subjects, argument by argument

| Subject | Verdict |
| --- | --- |
| transcript-command-reads-any-project | **Supported** by the owner's request. The title is wrong: it needs one of our projects. The "maintenance tool" rival is the session's. The journal paragraph is supported. |
| transcript-runs-whatever-the-declared-harness | Derived. No incident. "Search both stores together" came with Codex and nobody weighed it. One sentence is enough. |
| codex-history-source | **Supported** by a measurement and a failed attempt. Move the format facts. |
| session-snapshot | Constructed. Mention it in the memory subject, which depends on it. |
| transcript-query-verbs | Three verbs: proposal accepted. The page of options repeats `--help`. "How many sessions" is **supported** by the owner. The rival "one verb that prints a whole extraction" was nobody's proposal. |
| branch-sessions | **Supported** by two real failures. |
| show-bounds | `--from-line` and `--to` **supported** by real cases. The argument against `--from` matching any line is the session's. |
| conversation-view | **Supported**, except that "Why not choose the speakers" is the agent's own argument. It is sound. Quote Q1477 with its hedge. |
| transcript-session-split | The facts are supported. The rule has no incident except forks. Say that it was built for a belief about `/clear` that turned out false. |
| subagent-file | Fact supported, fallbacks constructed. |
| one-handle | Constructed. Two sentences. |
| labels-in-code | The rule is **supported**, the defence of "never by a substring" is not needed. |
| tolerated-and-reported | **Supported** by the owner, with their condition. Its cost is missing. claude-code-log's issue 116 is real evidence but was only cited once by an agent. |
| classed-on-the-inventory | **Supported** by the 42 of 963. |
| cut-text-reported | **Supported**. The rule for `show` under a range is not, and hurts. |
| one-file-in-memory | **Supported** by the kernel log. Add that two ran at once. |
| directory-resolution | Supported by the documentation and the review of 25 October. The "removed checkout reused by another project" is constructed. |

## 6. Open issues of the crate

| Issue | Does it still hold? |
| --- | --- |
| a-live-session-reports-its-unfinished-end-as-a-gap | Yes. Today's `list` reports 7 Codex "call without recorded result". |
| class-the-values-new-in-claude-code-2-1-354 | Yes, and easy. The marks of a forwarded message are in 4.1. It counts 70 lines, I count 525 over all projects. |
| an-unreadable-store-leaves-a-success-exit | Yes, from a real run |
| list-branch-lists / list-branch-misses | Yes, both from real reviews. One fact explains both, so one issue would do. |
| owner-words-in-a-refused-tool-call | Yes, with no real example so far |
| show-s-header-counts-the-session-s-files | A session once told the owner something false because of it. A fix was built (49a842737) and dropped, for a reason about the header being a contract that no longer applies. |
| the-header-s-gap-line | Weak. "No reader has yet reported a cut as a gap", but sessions did keep cuts "for the retrospective, as the command asks" (ad076ad5 L4067, a3408280 L1775), so somebody has. In `list` the cuts now come after the line. |
| a-session-cron-carry | Speculative, one line ever seen |
| the-transcripts-of-a-windows-machine | Yes, waiting on the owner's choice to leave Windows |
| worker-activity-beside-reports | A wish with an incident (the owner doubting four fast searches) |

**Without an issue:** the cut notices of `show` (3.5), Codex cuts (3.5), a project that moved (3.3), use outside our projects (section 2), and workflow agents' reports (3.2).

## 7. What nobody weighed

- Whether unknown metadata deserves an alarm like an unknown author.
- Why cut notices ignore the range asked of `show`.
- The numbers 40, 5, 80 and 200, "defaults of this spec, the owner's to reset; none is a measurement". 20 sessions is also a guess.
- Whether searching Claude and Codex together should be the default.

## 8. Questions only the owner can answer

1. **Should every new metadata type still ask to be reported?** You asked for "anything not recognized" in October, and in December called the weekly additions "quite the burden". 41 retrospectives carried such a report. *Recommendation:* ask for a report only when a line could hold a message or its author is unknown. Count the rest in one line without a request.
2. **Do you still want `transcript` to work outside a project that uses our tools?** You called it "fairly convenient too tbh" on 5 December. *Recommendation:* yes, as an issue. The reader needs nothing of the project except its root.
