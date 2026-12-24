# What the removal deletes about harnesses, agents and the MCP server

Reviewed b12a4c865 against 3073f9161, in pool slot 2. Machine: Claude Code 2.1.354, codex-cli 0.179.0, Linux.

## The questions

1. Is each useful finding of the deleted parts still where a reader would look?
2. Is what was kept accurate against its source?
3. Which conclusions elsewhere no longer hold? Were reasons deleted that still apply?

The scope is crates/harnesses (claude, codex, shared docs), crates/agents and the MCP server with its paging.
I read the deleted code, tests, documents and commit messages first and listed what someone would have to
rediscover. I opened the inventories in material/removal/ afterwards.

## Answer

The preservation is sound for these parts. Nearly everything on my list has a lasting home with its version and
basis. Correct findings 1 to 3 before merging. Findings 4 and 5 are facts that will vanish with the plan.
I found no deleted design subject whose loss leaves remaining code unexplained.

## Defects

### 1. The page on scripted Codex runs gives a remedy that fails with its own command line

crates/harnesses/docs/grounding/headless-runs.md, "What the Codex sandbox refused", says that `git add` failed in a
linked worktree "since the index lies in the clone's Git directory. Adding that directory allows it".

The first half is too narrow and I found no trial behind the second. The deleted Codex design said that the sandbox
"keeps `.git` paths read-only" anywhere. The source trial, `git show b31389f33^:docs/plans/specs/worker-investigation/README.md`
lines 246 to 254, records the failure and one workaround, a new repository in scratch. The remedy first appears in
adapters.md, finding 8, as a suggestion.

I tried it with `codex sandbox` 0.179.0 in `workspace-write`, without a model.

| Repository | Writable directories added | `git add` |
| --- | --- | --- |
| Ordinary clone, started in it | none | Fails, .git/index.lock read-only |
| Ordinary clone | its .git | Works |
| Linked worktree, started in it | the clone's .git | **Fails** |
| Linked worktree added as a directory, started elsewhere | the clone's .git | **Fails** |
| Linked worktree, started in it | the clone's .git and .git/worktrees/NAME | Works |
| Linked worktree that is not itself writable | the clone's .git | Works |
| New repository created inside the sandbox | none | Works |

The fourth row matches the `--add-dir "$CHECKOUT"` command on the same page. A reader would expose every branch
and still be unable to stage. They would also expect an ordinary clone to work.

Limit: I used `codex sandbox` with `sandbox_workspace_write.writable_roots`, not `codex exec --add-dir`. One `exec`
run that stages in a worktree would settle whether the two differ.

Suggested: say that `.git` is read-only even in a writable checkout, restore the scratch repository as the
workaround, and name both directories a linked worktree needs.

### 2. The check for surviving processes is blind inside the Codex sandbox, and no lasting page says so

The review method (.knowledge-architect/handbook/methods/review.md, "Collect the report before releasing the
checkout") and `grounding@knowledge-architect@termination-evidence` give a `find /proc … -name cwd` command. They
name one gap, a process that uses the slot from elsewhere.

f34e560dc recorded that "The Codex sandbox hid the supervising process directory". execution.md draws the
consequence ("an agent inside it may find nothing"), and it did not reach the grounding or the method.

I started `sleep` in a directory. Outside, the command listed it. Under `codex sandbox`, five processes were visible
in all and the `sleep` was not among them. The command ended normally. A Codex session using `workspace-write` can
therefore read an empty answer as permission to release a slot.

What limits the harm: a background child, one with `setsid` included, did not survive the end of a sandboxed command in
my trial. A build started by the owner, another session or an agent outside the sandbox stays invisible.
I did not try a long-running Codex shell session.

The same trial settles an open remark on that page. `systemctl --user` answered "Operation not permitted", so
`systemd-run --user` cannot be expected to work there. Setup recommends it without that condition.

### 3. A wrong unit in the MCP issue

`issue@query@record-queries-through-mcp` says "Its page sizes of 14,800 and 5,000 bytes". The limits were 14,800 bytes
**and 5,000 estimated tokens** (`DeliveryBudget` in delivery.rs, `former design delivery-budget`). As written, someone
would believe that pages stopped at 5,000 bytes. The bullet before it speaks of two units and so contradicts it. Worth
adding the estimate, one token for three ASCII bytes and one for every other byte.

### 4. The saved probe scripts do not run, and their address is vague

`grounding@harnesses@lessons-of-our-launcher` sends readers to the scripts for repeating what the pages call probed. I ran copies
with stand-ins for `claude` and `codex`. t1, t2 and t5 stop at missing directories (one, two, cx1, cx2). By reading,
t3 needs one and three, and t4 needs REAL_HOME, which nothing sets. t3 contains the placeholder /path/to/this/checkout.
The instruction files the probes compare are not saved either, apart from one AGENTS.md written by t2.

The address "of the change that removed our launcher" names no revision. Once the plan retires, a reader must search
history. The two servers are the valuable part and work. Either add a few lines creating the fixtures, or
present the scripts as examples to adapt, and give the subject of the commit.

## Knowledge held only under docs/plans

### 5. Worth moving before the plan retires

| Fact | Only in | Why it matters |
| --- | --- | --- |
| After background work, Claude's `result` holds only the last turn. Since 2.1.353 `earlier_results` holds the others. | adapters.md, 5 | headless-output says that one `result` closes the answer. A script would lose a report without an error. |
| Codex usage after a resume includes the earlier turns. | adapters.md, 5 | The page gives only Claude's rule, where `usage` covers the last run. A reader will assume the same for Codex. |
| Limits have result subtypes of their own: `error_max_turns`, `error_max_budget_usd`, `error_during_execution`. | adapters.md, 5, and deleted wire.rs | The page describes only an API failure. |
| Claude's `isolation: worktree` cannot name a revision. It starts from the default branch or the parent's HEAD, by setting. | harness-capabilities.md, 3 | The strongest reason to keep our pool beside the native feature. Nothing lasting mentions it. |
| Codex's `wait_agent` returns on any agent's update, after 30 seconds by default. | harness-capabilities.md, 4 (source) | A session can take one update for the end of all its reviewers. |
| Codex: trusting the main checkout covered its linked worktree. A symlinked role is listed and then fails to launch. | harness-capabilities.md, 1 (probed) | Both explain a launch failure that native-agents.md covers only in part. |
| Neither `codex exec` nor `codex review` can run as a named agent. A harness started from the other is an ordinary process under the caller's sandbox. | harness-capabilities.md, 6 | headless-runs.md has the first half. docs/design/agent-configuration.md now sends readers to that route. |

Smaller, one line each if someone is editing anyway: a session id cannot be given to `--session-id` twice, Claude
instructions of an MCP server are cut at 4,096 characters, a tool may raise its result limit to 500,000 characters at
most, `MAX_MCP_OUTPUT_TOKENS` does not move the 50,000 character limit, a server that exits during negotiation may not
be asked again for seven days, `CLAUDE_CODE_MAX_CONCURRENT_SUBAGENTS`. All but the first come from vendor pages, which a
reader can consult again.

## Checked and accurate

| Kept claim | Source compared |
| --- | --- |
| Both command lines, argument by argument | claude/src/lib.rs, codex/src/lib.rs |
| The `task_summary` row, eleven of eleven, with the variable that causes it | Message of 5d7cc192e, wire.rs |
| Resuming: `-C`, working directory, random key | Commit 9b94c2aa8, both designs |
| Killing the process group, the stand-in with a detached child | 3cf8078f3^:docs/plans/agent-operations/README.md |
| 179, 204 and 184 requests, then 4 and 9 more | Deleted issue worker-activity-beside-reports |
| 53 minutes on standard input | Deleted agents issue |
| Sizes that reached a model through shell and MCP | `grounding@methodology@workflow-probes`, journal.md F1 |
| `set -e` has no effect, and a redirection leaves standard input open | Repeated here on 2.1.354. `cat` returned at once alone and waited after `true < /dev/null` and after a heredoc. |
| Web access trials | Moved with only their references changed |

The former suspicion about untrusted directories was corrected with its evidence.

## Losses that do not matter

- Decoder state machines, `Backend`, `Prepared`, `Scripted`, correlation of attempts and rejection of foreign sessions.
  They protected our own launcher. The formats they read are described, and Git keeps the code.
- `Surviving`, the 16 MiB capture and the grace period. The lasting lessons are in process-supervision.md and in
  `design@gates@streams-through-two-pipes`, which now says that a child holding a pipe delays the reader.
- The marker for a worker's question, output files and supplements. Conventions of ours with no remaining user.
- `former design launching-routes-say-so`. The part about discarded slots moved to the pool with its test.
- `former design server-binding`, `workflow-interface`, `grounding-pages` and the subjects on tool responses. The issue on record
  queries holds their lessons and names the code. Its one error is finding 3.
- The issues on a refused Claude stream (already repaired by 9b94c2aa8), on short identifiers and on the journal's missing call
  ids. Each concerned code that is gone.

## Effects on the rest of the record

- `cargo klarch check` passes on the slot. Text searches for managed workers, the journal, operations and MCP found no
  surviving claim that these exist. crates/knowledge/methodology/src/introduction.txt still mentions them because
  setup compares old projects with that text.
- `grounding@methodology@handbook-file-reads` ends by sending readers to `workflow-probes` for MCP measurements. The fuller
  account is now `grounding@harnesses@oversized-mcp-results`. A pointer there would help. Minor.
- The revisions cited by the new pages (3073f9161, 5f883f650) are on main and will stay reachable.

## Coverage and limits

Read whole: the code, tests, designs, issues and READMEs of the claude, codex and agents crates, stdio, workflow, server,
schema, delivery, tests/mcp.rs and its helper, the new grounding pages, and adapters.md. Read in part: the other four
inventories and harness-capabilities.md, the change in the remaining record. I read commit messages for these paths and not every
patch. The start of my context held the owner's personal instructions and none of the discussion behind this work.

I ran no model. The statements quoted from vendor pages were not checked against those pages. Trials ran on Linux only.
Every process I started has ended. The slot has no changes.
