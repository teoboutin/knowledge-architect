---
kind: observation
---
# Plain `check` under a sparse checkout reports every file outside the cone as an unstaged deletion

After `git sparse-checkout set docs/design` in a clone of a new project, `klarch check` exits 1 in phase 2. For each tracked file outside the cone
it says “git lists this file and the working tree does not hold it” and advises to stage the deletion, which would be wrong. `show`, `list`, `id`
and `generate` refuse for the same reason. `check --staged` and `commits` pass, because they read Git's objects. The result is
the same with `index.sparse`. (Git 2.53.0)

So a project worked on in this way cannot use plain `check` at all, against `goal@accessible-adoption`. The gate `clean` fails there too, for a
reason of its own that `path@gates@README.md` gives.

From reading the code, the walk lists such a file because the index still holds it, with the skip-worktree bit, and then does not find it on
disk. `design@model@git-supplies-the-walk` reports a missing tracked file on purpose. Otherwise a document could leave every
check because of the state of one working tree. We do not know whether anybody thought of a sparse checkout then.

## What is to be decided

What plain `check` judges there: the files on disk, Git's copies of the others, or nothing, with a refusal that names the sparse
checkout. The design then says so, and a test builds a sparse checkout.
