---
kind: todo
---
# A release's checks of the shipped text, of crates.io and of the package lists are run by hand

## Summary

Steps 4 to 7 of `skill@klarch-release` check the shipped text, query crates.io for each crate and
compare each crate's package list with the list the step names. Each result follows from the tree,
the skill's rules and crates.io's answer, with no judgement, and a session carries each by hand at
every release. The procedure is this repository's own, so its command is this tool's, per
`design@xtask@a-local-task-is-the-maintenance-tool-s`.

## Details

### What

The checks, in `path@agent-config@skills/klarch-release/SKILL.md`:

- step 4, the shipped text cites no entry: a `grep -noE` over the installed saved workflows for
  every backticked span holding an at sign, and a `grep -rnoE` for every path reference under the
  anchor word for every Component in the installed primer, skills and agents, each span read by the
  session;
- step 5, every name the shipped text uses is shipped: a `grep -rhoE` of the names that open with
  the installer's prefix, compared with the shipped set by the session;
- step 6, crates.io: one `curl` per crate for the version, and one for the crate, each answer read
  for a 404;
- step 7, the package lists: `cargo package --list -p <crate>` per crate, each compared by reading
  with the files the step names.

The move of each crate's `## Next release` heading to the new version, at step 2, was done by `sed`
over every changelog in the same release; it is generic to a project that declares `[changelog]`,
so its command is the subject of
`issue@knowledge-architect@no-release-procedure-is-shipped-to-a-consuming-project`, not this
entry's.

Instance: the standing answer on work done by script or by hand of the retrospective workflow file
2026-12-01-knowledge-architect-release-0-11-0-klarch-workflow, which says of the first group "a
release preflight command could compute all of them".

### Why it matters

The checks recur at every release and follow from the tree, a task
`goal@tasks-a-tool-does-better-are-the-tool-s` gives a tool once the owner takes it in; each is a
comparison a session can misread. A misread package list ships a version with a file missing or
added, and a published version never changes; a crate missed in the crates.io queries, such as one
another account holds, fails its upload after the crates before it in the order of
`design@knowledge-architect@partial-publish-rerun` are published.

### What would close it

A `cargo x` command, a release preflight, that runs the checks of steps 4 to 7 and prints each
finding, with a test over this workspace; the skill's steps naming it in place of the hand checks.
Or this entry closed on the owner's word that the task is not taken in.
