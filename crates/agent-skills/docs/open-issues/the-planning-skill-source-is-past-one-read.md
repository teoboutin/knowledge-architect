---
kind: design
---
# The source of the planning skill is past one read

## Summary

`path@agent-skills@content/skills/planning/SKILL.md` is more than a session reads whole in one
pass: a Read of it is refused. The size signal for a split of
`design@agent-skills@module-split-guidelines` holds for the source, which the review of a change to
the shipped text reads. No work has yet needed the split, so it is weighed again at the design or
the planning of the next work that changes the file's text, per
`design@agent-skills@split-issue-reenters-at-planning`.

## Details

### What

- **Size.** The file has 931 lines (`wc -l`). A Read of it with offset 1 and limit 1000 is refused
  with "File content (25539 tokens) exceeds maximum allowed tokens (25000)", measured by the
  code-split scout at the grounding of `spec@plans@permanent-worktree-slots`, and again by the
  session that opened this entry. The installed copy, `skill@knowledge-architect-planning`, holds
  no `%%` comment and reads whole: the signal holds for the source alone.
- **The signal against.** The work of `spec@plans@permanent-worktree-slots` edits one clause of the
  file, the design-record auditor's "a worktree of its own detached at it", and a move beside that
  edit would hide it, so that work makes no split.

### Why it matters

A review of a change to the file reads in parts a file it cannot read whole, which
`design@agent-skills@module-split-guidelines` names as the failure a split prevents.

### What would close it

A split of the skill planned and committed before the next work that changes its text, as
`skill@knowledge-architect-planning@cutting-steps-and-slices` says of a split; or that work's
argued decision that no split pays.

### Suspected mechanism

Each procedure of planning is added to the one skill that owns the activity, and no work that
added one weighed a split.

### Re-entry point

The design discussion or the planning of the next work, after
`spec@plans@permanent-worktree-slots`, that changes the text of
`path@agent-skills@content/skills/planning/SKILL.md`.
