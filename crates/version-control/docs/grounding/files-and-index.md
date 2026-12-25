# How Git treats files and its index

We ran these in repositories made for the purpose, on Linux with the default
configuration. material/git-facts.sh runs most of them again in a new directory.

## A file written again with the same bytes can stop `read-tree` `subject:stale-index-entries`

The index records a time and a size for each tracked file, so that Git can
tell most unchanged files without reading them. A tool that writes a file
again with the same content changes the time.

### Which commands notice, and which stop

| Command, in that state | What it does |
| --- | --- |
| `git status` | Reads the file, finds it unchanged and records the new time in the index |
| `git --no-optional-locks status` | Reports the file as clean and leaves the index as it was |
| `git read-tree -u -m <old> <new>` | Refuses with "not uptodate" if the file differs between the two trees |
| `git update-index -q --refresh` | Records the new time. A file that really differs is left for the next command to judge, and the exit code is 0 |
| `git rebase` | Goes through |

So a check that says the tree is clean without writing to the index does not
promise that `read-tree` will accept it. Refresh the index between the two.

The refusal and the two forms of `status` gave the same results with Git
2.40.0, 2.43.0 and 2.53.0. We tried the exit code of the refresh and the rebase
with 2.53.0 only.

## Which files does Git replace or delete without a word? `subject:what-git-overwrites-silently`

`git status` shows edits and untracked files, and Git mostly refuses to destroy
those. It treats two other kinds differently.

### An ignored file counts as expendable

| Command | An ignored file | An untracked file that is not ignored |
| --- | --- | --- |
| `git read-tree -u -m <old> <new>`, where `<new>` tracks the path | Overwritten, exit 0 | Refused |
| `git read-tree -u -m <old> <new>`, where `<new>` has a file in place of the directory it is in | Deleted, exit 0 (2.53.0). `git rebase` does the same. | Not tried |
| `git checkout <branch>`, in the first case | Overwritten, exit 0 | Not tried |
| `git worktree remove` | Deleted with the worktree | Refused, unless `status.showUntrackedFiles` is `no`. Then it is deleted without a word (2.53.0). |
| `git clean -xdf` | Deleted. A linked worktree inside an ignored directory is skipped, and `-ffdx` deletes it too. | Deleted |

### An edit can be hidden from `git status`

A tracked file marked `assume-unchanged` or `skip-worktree` can hold an edit
that `git status` does not show.

- `git read-tree -u -m` refuses to overwrite it. It also refuses a marked file that was written again with
  the same bytes, since `git update-index --refresh` skips marked files (2.53.0).
- `git worktree remove` deletes it with the worktree, without `--force`.
- `git checkout --force` to the same commit restores the file marked
  `assume-unchanged` and leaves the one marked `skip-worktree`.

The results were the same with Git 2.40.0, 2.43.0 and 2.53.0.

## Where does `git apply` find the place of a change? `subject:applying-a-patch`

A tool that changes a file and later wants to take the change out can ask Git to
reverse a patch. Someone may have edited the file in between.

### An edit nearby makes the reverse fail

We changed line 10 of 20, edited another line and then reversed the first change. Git 2.53.0 on Linux, 24 December 2026.

| The edit is | `git apply -R` | `git apply -R -C1` | `git merge-file <file> <changed> <original>` |
| --- | --- | --- | --- |
| On the same line or the next one | Refuses | Refuses | Leaves conflict markers |
| Two or three lines away | Refuses | Works | Works |
| Four lines away | Works | Works | Works |

A patch carries three lines around the change, and all of them must match. `-C1` asks for one on
each side. A refusal writes nothing.

### Without `-p1`, Git can look for the wrong file

A patch names its file as `a/pkg/m.py`, and Git takes the first directory off. The manual gives one as the default. For a patch without a `diff --git` line,
Git guesses the number when it runs below the top of the repository. In the directory `pkg` it also took off the `pkg` in the name, although the file was `pkg/pkg/m.py`, and
stopped with "pkg/m.py: No such file or directory", a path seen from the top. With `-p1` it found the file. Git 2.53.0 on Linux, 24 December 2026.

With `-p1`, Git refuses a patch that names a file as `m.py`, without a directory in front. Without the option it accepts that.

### `--check` does not say where

The line number in a patch is a hint. Git accepts the change wherever its
text fits. We put a copy of the original text behind the changed one, and
`git apply --check` succeeded although the change was still in its place. So it cannot
prove that a change is gone.

## What do `git status` and `git ls-files -v` leave out? `subject:hidden-index-state`

### `status` can write

Its manual says that it "will automatically refresh the index, updating the
cached stat information from the working tree and writing out the result".
Scripts "should consider using git --no-optional-locks status", which does not
write. We read this in git-status(1) of 2.53.0.

### Letter case in `ls-files -v`

A lower-case letter marks an entry as `assume-unchanged`. `-f` uses lower case
for something else, files that a file system monitor vouches for, so do not
combine the two. We read this in git-ls-files(1) of 2.53.0.

### A file added with `-N`

After `git add -N <file>`, `git ls-files -s` lists the file and `git diff --cached`
does not. A commit leaves it out. (material/rewriting-facts.sh, N1)
