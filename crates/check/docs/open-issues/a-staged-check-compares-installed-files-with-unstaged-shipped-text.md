---
kind: defect
---
# In a project that builds the checker from its own tree, `check --staged` compares the staged installed files with unstaged shipped text

## Summary

In this repository, the binary `cargo klarch` runs is built from the working tree, so the text it
ships is the working tree's `path@agent-skills@content/`, staged or not. `check --staged` compares
each staged installed file with that text. A commit that stages one edited skill and its installed
copy, while another edited skill and its copy stay unstaged, is reported: the unstaged skill's
staged installed copy "differs from what version 0.6.0 ships". A clean checkout of the same staged
tree builds a binary from the staged text and passes.

## Details

### What

Reproduction, as observed in this repository with checker version 0.6.0:

1. Edit three files of `path@agent-skills@content/` (two skills and one agent) and run
   `cargo klarch install-agent-skills`, which rewrites the three installed copies under .claude.
2. Stage one skill's source and its installed copy only.
3. `cargo klarch check --staged` failed, in phase 2 at that version and in the last phase since, with two findings, one per unstaged pair, each
   on the installed copy: "this installed file differs from what version 0.6.0 ships for this
   project".
4. Commit the staged pair anyway, then the other two pairs one commit each, and run
   `cargo klarch commits origin/main..HEAD`: every commit passes, the tree half included.

The comparison is the first loop of `check` in `path@check@src/check/agents.rs`, over
`inputs.shipped`. In this repository `inputs.shipped` is the list the binary was compiled with,
from the working tree's content/, since `path@agent-skills@build.rs` reads the files at build
time. The staged installed copies of the unstaged pairs hold the old text, while the binary ships
the new.

Ruled out: the commits themselves. `commits` judges each commit's tree with the tip's checker and
passed all three. Assumption, not established: a project that pins a published checker never
meets this, since its binary's shipped text does not move with its working tree.

A further instance: P2 of the project file and C1 of the workflow file of the retrospective of the
session that reduced the grounding's reading, 2026-10-25. With installed-text sources edited and
installed, a commit of the Rust changes alone failed `check --staged` on seven installed files; the
session folded the code and the text repairs into one commit.

Another: C1 of the workflow file of the retrospective of the session that closed about twenty open
issues before a release, 2026-11-01. Twice, a commit of part of the edited shipped-text sources failed
`check --staged` and `index --staged` on the installed copies of sources left unstaged, while
`commits` passed the commits; the session folded unrelated text changes into one commit.

Three more, from the retrospective files of three slices of this repository of 2026-11-14, on
0.10.0 builds: the slice that gave each Component's head its arguments, and the slice that moved
the conformance check before the harvest, each met four installed copies reported as differing
while their sources' edits sat unstaged; the first committed past the finding and judged the
commit with `commits`; in the slice that planned the splits, a repair agent committing one installed-text fix
apart from the others checked that commit's tree in a scratch worktree, and the slice's record
searcher had graded this entry `unrelated` to the work.

A further one, from the standing answers of
2026-11-15-knowledge-architect-intake-forty-seven-files-klarch-workflow: a repair agent ran
`check --staged`, which failed as an artifact of staging installed copies apart from their sources,
and committed past it, the failure seen.

Another, C2 of 2026-12-05-knowledge-architect-one-bounded-path-klarch-workflow, on a build at
`v0.11.0-72`: an implementing agent met the finding on each step of its branch that edited the
installed text's source, the installed copies reported as differing from the shipped text while
source edits sat unstaged.

### Why it matters

`design@check@staged-check-semantics` states that `check --staged` applies `check`'s rules "as on a
clean checkout of the staged tree". On a clean checkout of this staged tree the comparison passes,
so the staged check reports a finding that the checkout does not have.
The primer, `primer@checker-model`, asks that a failing staged check be repaired before the
commit, so a session that commits edits of several
installed texts one by one meets a finding it cannot repair except by staging them all at once.

### What would close it

A change in which `check --staged`, in a project whose checker is built from its own tree, compares
the staged installed files with the staged shipped text, or reports that it cannot, with a
regression test that runs the reproduction above in a mock project; or a decision, recorded in
`design@check@staged-check-semantics`, that this case is accepted and how a session commits one
pair at a time; or, the smaller repair that retrospective proposes, the finding's message names that
the shipped text compared is the binary's own, built from the working tree, so a partial commit
stages each source with its installed copy.
