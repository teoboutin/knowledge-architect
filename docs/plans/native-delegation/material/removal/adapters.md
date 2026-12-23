# What the harness adapters know, and what would be lost with them

Checkout: main at 3073f9161. Date: 23 December 2026. Installed: Claude Code 2.1.354, codex-cli 0.179.0, Linux.

**Question.** What do crates/harnesses and crates/cli/src/cli/operation/workers.rs, their history and the
trials behind them know about Claude Code, Codex or anything else that someone could need once the crates are
gone? Who launches `claude -p` or `codex exec` by script, parses their output, debugs an agent definition or
writes another integration?

**Evidence labels**

| Label | Meaning |
| --- | --- |
| Observed (then) | A trial recorded in the material, with the version it names |
| Probed (today) | My free probe: installed binary, scratch home, dummy key, scripted server on 127.0.0.1 in place of the model. Shows what the harness sends, accepts and prints. Says nothing about a model. Scripts in probe/ here. |
| Help / Documented | Installed `--help`, or the vendor's page read today (copies in docs-read/) |
| Assumed | Encoded in code or prose with no evidence I could find |

"Lacking" means I found it nowhere outside crates/harnesses, crates/execution, crates/agents, crates/orchestration
and docs/plans, which all go or get retired. I searched the places named in the assignment by term and by reading
the likely documents (native-agents.md, handbook-reads.md, codex-history.md, setup.md, review.md, transcript
design and inventory, worktree-pool design, docs/design/agent-configuration.md).

## Do this whatever else you decide

### 0. Seven surviving files cite registers that disappear

`git grep -E 'harnesses@|@claude@|@codex@'` outside crates/harnesses and docs/plans, less one in crates/orchestration:

| Cited | From |
| --- | --- |
| `grounding@harnesses@claude-worktree-entry` | methodology delivering-instructions.md:478, worktree-pool feature-worktrees.md:22 |
| `grounding@harnesses@claude-worktree-transcript` | transcript the-transcripts.md:189 |
| `grounding-area@harnesses@claude-worktrees` | knowledge kinds-of-account.md:295 |
| `grounding@harnesses@worker-web-access` | methodology investigation-and-review.md:336 |
| `former design adapter-boundary (harnesses)` | methodology components-and-consumer-interfaces.md:31, docs/design/agent-configuration.md:65,70 |
| `former design worker-selection (harnesses)` | docs/design/agent-configuration.md:65,69 |

kinds-of-account.md:285-295 tells the story of an earlier deletion that left these very findings without a home.
Its last sentence names the home we are about to delete.

**Proposal.** Move crates/harnesses/docs/grounding/claude-worktrees.md and external-sources.md whole to
crates/knowledge/methodology/docs/grounding/, beside native-agents.md, and retarget the citations. In
external-sources.md, replace "the adapter arguments at ..." by the arguments themselves (finding 1), since a reader
could no longer look them up. components-and-consumer-interfaces.md needs another example or the past tense.

I suggest one new grounding document there for findings 1 to 9, for example headless-runs.md, titled "Running
Claude Code and Codex from a script". Methodology already holds the native agent evidence. The owner may prefer a
home under docs/grounding/ at the root, because transcript and worktree-pool cite it too.

## Findings, by value

### 1. The two command lines that work, and what each argument is for

- **Conditions.** Claude Code 2.1.347 to 2.1.353, Codex 0.177.4 to 0.179.0, with real models. A worker read a random
  value from a file, wrote a copy in another directory and ignored planted instruction files. Later workers read Git
  history, edited a tracked file and ran a Cargo test. **Observed (then)**.
- **Evidence.** claude/src/lib.rs:47-86, codex/src/lib.rs:43-70, `live_read` in both tests.rs, messages of
  aa5e71d51, 978671a60, 8f71557b9, 9b94c2aa8.
- **Surviving record.** Fragments of the commands in handbook-reads.md. The combination and its reasons: lacking.
- **For** anyone launching either program by script, including from another harness.

Proposed wording (grounding, the core of headless-runs.md):

> Our worker manager used these until December 2026. Prompt on stdin, process started in the scratch directory.
>
> ```sh
> CLAUDE_CODE_DISABLE_CLAUDE_MDS=1 claude -p --verbose --output-format stream-json \
>   --system-prompt "$BRIEF" --session-id "$UUID" --strict-mcp-config --disable-slash-commands \
>   --setting-sources "" --permission-mode dontAsk --tools "$TOOLS" --allowedTools "$TOOLS" \
>   --add-dir "$CHECKOUT"
>
> codex exec --json --ignore-user-config --sandbox workspace-write --skip-git-repo-check \
>   -c project_doc_max_bytes=0 --add-dir "$CHECKOUT" -C "$SCRATCH" -
> ```
>
> | Argument | Why |
> | --- | --- |
> | Prompt on stdin | `--tools`, `--allowedTools` and `--add-dir` take several values and swallow a prompt placed after them. Claude then reports that no input was provided. |
> | `--verbose` | `claude -p` refuses `stream-json` without it, exit 1. |
> | `--tools` and `--allowedTools` | The first chooses which built-in tools exist, the second which run without a prompt. With `dontAsk` a tool only offered is refused when it needs permission. |
> | WebSearch and WebFetch | Searching for a page and reading it are different tools. |
> | `--add-dir` on Claude | Extends the working directories. The shell stays unconfined. Isolation has to come from outside. |
> | `--skip-git-repo-check` | The scratch directory need not be a repository. |
> | `-C` as well as the process directory | Needed when resuming. See below. |
>
> Leave out what isolates the session when you want the project's instructions. These flags hide AGENTS.md.

The stdin, `--verbose` and exit code rows are **probed** (probe/t1.sh A, I). The code never said why it used stdin.
The two-tool-lists row is **documented** (cli.md) and in design@claude@independent-print.

### 2. What keeps instruction files and project agents out of a `claude -p` session

- **Surviving record.** native-agents.md, "A CLAUDE.md in the project", records that in new directories neither
  file reached `claude -p` and suspects missing trust. My probe weakens that explanation. The effect of the
  flags: lacking.
- **Evidence.** The adapter's test planted CLAUDE.md files only and applied both controls at once, so it could not
  say which one worked (**assumed** that both were needed). The documented scope of the variable names CLAUDE.md
  files (envvars.md:264) and does not mention AGENTS.md. **Probed today** on 2.1.354 (t3.sh, t4.sh), never trusted
  unless said:

| Session | CLAUDE.md in cwd | AGENTS.md in cwd and above | `--agent` from the project |
| --- | --- | --- | --- |
| Default | Loaded, trusted or not | Loaded, when no other CLAUDE.md counts | Found, role loaded |
| `CLAUDE_CODE_DISABLE_CLAUDE_MDS=1` | Not loaded | Not loaded | Found, role loaded |
| `--setting-sources ""` | Not loaded | Not loaded | **"not found", only built-in agents** |
| `--setting-sources project` | Loaded | Loaded | Not tried |

A third surprise explains probes that saw no AGENTS.md. With a scratch HOME, the machine's real
~/.claude/CLAUDE.md is an ordinary `.claude/CLAUDE.md` in a directory above the session. It is loaded as such and
switches AGENTS.md off. With that directory masked by bwrap, AGENTS.md arrived. harness-capabilities.md section 2
suspected this and left it open.

- **For** anyone debugging why a definition or AGENTS.md is missing, or running isolated probes.

Proposed wording (extend `grounding@methodology@native-agent-definitions`, and correct the last paragraph of
`native-delivery-trial`):

> `--setting-sources ""` removes more than settings. In a probe of 2.1.354 the session received neither CLAUDE.md
> nor AGENTS.md, and `--agent` could not find a project agent. `CLAUDE_CODE_DISABLE_CLAUDE_MDS=1` removes both
> instruction files and keeps the project's agents. The documentation mentions only CLAUDE.md. An untrusted
> directory did not prevent CLAUDE.md or AGENTS.md from loading.
>
> A probe with its own HOME, run anywhere below the real home directory, still finds ~/.claude/CLAUDE.md as a file of
> a parent directory. It then loses AGENTS.md. Hide that directory, or run elsewhere.

Limit: dummy API key and scratch configuration. I did not repeat the original trial that found neither file.

### 3. Resuming Codex keeps the old directory and the old write access

- **Observed (then)**, 0.179.0: "Codex reused a reassigned path when resumed from a new directory without an explicit
  working root" (`git show 3cf8078f3^:docs/plans/agent-operations/README.md`, table of probes). Reason for `-C` in
  codex design general.md:13-17 and test `continuation_command`.
- **Probed today** (t2.sh, t5.sh), reading `turn_context` in the rollout: resumed from another directory without `-C`,
  the thread stayed in the first directory. With `-C` it moved. **`--add-dir` directories of earlier turns stayed
  writable.** A resume with `--add-dir cx4` had both cx3 and cx4. A resume with `--ignore-user-config` and no
  `--sandbox` ran read-only.
- **Help and probe.** `-C`, `--add-dir` and `--sandbox` are not accepted after `resume` (exit 2). They go before it.
- The manager assumed that only the conversation carried over ("Only the provider conversation and the intended
  subject carry over", worker-exchanges plan; agents design `worker-response`). The accumulated write access
  contradicts that. A worker resumed after its slot was handed to someone else could still write there.
- **Surviving record.** Lacking. native-agents.md covers `followup_task`, where the child has the parent's directory.
- **For** anyone going back to a Codex session after a checkout changed hands.

> `codex exec -C <dir> --add-dir <dir> --sandbox workspace-write resume <id> -` continues a thread. The options must
> precede `resume`. Without `-C` the thread keeps its first directory, wherever the command runs. Directories
> added on earlier turns stay writable, and a new `--add-dir` adds to them. If one has since been given to someone
> else, start a new thread. Repeat `--sandbox`, as a resume without it ran read-only when the user configuration
> was ignored. (0.179.0, probed 23 December 2026)

### 4. Resuming Claude moves the directory and keeps the first system prompt

- **Observed (then)**, 2.1.353, real model: a second print invocation with `--resume` recovered a key given only on the
  first turn and reported the new directory from `pwd` (claude design general.md:7-10, 9b94c2aa8).
- **Probed today:** resuming from another directory worked, and the request told the model the new directory. A
  different `--system-prompt` was **ignored**: the first one was sent. Documented (cli.md:186): the recorded prompt is
  used until compaction, unless `--system-prompt-snapshot off`. An id used before cannot be passed to `--session-id`
  again ("already in use", exit 1). An unknown id exits 1.
- The manager relied on its system prompt being constant, so it never met this.
- **Surviving record.** Lacking.
- **For** anyone who goes back to a reviewer with changed instructions.

> `claude -p --resume <id>` continues a session from any directory and starts in the new one. It keeps the system
> prompt of the first run. Put changed instructions in the message, or pass `--system-prompt-snapshot off`.
> Choose the id yourself with `--session-id <uuid>` so that you know it even if the run dies before printing. Asking
> for an id does not show that the session exists. Only the `init` row does.

Documented and worth a clause: before 2.1.223 the search by id covered only the current project and its worktrees.

### 5. How to tell success from failure in each output stream

- **Evidence.** claude/src/wire.rs, codex/src/wire.rs and their tests, sanitised from real streams of 2.1.347 and
  0.177.4 to 0.179.0. Completed by **probes today**. Neither decoder survives.
- **Surviving record.** Lacking. The transcript crate reads stored files, whose rows differ from these streams.
- **For** scripts, CI and a future integration.

> **Claude, `stream-json`.** Every row carries `session_id`. In the runs we read, `system`/`init` came first and one
> `result` closed the answer. Conversation rows and `rate_limit_event` come between.
>
> - Read `is_error` before `result`. An API failure has `subtype: "success"`, `is_error: true`, the error message as the
>   `result` text and exit 1. Limits have their own subtypes: `error_max_turns`, `error_max_budget_usd`,
>   `error_during_execution`, `error_max_structured_output_retries`.
> - A failed `--resume` prints a `result` with no `init` before it. A refused option prints no JSON at all.
> - Rows can follow the result (see the next finding).
> - After background work, `result` holds only the last turn. From 2.1.353 `earlier_results` holds the others.
> - Cost after `--resume` includes the earlier runs.
>
> **Codex, `--json`.** `thread.started` (`thread_id`), `turn.started`, `item.*`, then `turn.completed` or `turn.failed`.
>
> - An `agent_message` has `phase` `commentary` or `final_answer`. Commentary is progress. The phase is absent when
>   the model server sends none.
> - An item of type `error` can be a warning. We saw one, with `severity: "warning"`, before `turn.started`. A row
>   `{"type":"error"}` can report a reconnection in the middle of a turn. Only `turn.failed` ends it.
> - A failed turn exits 1, a refused option 2. A failed `resume` prints nothing on stdout.
> - Usage after `resume` includes the earlier turns.
>
> Keep an answer you have received even if a later row or the exit code reports a failure. Then judge it.

**A correction to the code.** The Codex decoder treats an `error` item, a top-level `error` and an unexpected order as
fatal (codex/src/wire.rs:77 and 98). That was **assumed**. A model without metadata or a short network loss
would have made it reject a good run. I saw both rows today with no server listening. I did not see a turn recover
afterwards. Whoever takes the code from Git history should know.

### 6. Killing the harness may leave its commands running, and the session survives

- **Observed (then)**, 2.1.347 and 0.179.0 (3cf8078f3^:docs/plans/agent-operations/README.md): killing Claude's process
  group left a command able to write later. Stopping a transient systemd user scope stopped one, in a separate
  trial. Both sessions, killed during a command, could be resumed and remembered earlier turns. Claude's transcript
  gained an interruption message with an unknown tool outcome, while the command had in fact finished.
- **Also.** crates/agents design `cli-supervision` and execution design `worker-scope` build on this and disappear.
- **Surviving record.** Lacking. The review method says to check that nothing runs before releasing a slot, without
  this reason.
- **For** anyone who times out or cancels a run, then reuses its directory.

> A command started by Claude Code 2.1.347 survived the death of the harness's process group and wrote a file
> afterwards. `timeout claude -p ...` therefore does not show that a checkout is free. A systemd user scope
> (`systemd-run --user --scope`) contained a command in our trial. The interrupted session could still be resumed.
> It does not know whether its last command finished. Check the files.

### 7. A row can follow Claude's result, depending on the environment inherited

- **Observed (then)**, 2.1.347: one `system` row of subtype `task_summary` came after `result` in all 11 streams with a
  tool call and an inherited `CLAUDE_CODE_ENVIRONMENT_KIND=bridge`, as under Remote Control. It came in neither the
  one without that variable, nor the four without any `CLAUDE*` variable, nor seven streams without a tool call.
  A strict parser had discarded a finished answer. Message of 5d7cc192e, wire.rs comment, `only_notices_follow_the_result`.
- **Surviving record.** Lacking. No late row of Codex was seen.
- **For** anyone launching `claude` from inside a Claude session. That shell carries some twenty `CLAUDE*` variables
  today (names checked in mine), including `CLAUDE_CODE_SESSION_ID` and `CLAUDE_CODE_ENVIRONMENT_KIND`.

> A `claude -p` started from a Claude session inherits its `CLAUDE*` variables, and they can change its output. In
> 2.1.347 one of them added a `system` row after the `result`. Accept later `system` rows. Treat a second `result` or
> a new `init` as an error. Start from a clean environment when you compare runs.

### 8. What the Codex sandbox allows

- **Observed (then)**, 0.179.0: under `workspace-write`, builds and tests ran in a slot with dependencies available
  offline. Staging in a linked worktree outside the common Git directory failed because the index lock was on a
  read-only filesystem. A new repository in scratch could stage (b31389f33^:docs/plans/specs/worker-investigation/
  README.md). "The Codex sandbox hid the supervising process directory" (f34e560dc), so a launcher could not be reached that way.
- **Probed today:** the policy recorded in the rollout has `network_access: false` and leaves the temporary directories
  writable. `codex exec` keeps `approval_policy: on-request` and warns that it rejects every request. Without
  `--sandbox` or user configuration it is read-only.
- **Surviving record.** Partly. setup.md and native-agents.md say which directories a child can write. The network, `.git`
  and approvals under `exec`: lacking.
- **For** anyone asking a Codex session or agent to commit, build or fetch.

> Under `workspace-write`, shell commands have no network, and `.git` is read-only even for an added linked worktree. A
> build needs its dependencies already downloaded, and `git add` fails. Use a repository in scratch for a trial, or
> add the clone's Git directory, which exposes every branch. `codex exec` cannot ask anyone. A command that needs approval is refused.

The last trial added the Git directory on purpose. The adapter's rule was never to. Record both with the trade.

### 9. A successful sign-in check says little

- `claude auth status` and `codex login status` exit 0 when signed in and 1 when not (**probed today**). With a dummy
  API key, Claude reported `loggedIn: true` and exit 0.
- The adapter discarded the output, which names the account, and never treated success as proof of quota, model access
  or permission (design `worker-selection`, `client-readiness`). `--ignore-user-config` keeps the sign-in (help).
- **Surviving record.** Lacking. Low cost, one sentence in headless-runs.md.

### 10. A fetched manual can be a preview

external-sources.md: WebFetch returned 2 KB of an 89.5 KB page and a path, and the section sought was only in the
saved file. The investigate method and roles teach the remedy. The trial is the evidence for it. **Keep by moving**
(finding 0). The Codex half shows a native web lookup with `--ignore-user-config` under `workspace-write`, although
the shell has no network. That contrast deserves a sentence.

### 11. Terms of use for scripted runs

design@claude@independent-print links the vendor's [usage guidance](https://support.claude.com/en/articles/15036540-use-the-claude-agent-sdk-with-your-claude-plan)
and [authentication conditions](https://code.claude.com/docs/en/legal-and-compliance). The retired plan adds: "The user
signs into the unmodified binary directly. Never collect credentials or route other users' traffic through that
account" (b6ce331ed^, worker-backend). **Documented** then. I did not reread the terms. Surviving record: lacking.
Suggest one sentence with both links in `design@knowledge-architect@supported-clients`, which already says never to infer
authority to spend quota.

### 12. Rules worth keeping from the two shared designs

`supported-clients` relies on both. Merge into it, in its own words:

> Keep reading a transcript free of any need to sign in or launch. Never substitute another provider when a model or an
> account is unavailable. A client's default says nothing about the exact model. Keep real sessions, credentials
> and raw streams out of test fixtures. Recheck the installed options before changing how something is launched.

The no-login rule for transcripts also belongs to crates/transcript. Its design covers the choice of a direct reader
and does not state this rule. The fixture rule is in codex-history.md for Codex only.

### 13. Prompt cache

Retired plan, b6ce331ed^ worker-backend: among 960 reviewers, 4.34% of the first request's input and 97.08% of later input
came from cache. Among 1,241 searchers, 14.81% and 91.15%. The median first reviewer request read none and wrote about
39,286 tokens. Later trials: resumption showed cache reads, and shared text alone did not reliably help other
assignments. Surviving record: lacking. Useful when judging the cost of many readers against going back to one. Suggest
a short entry in `grounding@methodology@workflow-experience`, marked as historical and Opus 5.5.

## An earlier loss of the same kind

v0.12.0:crates/agent-skills/docs/grounding/claude-code-memory.md has **no pointer in the surviving record**, unlike
claude-code-worktrees.md. It holds trials on 2.1.337: a session in a pool slot loads the principal checkout's
CLAUDE.local.md and not its CLAUDE.md. A CLAUDE.local.md above a session also switches AGENTS.md off for it
(documented, memory.md). So one such file in the principal checkout would silently remove AGENTS.md from every session
started in a slot or feature worktree. **Inferred** from the two, not tried. Suggest a sentence beside "A CLAUDE.md in the project", with the
`git show` command. The same applies to probe details of claude-code-worktrees.md, which claude-worktrees.md does point to.

## For the readers of the neighbouring crates

I read these for context only. Check that someone claims them.

- agents: a subagent hung 53 minutes on a command reading stdin (open issue).
- execution: how to recover when a runner dies between spawning the scope and entering it. Two workers reporting one session id.
- orchestration: hand-back while an agent's own agents run, with two anthropics/claude-code issue numbers. The search
  list cut to a preview. The hard limit of 15 minutes that stopped three of six searches.
- docs/plans/native-delegation/material/harness-capabilities.md: much detail that native-agents.md does not repeat, such as
  `codex exec` ending while a child still runs, and the length limit on Claude reports. It goes when the plan is retired.

## Considered and not worth keeping

| Material | Why not |
| --- | --- |
| The issue "A refused Claude stream reports neither the session nor the reply" | Repaired by 9b94c2aa8. Tests `late_row_is_refused_after_the_answer` and `foreign_session_keeps_earlier_observations` show it. The record is stale. Close it. |
| Decoder state machines, `Backend`, `Prepared`, decoder replay | Mechanism of the manager. Git keeps it. Finding 5 has the format. |
| Refusal of foreign or duplicate sessions | Never seen from a real harness. A precaution of the manager. |
| workers.rs: enabled harness, second reading of the manifest, pin check | Protects a dispatch we no longer make. No harness behaviour in it. |
| Absolute path or bare command name, `--model=x` in one argument, single-line model names | Ordinary care with input. No incident behind it. |
| Cargo target passed to workers, and the dropped job count | The reason for dropping it is in the worktree-pool issue on job counts. |
| Capture files, 16 MiB limit, polling, process group probe | Belongs to agents and execution. Finding 6 has the harness part. |
| READMEs, CRATES-IO.md, changelogs, `component_dir` | Descriptions of the crates. The changelogs are empty. |
| Prompt sizes of 1,721 and 3,319 bytes | Measured a brief we no longer write. |
| The 0.177.4 marker probe | Superseded by the 0.179.0 trials. |

## What I examined, and limits

Read whole: every file of crates/harnesses except the licences and Cargo.lock entries, workers.rs, all patches of the 26
commits that touch them, with messages. Also the native delegation plan and its capability study, and from Git history the
retired plans worker-backend, mixed-execution, codex-history, the four agent-operations slices and worker-investigation with its
deliberation. Searched but not read whole: the agent-operations README and deliberation, the executable-methodology
deliberation, the other plan material, the reviews. Not opened: archived conversations and local transcripts.

- No paid run. The scripted server answers with text only, so I probed no tool call, sandbox denial or late row.
- My Codex probes used a custom provider. The order and names of its rows matched the adapter's fixtures.
- Findings 6, 7 and the real-model parts of 1, 4 and 8 rest on earlier trials I did not repeat.
- Nothing here covers Windows or macOS. The adapters were only ever tried live on Linux.
- Probe scripts: probe/t1.sh to t5.sh with server.py and cxserver.py. They need a fresh home, which they create, and t4.sh
  needs bwrap. All servers were stopped. The slot has no changes.
