---
kind: todo
---
# A scratch directory `worktree take` prints lies under git's common directory, so `klarch init` refuses to make a project there

## Summary

`cargo klarch worktree take` gives each agent a scratch directory under
`<git common dir>/klarch/scratch/<take id>/<agent>/`. An adversarial reviewer that builds a scratch
repository to attack a command of the checker cannot build it there: `klarch init` refuses a path in
a git directory. The reviewer then writes its working files outside the directory its brief names,
against `skill@knowledge-architect-review@review-invariants`, which asks that working files go in the
scratch directory.

## Details

### What

Seen in the review before the merge of the branch that makes `commits` refuse a citation of any
commit of the branch: the adversarial reviewer scoped to the manifest's base ran `klarch init` in
`/home/<user>/dev/knowledge-architect/.git/klarch/scratch/<take id>/adv-manifest/p1`, and it
refused with "lies in a git directory, which no walk reads". It built the project under
`$HOME/.cache/claude-tmp/` instead. The scratch directory's place is set by `worktree-pool`, whose
`take` writes into it the `Cargo.toml` of a workspace of its own.

Not established: whether a project copied there by hand, rather than made by `init`, is walked,
since the walk reads nothing in a git directory either.

### Why it matters

An adversarial review of a command that reads a project needs a project to run it on, and the one
directory its brief gives it cannot hold one, so each such reviewer chooses another place, which
`worktree release` does not keep and nothing names in the record.

### What would close it

The scratch directory of a take moved outside git's common directory, such as beside the main
checkout under an ignored path, with the place the review skill names updated; or the review
skill's invariant on scratch directories naming where a reviewer builds a project, outside every
git directory, with a test that `klarch init` succeeds there.
