# Running Claude Code and Codex from a script

From 17 to 22 December 2026 a program of ours launched `claude -p` and `codex
exec` as separate processes, on Linux only. We removed it because
maintaining it cost too much for our means. This keeps what it taught us
about the two programs. The code is at 3073f9161 under crates/harnesses.

## Two command lines that worked `subject:headless-invocation`

### Used with Claude Code 2.1.347 to 2.1.353 and Codex 0.177.4 to 0.179.0 `tag:applicability`

Both gave a worker a shell, a checkout to edit and none of the project's
instructions. The prompt came on standard input and the process started in a
scratch directory.

```sh
CLAUDE_CODE_DISABLE_CLAUDE_MDS=1 claude -p --verbose --output-format stream-json \
  --system-prompt "$ROLE" --session-id "$UUID" --strict-mcp-config --disable-slash-commands \
  --setting-sources "" --permission-mode dontAsk --tools "$TOOLS" --allowedTools "$TOOLS" \
  --add-dir "$CHECKOUT"

codex exec --json --ignore-user-config --sandbox workspace-write --skip-git-repo-check \
  -c project_doc_max_bytes=0 --add-dir "$CHECKOUT" -C "$SCRATCH" -
```

| Argument | Why it is there |
| --- | --- |
| Prompt on standard input | `--tools`, `--allowedTools` and `--add-dir` take several values and swallow a prompt placed after them. Claude then says that it received no input. |
| `--verbose` | Claude refuses `stream-json` without it. |
| `--tools` and `--allowedTools` | The first says which tools exist, the second which run without asking. Under `dontAsk` a tool that is only offered is refused when it needs permission. |
| WebSearch and WebFetch among the tools | Finding a page and reading it are separate tools. |
| `--add-dir` for Claude | Adds a working directory. The shell stays unconfined, so isolation has to come from outside. |
| `--session-id` | You know the identifier even if the run dies before printing. Only the first row of output shows that the session exists. |

**To keep the project's instructions**, leave out the variable,
`--setting-sources ""` and `project_doc_max_bytes`. See
`grounding@harnesses@instructions-disabled`. To run one of our roles, use
`claude -p --agent <name>`. Neither `codex exec` nor `codex review` has an
equivalent. A harness started from the other one is an ordinary process
under the caller's sandbox, which may refuse it the network or its own home
directory. We have not tried that.

### Signing in

`claude auth status` and `codex login status` exit 0 when signed in and 1
otherwise. Claude reported a dummy API key as signed in. Success says nothing
about quota, access to a model or permission to use it this way. The vendor
describes the [use of a plan from scripts](https://support.claude.com/en/articles/15036540-use-the-claude-agent-sdk-with-your-claude-plan)
and the [conditions for signing in](https://code.claude.com/docs/en/legal-and-compliance).
Recheck both before building on them.

### What the Codex sandbox refused

Under `workspace-write` on 0.179.0

- shell commands had no network, although the model's own web search worked,
- builds and tests ran when their dependencies were already downloaded,
- **Git could not stage.** The sandbox keeps `.git` read-only, even in a
  checkout that is otherwise writable. Tried with `codex sandbox` on 23
  December 2026. In an ordinary clone, add its `.git`. In a linked worktree
  that is itself writable, add the clone's `.git` and
  `.git/worktrees/<name>`. The first alone still failed. Both expose every
  branch. A new repository in scratch needs neither.
- `systemctl --user` was not permitted, and processes started outside were
  invisible. See `grounding@knowledge-architect@termination-evidence`.
- `codex exec` cannot ask anyone and refuses a command that needs approval.

Without `--sandbox` and without the user's configuration, `codex exec` can
only read.

## Reading success and failure in the output `subject:headless-output`

### Claude Code, `stream-json`

Read from real runs of 2.1.347 and probes of 2.1.354. The rows start with
`system` of subtype `init`, and one `result` closes the answer.

- **Read `is_error` before `result`.** An API failure has `subtype: "success"`,
  `is_error: true`, the error message as the answer, and exit status 1.
  Limits have subtypes of their own, `error_max_turns`,
  `error_max_budget_usd` and `error_during_execution`.
- **`result` can be a part of the answer.** After background work it holds the
  last turn alone. Since 2.1.353 `earlier_results` holds the others. This
  comes from the documentation.
- A `--resume` that fails prints a `result` with no `init` before it. A
  refused option prints no JSON.
- After a resume, `total_cost_usd` and `modelUsage` cover the whole session
  and `usage` covers the last run. Do not add the totals of two runs. The
  cost of a run ended by SIGKILL was missing.
- **A row can follow the result.** With 2.1.347 a `system` row of subtype
  `task_summary` came after it in all eleven runs with a tool call that had
  inherited `CLAUDE_CODE_ENVIRONMENT_KIND=bridge` from a Remote Control
  session. Runs without the variable or without a tool call had none.
  Start from a clean environment when comparing runs.

### Codex, `--json`

- The rows are `thread.started`, `turn.started`, `item.*`, then
  `turn.completed` or `turn.failed`.
- An `agent_message` carries the `phase` `commentary` or `final_answer`. The
  field is absent when the server sends none.
- **An error row need not end the turn.** An item of type `error` can be a
  warning, and a row of type `error` can report a reconnection. Our own
  reader treated both as fatal, without evidence. We have not watched a turn
  recover.
- After a resume, the usage reported includes the earlier turns.
- A failed turn exits 1 and a refused option 2. A failed `resume` prints
  nothing on standard output.

Keep an answer once you have it, even if a later row or the exit status
reports a failure. Then judge it.

## Continuing a session, and what it brings along `subject:headless-resumption`

### After an interruption

Claude Code 2.1.353 exited with 143 on SIGTERM. Neither SIGTERM nor SIGKILL
left a `result` row. `--resume` recovered the conversation in three of three
cases, one of them after SIGKILL. Codex 0.179.0 also remembered an earlier
turn after being killed. Neither knows whether its last command finished.

On 21 December 2026 three of six investigations reached a limit of ours, 15
minutes, after 179, 204 and 184 tool requests. One had saved its report. The
other two were resumed and delivered theirs after 4 and 9 more requests.

### Claude Code keeps the first system prompt

`claude -p --resume <id>` works from another directory and starts there. A
different `--system-prompt` was silently ignored on 2.1.354. The
documentation gives `--system-prompt-snapshot off` for that. Put changed
instructions in the message.

### Codex keeps the first directory and every write access

    codex exec -C <dir> --add-dir <dir> --sandbox workspace-write resume <id> -

Probed on 0.179.0.

- Those options are refused after `resume`.
- Without `-C` the session stays in its first directory, wherever the
  command runs.
- **Directories added on earlier turns stay writable.** If one has since
  become someone else's checkout, start a new session.
- Without `--sandbox` it could only read, the user's configuration being
  ignored.

## What launching our own workers taught us `subject:questions-before-launching-agents-by-program`

### Questions to settle before launching anything by program again

| Question | What we learnt |
| --- | --- |
| Did it start? | Save the intention before launching. After a crash in between, the launch is unknown. Only evidence from the machine permits another. |
| Is this a retry? | Two identical requests can both be meant. Recognise a retry by the identity of the request and never by its text. |
| Could it still start? | A launcher can be delayed between being started and entering its scope. When recovering, first withdraw the permission to start, then look for the worker. |
| Did it answer? | Keep the answer, the exit status and the end of the work apart. A failed exit can follow a good report, and a clean one can carry none. |
| What should an answer look like? | Ordinary text. We first required a JSON object, which made a long report depend on correct escaping. |
| Which program checks the result? | Give the worker a copy of the program that launched it. One rebuilt during the run can apply other rules. |
| What did the caller approve? | Show the assignments with a fingerprint and refuse to launch if they have changed since. |
| What survives the caller? | Let each worker finish without its coordinator. We once treated a dead supervisor as an error, which left other workers queued and a checkout locked. |

The design at 3073f9161 gives the reasons, for example with
`git show 3073f9161:crates/orchestration/docs/design/general.md`. The table of
states and permitted recovery is older, in
`git show 5f883f650^:crates/work/docs/design.md` under `dispatch-intent`.

### Trying a harness without paying

Both programs accept a local server in place of the model, through
`ANTHROPIC_BASE_URL` for Claude Code and a `model_providers` entry for Codex.
A script of forty lines that answers with fixed text was enough for most of
what this area calls probed. Give the program a HOME of its own and a dummy
key. Our scripts are examples to adapt. They expect small project directories
that we did not keep. The two servers work as they are. They left the tree with the plan
that used them. Find the commits with
`git log --all --oneline -- '**/removal/probes/server.py'`, then use `git show <commit>^:<path>` on the
newest one.
