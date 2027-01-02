---
kind: opportunity
---
# The walk does not report the untracked files git's per-clone exclude file removes from it

A line in `.git/info/exclude` takes an untracked document out of every check on one clone and not on another. Both runs can pass.
Git has no option to leave this file out, and no check says what it removed. A contributor can therefore take a local pass for a check of the
documents that CI reads. See `design@check@meaning-of-a-pass`. The only sign today is the line `walk: n file(s)`, as
`design@model@git-supplies-the-walk` explains.

The user's own ignore file cannot do this, per `design@git@per-user-ignore-file-left-out`. The exclude file is the only source of ignore rules left
that is not part of the commit.

## The check to write

At every `check`, name the untracked files that the exclude file alone removes. They are the files that the first command lists and the second does not:

```sh
git -c core.excludesFile=/dev/null ls-files -z --others --exclude-per-directory=.gitignore
git -c core.excludesFile=/dev/null ls-files -z --others --exclude-standard
```

Tried with git 2.53.0 in a new repository with `a.md`, `b.md` and `c.md`, where `.gitignore` names `b.md` and the exclude file names `c.md`. The
difference is `c.md`. We have not tried older versions of Git, down to 2.43, the oldest we support.

A check may start no process, so the caller takes the second listing and hands it in, as it does with the walk.

Still open is whether this is a finding or a line of the summary. A test adds a line to the exclude file of a sandbox and expects the
report to name the file. Then `design@git@per-user-ignore-file-left-out` and `design@model@git-supplies-the-walk` have to say that the
check exists. Even then two versions of Git might list one commit differently.
