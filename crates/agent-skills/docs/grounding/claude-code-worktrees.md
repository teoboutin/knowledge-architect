# Claude Code worktrees: how a session enters, leaves and keeps a worktree it did not create

Findings established outside this project on how the `claude` harness, Claude Code, treats a linked
worktree that a session enters by path, the skills and agents it holds there, and the worktrees it
sweeps. Each is read again at the source it names, or taken again by the measurement it describes.

## The harness's documentation, read on 2026-12-06

- **A session enters a worktree by path, and leaving keeps it.**
  https://code.claude.com/docs/en/worktrees.md: `EnterWorktree` with `path` enters a worktree that
  `git worktree list` lists, on first entry from the launch directory, and `ExitWorktree` "will not remove a worktree entered this way".
- **Entering a path outside the harness's own directory asks the owner's approval, every time.**
  The same page: "An `EnterWorktree` permission rule or choosing "don't ask again" doesn't suppress
  this prompt; only `bypassPermissions` mode skips it." https://code.claude.com/docs/en/tools-reference.md:
  a `path` outside `path@agent-config@worktrees/` "prompts for your approval before entering".
- **Entering moves the configuration with the session.** tools-reference.md: the move takes "the
  session's working directory, write access, and project configuration such as `CLAUDE.md` and
  settings to that location".
- **The tools say when to call them.** The tools' own descriptions in a session of Claude Code
  2.1.337: `EnterWorktree` is used when the user or the project's instructions direct it;
  `ExitWorktree` takes `action`, `"keep"` or `"remove"`, and is called when the user asks.
- **The periodic sweep leaves a worktree that `git worktree add` created outside the harness's
  directory.** worktrees.md: the sweep "removes worktrees that Claude created for subagents and
  background sessions once they are older than your cleanupPeriodDays setting", and leaves one
  created with `git worktree add` outside `path@agent-config@worktrees/`.
- **Skills load from the directory a session starts in.** https://code.claude.com/docs/en/skills.md:
  project skills load from the project's skills directory "in the directory where you start it and
  in every parent directory up to the repository root".
- **Sessions spawned in one directory share its files.** https://code.claude.com/docs/en/remote-control.md:
  the spawn mode `same-dir`, the default: "sessions share one copy of your files, so their edits can
  conflict".

- **The harness's own worktrees sit under its directory, on a branch it names.**
  https://code.claude.com/docs/en/worktrees.md: a worktree `--worktree <name>` makes is
  `.claude/worktrees/<name>/`, "on a new branch named `worktree-<name>`".

## Measured

- **A session keeps the skills and agents of the directory it started in, wherever it moves.**
  Measured with Claude Code 2.1.337 in a scratch repository whose main worktree and a linked
  worktree under `.git/klarch/features/` hold different copies of one skill and one agent, and the
  linked worktree a skill the main worktree lacks, by `claude -p` sessions, but for the row of
  `EnterWorktree`, which the owner ran in an interactive session, since the tool asks an approval a
  `-p` session cannot give:

  | how the session moved into the worktree | skill copy | agent copy | a skill only in the worktree |
  | --- | --- | --- | --- |
  | `cd` | main | main | not listed |
  | `EnterWorktree` with `path` | main | main | not listed |
  | read and edit files there, then `cd` | main | not tried | `Unknown skill` |
  | launched there, `cd <path> && claude` | worktree | worktree | available |

  Taken again by the same four runs, the one of `EnterWorktree` interactive, each asking the session
  which copy of the skill and of the agent it holds.
- **A `cd` into a directory inside the session's working directories carries to the calls of every
  later message; a call sent in the same message as the `cd` runs in the directory the session had
  before it.**
  Measured with Claude Code 2.1.337 from this repository's main checkout, by `claude -p` sessions
  told to `cd` into a feature worktree under `.git/klarch/features/`: with each later call sent
  alone, `pwd` and `git rev-parse --abbrev-ref HEAD` gave the worktree and its branch in three runs
  of three; with `pwd` sent in the same message as the `cd`, that `pwd` gave the main checkout and
  the next call, sent alone, the worktree, in three runs of three. In the session that landed the
  move by `cd`, after its `cd` into its feature worktree, a later message holding two calls, a file
  write and a shell command, ran the shell command in the worktree each time, its edits found there
  and the main checkout left clean. An earlier run of three, in which the working directory
  reverted at the next call once, recorded no message boundaries; the session assumed that the call
  was sent in the `cd`'s message, which the runs above show reverts. A `cd` outside the working
  directories reverts at the next call, and `--add-dir` with the directory makes it carry, one
  `claude -p` run each.
- **A subagent's working directory is reset between its calls.** Measured the same way, two
  `claude -p` sessions each dispatching one agent that ran `cd` into a slot under
  `.git/klarch/worktrees/`, then `pwd` twice, each call sent alone: both `pwd` gave the session's
  directory, with or without `--add-dir .git/klarch`. In a session that had moved into its feature
  worktree by `cd`, an agent's `cd <slot> && ...` and `git -C <slot> ...` ran in the slot, and its
  report written by a shell redirect under `.git/klarch/scratch/` was written; the Write tool refused
  the same file with "Subagents should return findings as text, not write report files".
- **`EnterWorktree` isolates the session and its subagents to the worktree.** In the session that
  landed feature worktrees, entered with `EnterWorktree` at its feature worktree under
  `.git/klarch/features/`, Claude Code 2.1.337 refused the session's commands naming a path under
  `.git/klarch/scratch/`, "This session is isolated in the worktree …, but this command names git in
  a form too complex to verify that it stays inside the worktree", and four reviewers it dispatched
  were refused a `cd` into their slots, a command naming one, or a write of their report outside the
  worktree; two reports written by a shell redirect were written.
- **After a `cd`, a transcript line's `gitBranch` can name no branch of the worktree, and its `cwd`
  follows the `cd`.** Read in the transcript files of the sessions that landed feature worktrees and
  the move by `cd`, the `gitBranch` and `cwd` fields of each line: after `EnterWorktree`,
  `gitBranch` gave the feature worktree's branch; after a `cd` into a feature worktree, `HEAD` until
  the branch's first push and the branch's name after it, while `cwd` gave the worktree.
- **`git worktree remove` keeps uncommitted work.** In a scratch repository, with git 2.53.0, it
  refused a worktree holding an untracked file, refused one holding a modified tracked file, and
  removed one whose only extra file was under an ignored `target/`.

## Observed, not measured

- **The harness lists a skill of a directory a session's agents worked in under a scoped name.** In
  a session of Claude Code 2.1.337 started in this repository's main checkout, once its subagents
  had read and run commands in slots under `.git/klarch/worktrees/<n>`, the harness listed each
  project skill of those slots again, under the name `.git/klarch/worktrees/<n>:<skill>`, described
  as the copy to use instead of the unscoped one when the files changed lie under that directory.
  Not established: whether it lists the copies of a feature worktree the session entered with
  `EnterWorktree`, what it lists for agents, and when the listing appears.

