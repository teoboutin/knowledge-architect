# Which instruction files reach a session or an agent

For what a project-defined agent receives besides these files, see
`grounding@harnesses@native-agent-definitions`.

## A CLAUDE.md can hide AGENTS.md `subject:agents-file-hidden`

### In the project

Three Claude Code 2.1.354 sessions started in pool slots of this repository
on 23 December 2026.

| In the slot | Was AGENTS.md in context? |
| --- | --- |
| No CLAUDE.md | Yes |
| A CLAUDE.md with other text | No |
| A CLAUDE.md that imports `@AGENTS.md` | Yes |

### In a directory above

Claude Code reads AGENTS.md when no CLAUDE.md or CLAUDE.local.md exists in
the directory or above it. An experiment can trip over this. A probe with a
HOME of its own, run anywhere below the real home directory, finds
~/.claude/CLAUDE.md as the file of a parent directory and loses AGENTS.md.
Once that directory was hidden, AGENTS.md arrived.

We had seen neither file reach `claude -p` in new directories and suspected
that nobody had trusted them. Later probes loaded both files in directories
nobody had trusted. The probe above is a likelier explanation.

### A personal file in the principal checkout

With Claude Code 2.1.337 a session started in a pool slot held the
principal checkout's CLAUDE.local.md and the slot's CLAUDE.md, but not the
principal's CLAUDE.md. On 2.1.354 a session in a slot loaded that slot's
AGENTS.md alone. A CLAUDE.local.md counts as a CLAUDE.md. A personal one in
the principal checkout would then hide AGENTS.md from every worktree of the
clone. We infer this and have not tried it. The first trials are in
`git show v0.12.0:crates/agent-skills/docs/grounding/claude-code-memory.md`.

## Reading a file in another checkout can add its AGENTS.md `subject:reading-in-another-checkout-can-add-its-agents-file`

### Observed in agents working in pool slots, Claude Code 2.1.354 `tag:applicability`

An agent starts with the AGENTS.md of the directory where its session
started. On 22 and 23 December 2026 we compared the transcripts of 21
general-purpose agents that worked in slots.

| The slot's AGENTS.md | What happened at the first use of the Read tool there |
| --- | --- |
| Differed from the session's | The slot's own copy was added, about 25 KB, in 11 of 11 |
| Was the same, as far as we can tell | Nothing was added, in 10 of 10 |

So a reviewer of a branch that changed AGENTS.md holds two editions. We did
not separate shell reads and have not checked an agent launched from one of
our definitions. The documentation describes this for subdirectories, and a
slot was no subdirectory of these agents' directory.

### Skills also reach those who read nothing there

Under 2.1.337 and 2.1.346, some agents got the list of a slot's skills after
they read a file in that slot. Most listings came without that. Main sessions
got 51 and had opened no file of the slot with Read, Edit or Write. Of 239 in
agents' files, 7 followed such a call by the same agent, and 150 came
before the agent's first tool call. We did not separate shell reads. So
avoiding the Read tool in slots may not keep the list away. This concerns
projects with skills of their own. The costs are in
`issue@worktree-pool@a-session-whose-agents-work-in-slots-lists-every-skill-again`.

## What removes instructions on purpose `subject:instructions-disabled`

### Probed with `claude -p` 2.1.354 `tag:applicability`

| Session | CLAUDE.md | AGENTS.md | `--agent` naming a project agent |
| --- | --- | --- | --- |
| Default | Loaded | Loaded, when no other CLAUDE.md counts | Found |
| `CLAUDE_CODE_DISABLE_CLAUDE_MDS=1` | No | No | Found |
| `--setting-sources ""` | No | No | “not found”, only built-in agents |
| `--setting-sources project` | Loaded | Loaded | Not tried |

The documentation of the variable mentions CLAUDE.md alone.

For Codex, `-c project_doc_max_bytes=0` removes AGENTS.md.

### Agents that start without them

Explore and Plan, the agents built into Claude Code, are documented as
starting without the project's instructions. A reader who needs the project
map needs another agent.
