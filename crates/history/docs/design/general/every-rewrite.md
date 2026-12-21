# Every rewrite

## A rewrite refuses a range holding a merge commit, the parents read from each commit's stored object `subject:a-rewrite-refuses-a-merge-read-from-the-stored-parents`

Every rewrite reads each commit of the range from its raw object, by `read_commit_object`, and
refuses, exit 1 in the plan run, where a commit's stored object does not name exactly one parent,
the commit before it, the merge base for the first. The check is `reword_refusals` of `git`, which
the plan run and `git`'s `reword` both make over the same objects, per
`design@git@stored-objects-read-whatever-replace-refs-and-grafts-say`, so a merge hidden by a replace
ref or a grafts line is refused. `assumption@linear-development-history` expects linear ordinary
development but does not make a particular range safe: each operation establishes the conditions it
relies on before it changes history, and this check is how a rewrite establishes them. The refusal keeps a
rewrite from replaying a merge as a linear commit, which would drop its other parent's line from the
branch. A tree-changing rewrite makes the same refusal through `git`'s `fold`, which reads each
commit's stored object and refuses, before any write, one that does not name exactly one parent,
`ReplayError::NotOneParent`, which the plan reports, exit 1. `list-large-paths` reads the range and rewrites nothing, so it needs no refusal: it reads a
merge along its first parent.

- `relies-on` `design@git@stored-objects-read-whatever-replace-refs-and-grafts-say`
