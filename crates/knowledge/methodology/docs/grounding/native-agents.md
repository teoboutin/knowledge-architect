# How Claude Code and Codex launch agents of their own

Read and probed on 22 December 2026 with Claude Code 2.1.354 and Codex CLI
0.179.0 on Linux. The probes used the installed programs with a scripted
local server in place of a model. They show what a harness sends and accepts.
They say nothing about how a model behaves. Repeat them after an upgrade
before relying on a detail.

## What reaches an agent defined by the project `subject:native-agent-definitions`

### Definitions and where they come from

| Question | Claude Code 2.1.354 | Codex 0.179.0 |
| --- | --- | --- |
| Location | .claude/agents/, documented as scanned recursively and probed | .codex/agents/. Nested directories worked in a probe and in the source. The documentation does not mention them. |
| Identity | The `name` field. Of two files with one name, one loads. Documented. | The `name` field |
| Importing another file | `@path` in the body was sent as written | `@path` was not expanded. A separate instructions file had no effect. |
| Edition used | The directory where the session started, even after moving to a worktree whose definition differs. Probed. | Read again at each launch, from the source |
| Trust | Not needed for a plain definition | Needed. An untrusted project gave “unknown agent_type” in a probe. |
| Length | A body of 380 KB arrived whole | No limit found in the source |

### What else is in context at the start

- **Claude Code** passes the definition, the assignment and the project
  instructions. It reads AGENTS.md when no CLAUDE.md or CLAUDE.local.md
  exists in the directory or above it. Only a fork receives the caller's
  conversation. A fork is an agent type of its own and carries no role.
- **The owner's messages** were copied into some Claude Code agents from
  version 2.1.347, in sessions using auto mode. We saw this in local
  transcripts and found it documented nowhere.
- **Codex** passes AGENTS.md up to 32 KiB by default, and the role. The rest
  depends on its version of the agent tools. In the newer one, used by the
  gpt-6 models, `fork_turns` defaults to `all` and the child receives the
  caller's conversation, with a role or without. In the older one the
  corresponding option defaults to off, and a role is refused with a full
  fork. A definition can set neither. This comes from the source and a probe.
  Of 144 agents in local Codex sessions, 52 were forks.

### What an agent can write, and what remains afterwards

- **Codex** gives a child the sandbox of its parent. A definition that asked
  for a narrower one ran with the parent's. Under `workspace-write`, a child
  of a session started in a feature worktree could write to neither its pool
  slot nor its scratch directory. From the principal checkout it could
  write to both.
- **Codex encrypts assignments.** All 450 launch and follow-up messages in
  local transcripts were unreadable, while reports were plain text. A
  transcript reviewer can learn what a reader was asked only if the report
  or another file says so.
- **Claude Code** once refused to write files that looked like reports. Its
  changelog says that 2.1.347 fixed this for names such as report.md.
- **Claude Code** deletes transcripts after 30 days by default, with those
  of the agents. We found no such limit documented for Codex.

### Scale and continuation

Claude Code documents 64 agents at once. Codex accepted three beside the
main one. `SendMessage` in Claude Code and `followup_task` in Codex each
reached a finished agent with its history intact.

## Two reviewers wrote in a live checkout after a failed directory change `subject:failed-directory-changes`

### What happened

Both were Claude Code agents with a pool slot of their own, on 22 and 23
December 2026. The first ran `git add -A` and `git rm` in the principal
checkout. The second meant to create a trial project. The program it copied
from its slot dated from an earlier commit and refused an option. The `cd`
into the missing project failed and the script carried on. `git add -A` and
`git commit` ran in the principal checkout, where nothing had changed. A
second attempt edited two files and added one in the author's feature
worktree. The reviewer noticed and undid it.

### What this shows

An agent's shell starts in the directory of the session that launched it
and returns there between commands. A script that ignores a failed `cd`
then acts on live work. The second reviewer had been told to give Git
its directory explicitly. Its later writes were ordinary file edits,
which that advice does not cover. The slot protected nothing here.
