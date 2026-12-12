---
kind: defect
---
# An edit behind an index mark inside a submodule passes the clean gate

## Summary

The gate `clean` of the gates library reads the index of the worktree the project lies in alone. A
file of a submodule that the submodule's own index marks assume-unchanged, then edited, is listed
by neither `git status` of the superproject nor `hidden_index_entries`, so the gate passes a tree
whose submodule differs from its commit.

## Details

### What

Reproduced with git 2.53.0 by the adversarial review of the branch that built the gate: a
superproject `sup` holding a submodule `m` with a committed file `f`, then, in `sup`,

```sh
git -C m update-index --assume-unchanged f
echo edited > m/f
```

`git status --porcelain` in `sup` prints nothing, `worktree_clean` of `path@git@src/repository.rs`
answers no path and `hidden_index_entries` no entry, so `clean_tree` of `path@gates@src/clean.rs`
passes. The same holds of a skip-worktree mark, by the same mechanism: each submodule keeps an
index of its own, which neither question reads. Not established: whether a project of the target
kind holds a submodule; `issue@check@a-submodule-is-a-project-of-its-own` holds that question for
the checker.

### Why it matters

`design@gates@the-clean-gate` exists so the gates' verdict is the commit's: a test reading the
edited file of a submodule passes on the merging machine and fails on a fresh clone, the failure the
gate is for. The head states the limit.

### What would close it

The clean tree reads, for each submodule the superproject's index records, that submodule's own
hidden entries, through a question of the git library that recurses, or `git submodule foreach`
asked through it, with a test of a superproject holding a marked, edited file of a submodule; or a
ruling that a submodule stays outside the gate, recorded in the head with its argument.
