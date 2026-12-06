---
kind: defect
---
# A session in a feature worktree dispatches reviewers who cannot use their slots

## Summary

Once a session has entered its feature worktree with `EnterWorktree`, Claude Code holds it, and
every subagent it dispatches, to that worktree: a command naming a path under the clone's `.git/`,
or a write outside the worktree, is refused. Every path of the pool lies under `.git/klarch/`, so a
reviewer dispatched there cannot enter its slot nor write its report in its scratch directory,
against `primer@feature-worktrees`, which has every dispatch of the session happen in the feature
worktree, and `skill@knowledge-architect-review@review-invariants`, which has each reviewer work in
a slot of the pool.

## Details

### What

Observed with Claude Code 2.1.337, in the session that landed feature worktrees, at its first branch
after the merge, whose feature worktree `klarch worktree feature` made at
`<common>/klarch/features/<name>` and the session entered with `EnterWorktree`:

- the session's own commands: a `mkdir` and a redirect into the take's scratch directory under
  `.git/klarch/scratch/` were refused, "This session is isolated in the worktree …, but this command
  names git in a form too complex to verify that it stays inside the worktree"; so was a commit
  chained with `&&` to `cargo klarch commits`, and a script whose heredoc named git, each run
  alone once split;
- `cargo klarch worktree take` run in the worktree leased its slots, naming no path;
- four reviewers dispatched with their slots: the code-shape and the code-claims reviewers were
  refused a `cd` into the slot, a command naming it, and a write of their report to the scratch
  directory, by a shell redirect and by the Write tool alike, "outside this session's worktree";
  the standing-state reviewer ran three commands in its slot, then was refused a fourth there, and
  its report was written in the scratch directory, as the self-consistency reviewer's was. All four
  read the feature worktree instead, which held the commit under review, and edited nothing.

Not established: whether a permission mode or a setting lifts the refusal, and whether it holds for
a worktree outside the clone's `.git/`.

### Why it matters

A review dispatched from a feature worktree runs in no slot: its reviewers read the session's own
working tree, which the dispatcher's next edit changes under them, and they cannot run a build or a
mutation of their own, which the slots exist for, per `design@worktree-pool@pool-location`; and a
report the harness refuses survives only as the reviewer's returned text. Every review before a
merge meets it, in every project that follows `primer@feature-worktrees` with this harness.

### What would close it

A measurement of what lifts the refusal, then a design discussion under
`skill@knowledge-architect-design` reopening
`design@agent-skills@session-enters-by-enter-worktree` or
`design@worktree-pool@feature-worktrees-under-the-common-directory` on it: a dispatch made after
`ExitWorktree`, a pool or a feature worktree placed elsewhere, or a setting the setup skill asks
for; and the instruction built, with a review whose reviewers each use their own slot from a session
that follows it.
