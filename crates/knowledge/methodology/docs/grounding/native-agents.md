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

### Where the commands ran

A later reader followed the tool calls of both and found two mechanisms.

| Command | Where the shell was |
| --- | --- |
| Git in the first incident, and in the first attempt of the second | The reviewer's own scratch directory. It lies inside the principal checkout and is no repository, so Git acted on that checkout. |
| The file edits in the second attempt | The author's feature worktree. An agent's shell starts in the directory of the session that launched it and returns there between commands. |

Giving Git the scratch directory explicitly would have changed nothing in
the first case. A trial project needs a repository of its own before any
Git command. The advice given to the second reviewer covered neither case.

### `set -e` did not stop the script

The second attempt began with `set -eu` and tested its directory before
continuing. Both tests failed and the script went on. Two readers
reproduced this on the same day in the Bash tool of Claude Code 2.1.354,
where `set -e; false; echo survived` printed “survived”. The cause is
unknown and we have not tried Codex. `|| exit 1` does stop the command.

## Agents launched from the generated definitions `subject:native-delivery-trial`

### Delivery

On 23 December 2026 a Claude Code 2.1.354 session, started with `claude -p`
in a worktree that holds the definitions, launched all eleven agents in
each of three runs. The native transcripts held the exact definition and
the project map in all 33. A word the main session had invented in a reply
before launching appeared in none. That is the only parent text we looked
for, and the runs contained little else.

### Real reviews

Two sessions launched six agents for reviews of this repository, and one
later returned to a finished reviewer. Each agent built or read in its slot,
wrote its report file and replied with a summary. The returning reviewer
still had its findings. None launched an agent, and no live checkout changed.
One reviewer changed directory several times without a guard and wrote a
file under /tmp, without harm. The harness told agents not to write
report files. They did so because the role says the caller needs the file.

### What the trial leaves open

The requests for real reviews on Claude Code named the questions to answer.
Five roles were only delivered there.

### The same trial on Codex

Codex CLI 0.179.0 ran later that day with `codex exec` in the same worktree,
the owner's settings and two more writable directories, the clone's Git
directory and .knowledge-architect/worktrees/.

- **Delivery.** Three sessions launched all eleven agents. Each of the 33
  children held the exact role and the whole of AGENTS.md. None was a fork,
  and none held a word the main session had just invented. The request did not
  mention `fork_turns`. The sessions passed `none` after reading the review
  method.
- **A real review.** Asked only to have two commits reviewed as the project
  requires, a session chose six roles, among them the cold, transcript and
  foundations readers. It took a slot for each, collected six full reports,
  released the slots and changed nothing. The readers guarded every change
  of directory and launched no agent. They found a real defect that our
  tests had missed.
- **Going back.** Resumed later, the session returned to the reader who had
  found the defect. It still had its findings and checked the repair in a new
  slot.
- **Launched wrongly on purpose.** A correctness reviewer forked with the
  whole conversation stopped before reviewing and asked for a fresh launch.

These are single runs on one machine and one version.

### Choosing reviewers unaided

Two more sessions were asked which reviews a set of commits owed, with no
question named, and told to launch nothing. One set held the generated
definitions, the other new guidance on assessment. Both sessions worked
from the tables of the review method. They kept the cold and transcript
readers separate, explained what was not owed and added a reader for how
the parts fit together. The first proposed eight agents for one large
commit, the second four. Two answers show that the method can be
followed. They cannot say how often it will be.

### A CLAUDE.md in the project

Three sessions of the same version started in pool slots of this repository.

| In the slot | Was AGENTS.md in context? |
| --- | --- |
| No CLAUDE.md | Yes |
| A CLAUDE.md with other text | No |
| A CLAUDE.md that imports `@AGENTS.md` | Yes |

In new directories outside the repository, neither file reached a session
started with `claude -p`. We suspect that Claude Code withheld them because
nobody had trusted the directory, and did not confirm it.
