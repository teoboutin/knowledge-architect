# Claude Code and feature worktrees

These findings come from the archived investigation. Run
`git show v0.12.0:crates/agent-skills/docs/grounding/claude-code-worktrees.md`
for the original documentation readings, trials and observations.

## How a session enters a worktree and names its branch `subject:claude-worktree-entry`

### December 2026 documentation and Claude Code 2.1.337 trials `tag:applicability`

The 6 December reading of the [worktree documentation](https://code.claude.com/docs/en/worktrees.md)
described `--worktree <name>` creating a branch named `worktree-<name>`
under a checkout using .claude/worktrees/. This was a documentation
reading. The following trials concerned changing directories in an
existing session. Check the installed version before generalising.

### When a directory change persisted

From the main checkout, Claude Code 2.1.337 sessions launched with
`claude -p` changed into a linked worktree under .git/klarch/features/.
With calls sent separately, `pwd` and `git rev-parse --abbrev-ref HEAD`
identified the worktree and its branch in three runs. In three runs
where the session sent `pwd` in the same message as `cd`, that call
reported the original checkout and the following separate call
reported the worktree. An earlier inconsistent run did not record
message boundaries, so its cause remains uncertain.

A change outside the session's working directories reverted on the
next call. Adding the directory with `--add-dir` made it persist.
The investigation reports one run of each. It examined subagents
separately. Do not extend these main-session results to their calls.

## Why a branch filter can miss a session `subject:claude-worktree-transcript`

### Historical transcripts after entering a linked worktree `tag:applicability`

The investigation compared the recorded branch and working directory
in the sessions that introduced feature worktrees and the move by
`cd`. It did not establish a version-independent rule for these fields.

After `EnterWorktree`, `gitBranch` named the feature branch. After a
move by `cd`, `cwd` followed the move while `gitBranch` said `HEAD`
until the first push and named the branch afterwards. The timing alone
does not establish that pushing caused the change.

To compare another installation, inspect both fields before and after
the move and on either side of the first push. Record how the session
entered the worktree. Even if new sessions always name the branch,
readers of older files can still encounter this discrepancy.
