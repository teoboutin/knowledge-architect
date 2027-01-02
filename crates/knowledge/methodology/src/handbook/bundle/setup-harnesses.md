# Get agents working in the project

What Claude Code and Codex need in order to follow the handbook, and what to do when an agent cannot be launched or stops without a report. [Setup](handbook:methods/setup.md) says when to check it. Try each point
from a feature worktree, since that is where agents work.

## Choose the harnesses

List in knowledge-architect.toml the harnesses contributors use, for example

```toml
[agents]
harness = ["claude", "codex"]
```

Without this table the project uses Claude Code alone. `{{command}} generate`
publishes an agent for each worker role in .claude/agents/knowledge-architect/
and .codex/agents/knowledge-architect/ to match. Commit them, and keep both
directories out of the ignore rules.

Git cannot look inside an ignored directory. If the project ignores
.claude/, ignore its contents instead and add an exception.

```gitignore
.claude/*
!.claude/agents/
```

The generator owns everything in both directories of agents. Put the
project's own agents beside them. Agents get the permissions of the session
that launches them, and the project is responsible for suitable isolation.

%% See `design@knowledge-architect@only-claude-code-and-codex-are-supported`.
## Can agents work in this environment?

Verify each harness actually delivers AGENTS.md at startup.

- **An existing CLAUDE.md** or CLAUDE.local.md, in the project or in a
  directory above it, keeps Claude Code from reading AGENTS.md unless it
  imports the file with `@AGENTS.md`. Prefer a single source. Move
  what every contributor needs into handbook-src/project.md and what
  concerns the main session into handbook-src/introduction.md. Run
  `{{command}} generate`, check AGENTS.md and remove CLAUDE.md. Personal
  notes about one machine go into the ignored .knowledge-architect/local.md.
  A file above the project may serve other projects. Leave it in place and
  ask its owner how to make AGENTS.md reach this one.
- **A long AGENTS.md** can lose its end in Codex, which stops at 32 KiB by
  default. The lists of methods and references come last. Shorten
  the project's own introduction or raise `project_doc_max_bytes`.
- **Codex needs to trust the project** before it uses the agents defined
  there. Otherwise it reports an unknown agent type, as it does when the
  table above leaves out `codex`.
- **An agent has to be able to write** to its scratch directory and to the
  checkout it is assigned. `{{command}} worktree take` prints both. They
  lie outside a feature worktree. In Codex an agent gets
  the sandbox of the session that launches it, and a definition cannot
  widen it. With `workspace-write`, a session started in a feature worktree
  could write to neither directory when we tried Codex 0.179.0. One started in the
  principal checkout could write to both. The project decides how to
  allow this.
- **Agents share the memory of the session.** On a Linux desktop with systemd,
  one process that exhausts it can end the terminal and the main session with
  it. If agents build in parallel, consider running heavy builds in a scope
  with a limit, for example
  `systemd-run --user --scope --expand-environment=no -p MemoryMax=8G -- <command>`.
  The Codex sandbox refuses this.
- **Memory that a harness keeps by itself** can go on directing work after the project has changed. Keep
  standing instructions in the repository. If that memory holds some of the project too, tell the owner, who decides whether to turn it off.
- **Credentials** stay out of the project's guidance. What concerns one machine goes into .knowledge-architect/local.md, which Git ignores.

Once agents can write there, try it. Launch an investigator on a small question from a feature
worktree. Check that it has its role and the project map, and that its
report arrives.

## What if an agent does not do its work?

%% Moved out of Review, since a launch and a report usually succeed. Review keeps the pointers.
### A role cannot be launched, or is out of date

| What you see | Likely cause | What to do |
| --- | --- | --- |
| Codex reports an unknown agent type | The project is untrusted, or `[agents] harness` leaves Codex out | Ask the owner to trust the project, or add `codex` and run `{{command}} generate`. |
| Claude Code offers no such agent | The directory where the session started has no definitions, or `[agents] harness` leaves Claude out | Add `claude` if it is missing and run `{{command}} generate` there. The running session should notice them. Otherwise ask for a session started in a checkout that has them. |
| Your branch changes the role | The harness uses the edition of the directory where the session started, perhaps as it was then | Give the agent a checkout that has the new text. A role with a fingerprint compares itself with the file there and follows that one if it differs. If the agent has no such checkout, or its role has no fingerprint, as before the first upgrade to a version that has them, name the new definition in the assignment and ask it to follow that. |

Until then, a general agent can read its role. Name the definition in its
slot, such as .claude/agents/knowledge-architect/knowledge-architect-correctness-reviewer.md,
and tell it to use the file reader and check that the end arrived.
Delivery is less certain this way, so say so when you report the review.
The review itself [stays mandatory](handbook:methods/review.md#launch-a-reviewer).

%% See `grounding@harnesses@headless-resumption`.
### An agent stops without a report

Look in its scratch directory first. Then continue the same agent and ask
for the report. It still knows what it has read, and starting again would
repeat that work. If it cannot continue, launch a fresh one and give it what
the scratch directory holds. For a long assignment, ask for sections to be saved as
they are ready.

## Can the harness see a failed check?

Try `false | cat` in a shell launched by the harness. Inspect the
pipeline's exit status. A zero means the successful last command
can hide an earlier failure. Where the shell supports it, configure
the harness to enable `set -o pipefail` in each shell. Try the same
example in a fresh invocation and check for a nonzero status.

For example, for a harness starting Bash, try passing the environment
variable `SHELLOPTS=pipefail` to the new shell. In a Claude Code project
using .claude/settings.json, the corresponding setting is
`{"env": {"SHELLOPTS": "pipefail"}}`. Merge it with existing settings.
Setting it in front of a single command does not work. Bash refuses the
assignment and runs the command without it.
Try the example from an agent the harness launches too.

The variable also reaches the Bash scripts that agents start. One that relied on the usual behaviour can then fail for agents and pass for people,
so look in the scripts that agents use here for a pipe whose first command may fail.

A filter such as `head` can exit early, causing the producer to receive
a broken pipe. With pipefail this can look like a failed check. So can a
`grep` that finds nothing.

A tool may still refuse a pipe, and a filter can hide diagnostics.
To inspect a long report, redirect output to a regular file, check
the command's status, then read the file.
