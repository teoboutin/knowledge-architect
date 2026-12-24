---
kind: defect
---
# `klarch commits -- --stdin` passes without judging a commit

Git reads the range it is given as an option. `klarch commits -- --stdin` and
`klarch commits '^HEAD'` print `commits: no commit is in range` and `PASSED: no
findings`, and exit 0. A gate given such a value would pass on commits nobody
judged. We know of nobody who did this.

## Where else a caller's text reaches Git

We tried these with Git 2.53.0.

- `ignores(root, "--stdin")` answers that the path is not ignored, whatever the
  rules say.
- `blob_bytes` given a directory answers with the bytes of the tree object.
- `klarch init --name p -- --stdin` exits 2 with Git's message, which is right.

`history` and `worktree take` resolve a revision to a commit first, with
`--end-of-options`, and pass only its id on.

## Leads

Resolve the ends of the range in the same way. Decide separately whether an empty
range should pass at all.
