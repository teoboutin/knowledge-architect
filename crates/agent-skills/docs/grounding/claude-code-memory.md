# Claude Code memory: which machine-local instruction file a session loads

Findings established outside this project on how the `claude` harness, Claude Code, loads
`CLAUDE.local.md` in a git worktree, a subagent and a worktree the harness creates. Each is read again
at the source it names.

## The harness's documentation, read on 2026-12-05

- **A session loads the file from its working directory and every directory above it.**
  https://code.claude.com/docs/en/memory.md, section "How CLAUDE.md files load": "Claude
  Code loads `CLAUDE.md` and `CLAUDE.local.md` from your current working directory and every
  directory above it."
- **A gitignored file is in one worktree alone.** The same page, section "Import additional files":
  "If you work across multiple git worktrees of the same repository, a gitignored `CLAUDE.local.md`
  only exists in the worktree where you created it." A worktree nested in the directory of the
  worktree that holds the file loads it all the same, by the sentence above and the measurement
  below.
- **A subagent loads what the main conversation loads.**
  https://code.claude.com/docs/en/sub-agents.md, section "What loads at startup": "every
  level of the CLAUDE.md hierarchy the main conversation loads, including `~/.claude/CLAUDE.md`,
  project rules, `CLAUDE.local.md`, managed policy files, and any `AGENTS.md` files loaded as project
  instructions." The same page says the built-in Explore and Plan agents start without the
  CLAUDE.md files.
- **`.worktreeinclude` copies a gitignored file into a worktree the harness creates.**
  https://code.claude.com/docs/en/worktrees.md, section "Copy gitignored files into
  worktrees": "The file uses `.gitignore` syntax. Only files that match a pattern and are also
  gitignored are copied, so tracked files are never duplicated."

## Measured

- **A session in a worktree nested in the main worktree's directory holds the main worktree's
  `CLAUDE.local.md`, and not the main worktree's `CLAUDE.md`.** Measured with Claude Code 2.1.337 in
  this repository, whose main worktree holds a `CLAUDE.local.md`:

  ```sh
  git worktree add --detach .claude/worktrees/probe-local HEAD
  cd .claude/worktrees/probe-local
  claude -p "Answer only from the instructions loaded into your context at launch, without running any tool: list every path of a CLAUDE.md or CLAUDE.local.md file your context holds, as labelled." --max-turns 1
  ```

  The answer listed the main worktree's `CLAUDE.local.md` and the probe worktree's own `CLAUDE.md`,
  not the main worktree's `CLAUDE.md`.
- **A session in a slot of `klarch worktree`, under the main checkout's `.git`, holds the same
  files: the main worktree's `CLAUDE.local.md` and the slot's own `CLAUDE.md`, not the main
  worktree's.** Measured with Claude Code 2.1.337 in this repository, by the command above run in
  the slot a take printed, in place of the probe worktree:

  ```sh
  cargo klarch worktree take --agent probe
  cd .git/klarch/worktrees/<n>
  claude -p "<the prompt above>" --max-turns 1
  cd ../../../..
  cargo klarch worktree release <take id>
  ```

  The answer listed `CLAUDE.local.md` at the main checkout's root and `CLAUDE.md` at the slot's
  root, with the user-level `CLAUDE.md`, and no `CLAUDE.md` of the main worktree.
