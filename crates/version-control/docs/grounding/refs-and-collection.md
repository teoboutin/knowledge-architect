# How Git writes refs and collects objects

We ran these on Linux in repositories made for the purpose, with the default
configuration and refs stored as files. Unless a version is named, Git 2.40.0,
2.43.0 and 2.53.0 gave the same results. material/git-facts.sh runs most of them
again in a new directory.

## How long does a commit last when no branch holds it? `subject:when-an-unreferenced-commit-goes`

Git keeps an object while something reaches it. Several things can reach a
commit besides a branch, and some of them are easy to lose.

### What keeps it

| Holder | How long |
| --- | --- |
| Any ref, also under a prefix of our own | Until the ref is deleted. Such a ref has no reflog. `git push --mirror` sends it. A clone and `git push --all` do not. |
| A reflog entry | Until it expires. `git branch -D` deletes the reflog of the branch. |
| The HEAD of a linked worktree, or its reflog | Until `git worktree remove`, or until the entry expires. Even `git gc --prune=now` keeps it before that. |
| An index, for a staged file | Until the index is reset |

`git update-ref` on the current branch adds reflog entries with an empty message,
so `git reflog` does not say what moved the branch.

### A worktree that is away for a moment

`git worktree prune` drops the record of a worktree whose directory is missing, at
once, unless it is locked. The directory is no longer a repository when it
comes back. `git gc` keeps the record at first. Its documentation gives a limit of
three months, which we did not measure.

### Which commands start a collection

`git commit` starts one when enough loose objects have gathered. `update-ref`,
`read-tree`, `hash-object -w`, `git merge-tree`, `commit-tree`, `checkout` and the
`worktree` commands did not, with `gc.auto=1` and 800 loose objects. Nor did
`mktree`, tried on 2.53.0 only. material/automatic-gc.sh runs the test again.

## What happens when a ref being written is a symbolic ref? `subject:writing-a-symbolic-ref-writes-its-target`

A symbolic ref names another ref, as HEAD names a branch.

### The target is written unless `--no-deref` is given

- `git update-ref -d` on a symbolic ref deletes its target and leaves the link
  pointing nowhere.
- Creating a ref through a link that points nowhere creates the target.

With `--no-deref` the first deletes the link alone.

### Versions differ when the link points nowhere

`git update-ref --no-deref <link> <commit> ""` asks to create a ref that must
not exist. Git 2.53.0 refuses it. Git 2.40.0 and 2.43.0 replace the link and
exit 0. The `create` command of `git update-ref --stdin` does the same there, and so
does an old value of forty zeros. We did not try the versions in between.

`git symbolic-ref HEAD` follows a chain of links to its end.
