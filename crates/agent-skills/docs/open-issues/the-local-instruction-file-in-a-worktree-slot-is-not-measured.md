---
kind: deferred
---
# Whether a session in a slot of `klarch worktree` loads the main checkout's local instruction file is not measured

## Summary

`design@agent-skills@local-file-machine-facts` keeps one machine-local instruction file per
checkout, `CLAUDE.local.md` at the main checkout's root, and says a session in a worktree inside the
checkout's directory loads it, as measured for a worktree under .claude/worktrees/. The slots that
`spec@plans@permanent-worktree-slots` plans sit under git's common directory, the main checkout's
`.git`, and whether a session started in one loads the file is assumed, not measured.

## Details

### What

Measured with Claude Code 2.1.337: a `claude -p` session started in a worktree at
.claude/worktrees/probe-local of this repository held the main checkout's `CLAUDE.local.md` in its
context. The harness's documentation says it loads `CLAUDE.local.md` from the working directory and
every directory above it. A slot is `<common>/klarch/worktrees/<n>`, `<common>` the main
checkout's `.git`, so the main checkout's root is above it, and the documentation predicts the
file loads there too. Not established: that the harness, which may stop its walk upward at a
repository's boundary, reads past the slot's own worktree into a directory above `.git`. No slot
exists yet to run the measurement in.

### Why it matters

A session in a slot that does not load the file works without the facts of its machine, such as a
correction of the harness's prompt, while
`skill@knowledge-architect-agent-configuration@where-text-goes` tells it that a worktree inside the
checkout loads the file. That strains `design@agent-skills@local-file-machine-facts`.

### Trigger

The landing of the work of `spec@plans@permanent-worktree-slots`, whose first slot is the place to
run the measurement: a `claude -p` session started in a slot, asked whether its context holds the
main checkout's `CLAUDE.local.md`. A load closes this entry; a miss reopens the head's statement on
worktrees, and the installed text that restates it, under `skill@knowledge-architect-design`.
