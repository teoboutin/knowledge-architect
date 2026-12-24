# Custom subagents in Claude Code 2.1.354 and Codex CLI 0.179.0 (read 2026-12-22)

Labels. D = documented. P = observed in a free local probe: the installed binary, a scratch HOME/CODEX_HOME, and a scripted
HTTP server on 127.0.0.1 instead of a model. S = read in Codex source, tag rust-v0.179.0 (def35dcf1). L = observed in local
session metadata. U = uncertain. The probes show what the harness sends and accepts. They show nothing about model behaviour.
Sources (page snapshots in web/):
- https://code.claude.com/docs/en/sub-agents.md, worktrees.md, headless.md, memory.md, env-vars.md, claude-directory.md, changelog.md
- https://learn.chatgpt.com/docs/agent-configuration/subagents.md (developers.openai.com/codex redirects there),
  mcp-server.md, non-interactive-mode.md, config-file/config-advanced.md, environments/git-worktrees.md, import.md, app-server.md
- https://github.com/openai/codex/tree/rust-v0.179.0, PR 39299, issues 33314 and 36381
- https://github.com/openai/codex-plugin-cc (README; last release v1.0.6, 2026-07-08)
Probe files: probe/tools/*.json (scripts), probe/log/*.jsonl (request bodies), probe/repo and probe/feat (fixtures).

## 1 Definitions
Claude (D unless marked). Markdown + YAML in .claude/agents/ or ~/.claude/agents/. Scanned recursively; identity is `name`, not path (nested: P).
Fields: name, description (required), tools, disallowedTools, model, permissionMode, maxTurns, autoCompactWindow, skills, mcpServers,
hooks, memory, background, omitClaudeMd, effort, isolation, color, initialPrompt, experimental.cacheTtl.
Unknown fields are ignored; only the debug log mentions them. Precedence: managed > --agents > project (closest to cwd) > user > plugin.
Two files with one name in one directory: one loads. Directories are watched, so edits apply without restart, except under --add-dir.
Trust: definitions load without it; frontmatter hooks and inline MCP servers need exact-folder trust, and -p does not count.
permissionMode is ignored when the parent is in bypassPermissions, acceptEdits or auto. Symlinked file worked (P, cc5).
Definitions stay those of the START directory after `cd` or EnterWorktree into a branch with a changed definition (P, cc6, cc7).
A session launched in that worktree gets the worktree's definition (P, cc2).

Codex. TOML in .codex/agents/ or ~/.codex/agents/ (D). Recursive (S agent-roles/src/discovery.rs, P). Required: name, description, developer_instructions.
Applied: developer_instructions, model, model_reasoning_effort, model_reasoning_summary, model_verbosity, personality, service_tier*,
and reductions only: shell_tool, apps, plugins, memories, request_permissions_tool = false, disabled skills (S core/src/agent/role.rs; D).
(*docs say service tier follows the root session.) sandbox_mode, approval_policy, mcp_servers, model_provider do not override the parent (D).
P: a role with sandbox_mode = "read-only" ran workspace-write (cx1), with no warning seen. Restriction introduced by PR 39299 (2026-08-18).
Unknown key: file skipped with a warning (P). Closer/higher layers win; missing fields merge from lower ones (S loader.rs).
Custom names override built-ins default/worker/explorer (D). No max turns, isolation, background, memory or hooks field (D by omission).
Project files need a trusted project (D). Untrusted: "unknown agent_type", child not created (P cx3). `codex exec --trust` persists trust (D/help).
Trust on the main checkout covered its linked worktree, whose own .codex/agents was used (P cx2: role found from feat; that checkout's TOML equals main's).
Symlinked role file: listed, then spawn fails "agent type is currently not available" (P cx4).
Load time: role list at session config load (S); file contents re-read at each spawn (S role.rs load_role_layer_toml). New file in a live session: U.

## 2 Startup context
Claude (D): own body + environment; delegation message; CLAUDE.md hierarchy and AGENTS.md loaded as project instructions, unless omitClaudeMd;
git status; preloaded skills. No parent history except a fork. Since 2.1.277 AGENTS.md is read when no CLAUDE.md/CLAUDE.local.md is in cwd or above.
L: this investigator, a subagent of this project on 2.1.354, received the project AGENTS.md and the user CLAUDE.md.
My probe sessions did NOT receive AGENTS.md; the fixture sat under a directory with .claude/CLAUDE.md and used a scratch HOME, a likely cause I did not isolate.
`@path` in an agent body is sent literally, not expanded (P cc1). A pointer works only if the agent reads the file. `skills:` is the documented way to inject text.
Body size: a 380 KB body arrived whole (P cc2). No documented limit. Descriptions together: warning above 15,000 tokens (D).
Codex: child gets AGENTS.md chain (P, L), environment, skills list, role developer_instructions, which replace the inherited ones (S child_config.rs).
AGENTS.md is cut at 32 KiB by default (D); this repository's is 23,922 bytes.
`@path` is not expanded (P cx1). model_instructions_file in a role is accepted and has no effect (P cx1, S). No body limit found in the role parser (S).
DEFAULT CONTEXT DIFFERS: with multi-agent V2, spawn_agent's fork_turns defaults to "all", so the child sees the parent's conversation;
"none" is needed for an independent reader (S multi_agents_v2/spawn.rs, P cx1). The definition cannot set this. The local model catalog marks
gpt-6.x, gpt-5.6-sol and gpt-5.6-terra v2; gpt-5.6-luna v1, where fork_context defaults to false. The public page does not mention fork_turns.
L: of 144 native children in local sessions, 52 were forks.

## 3 Isolation
Claude: shared cwd by default; `isolation: worktree` in definition or call (D). Location <main checkout>/.claude/worktrees/agent-<id>, branch worktree-agent-<id> (P).
Base: worktree.baseRef "fresh" = remote default branch, or "head" = parent's HEAD. No branch or commit can be named (D).
P: from a feature worktree, fresh gave main's commit, head gave the feature commit, also after `cd`/EnterWorktree. This machine's user setting is "fresh".
Instruction files come from the main conversation, not the subagent's worktree (D). Clean worktree removed at the end (P); one with work kept,
swept after cleanupPeriodDays unless it holds changes or unpushed commits (D). A WorktreeCreate hook can replace creation (D).
Without isolation the child starts in the parent's current directory after a move (P cc6, cc7); `cd` inside it does not persist (D).
Codex: children share the parent's cwd (S; P; L 144/144; the catalog's role text says so). No per-subagent worktree.
`codex --worktree` / `codex exec --worktree` isolate a whole session (help, D); the CLI flag takes no revision. Use `git worktree add` + `-C`.
Sandbox and approvals are the parent's live ones (D, P). Without a surface to ask, an action needing approval fails (D).

## 4 Lifecycle
Claude: background by default; with fork mode on (interactive default) Claude cannot wait synchronously and gets a notification (D).
64 concurrent (32 at <= 4 GB), depth 3, both configurable by env (D). SendMessage continues a finished agent with its history; survives restart
if the same session is resumed (D; P cc4: continued by id in a resumed -p session, worktree agent). TaskStop/x cancels; a user-stopped agent refuses messages (D).
-p waits for background subagents, 10-minute idle cap (D; P cc5 waited 5 s).
Codex V2 tools: spawn_agent, wait_agent, send_message, followup_task, interrupt_agent, list_agents. No close tool in V2.
Spawn returns at once. wait returns on ANY agent's update, default 30 s, max 1 h (S). Default 3 children at once
(4 threads including root, S; P: the fifth thread failed "agent thread limit reached"); docs only say Codex chooses.
The cap is agents.max_concurrent_threads_per_session. V2 has no depth limit in the tool gate (S); depth 3 reached (P). V1 depth default 1 (S).
followup_task after `codex exec resume` reached the finished child with history and role (P cx2).
`codex exec` ENDS when the root answers, even with a child running: 0.25 s against a child's 4 s response (P cx3, cx4). The root must wait.

## 5 Evidence
Claude: ~/.claude/projects/<project>/<session>/subagents/agent-<id>.jsonl plus .meta.json with agentType, toolUseId, spawnDepth, model, worktreePath (P, L).
Deleted with the session after cleanupPeriodDays, 30 by default (D). Report: a 300,000-character background report reached the parent with
200,925 characters cut from the middle and a marker, about 100,000 kept; the notification names an output file (P cc2). Limit undocumented as far as I found.
Codex: $CODEX_HOME/sessions/YYYY/MM/DD/rollout-*.jsonl; first line has parent_thread_id, depth, agent_path, agent_role, forked_from_id (P, L).
No age-based deletion found in the docs I read (U). Report delivered whole at 300,000 characters (P cx2, S completion.rs).
THE BRIEF IS ENCRYPTED: with real V2 models every spawn_agent and followup_task message in local rollouts is ciphertext, in parent and child (L: 450 of 450 recorded calls, copies in forked histories included,
0.177.4 to 0.179.0). Reports are plain text. `exec --json` shows prompt null for a spawn (P). A transcript reviewer cannot read what a native Codex child was asked
unless the task is also in a file. SubagentStart/Stop hooks exist in both; whether a Codex hook sees the plain brief: U.

## 6 Cross-harness
Claude -> Codex: `codex exec` by shell (works with `resume`, --json, -o, --output-schema); OpenAI's plugin codex-plugin-cc over the app server
(review with --base, adversarial-review, rescue, status/result/cancel, background). `codex mcp-server` was REMOVED (D; P: the subcommand is gone from help).
Codex -> Claude: `claude -p` by shell (--agents, --agent, --json-schema, --resume, --max-budget-usd). No official Claude plugin for Codex found (not searched exhaustively).
Neither `exec` nor `review` has an option to run as a named custom agent; `claude --agent <name>` does.
Loses: the other harness's child is an ordinary process, so no native messaging, notification, tree, transcript link or permission prompt; separate login and
usage limits; the caller's sandbox applies to the process it launches (network and writes to the other tool's home may be refused: U, not probed).
Each side has an importer (`claude import`, Codex `/import`, which converts subagents). One-off conversion, not a shared source.

## 7 Headless and CI
Claude: -p loads project agents; --bare skips them, --agents <file> supplies them; -p skips the trust dialog. --forward-subagent-text streams child text.
Codex: exec is read-only by default, needs trust for project agents, --subagents/--no-subagents, GitHub Action openai/codex-action.

## Shared standard
None for agent definitions. Codex reads .agents/skills, not .agents/agents (D, S). Claude reads nothing under .agents for memory (D: "Not read ... anything under
a .agents/ directory") and lists only .claude/agents. AGENTS.md (instructions) and Agent Skills are the shared parts.

## Earlier project findings
- "Session keeps the agents of its start directory" (v0.12.0:crates/agent-skills/docs/grounding/claude-code-worktrees.md, 2.1.337): still holds for agents (P). Skills not rerun.
- "Native subagent's working directory is the parent session's": holds, and it is the moved directory after cd/EnterWorktree (P).
- "Write tool refused report files" (same file): changelog 2.1.347 fixes this for .md names starting report/summary/findings/analysis. No longer to be relied on.
- Refusals of commands naming other worktrees (claude-worktree-entry): 2.1.337 and 2.1.345 relaxed false refusals; the isolation checks remain (D). Rerun before relying on it.
- grounding@harnesses@worker-web-access: 2.1.353 and 0.179.0, not contradicted.
- claude-worktree-transcript (gitBranch): not rechecked.
- origin/plan-supported-harnesses: no recorded probe results for subagents, only instructions to probe. "Neither supplies a portable subagent definition" still holds.
  Its .agents/agents tree would be a project source only; no harness reads it. Its avoidance of dependence on native worktrees, imports and tool allowlists still fits Codex.
  A CLAUDE.md that imports AGENTS.md is no longer required for Claude by default (2.1.277).

## Needs a live paid probe
1. Whether a thin body reliably makes each model read the whole role file first.
2. Whether Codex models pass agent_type and fork_turns = "none" when AGENTS.md asks. The tool text says to omit agent_type unless explicitly asked; no local session ever used a role.
3. Whether V2 accepts a plain brief from real models, and what hooks see.
4. codex exec inside Claude's sandbox and claude -p inside Codex's workspace-write sandbox.
5. Whether a Codex child under workspace-write can commit in a linked worktree (.git is protected).
6. Delegation accuracy from descriptions; quality with shared checkouts under parallel edits.
Free but not done: new Codex role file in a live session; AGENTS.md in a clean Claude probe; exact Claude report limit; Codex retention.
