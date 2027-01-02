# What changes Git's answers from one caller to another

The same command can answer differently in a hook, in a subdirectory, in a
shallow clone or on another developer's machine. We ran these on Linux with Git
2.43.0 and 2.53.0 unless another version is named. material/rewriting-facts.sh
runs them again. The letters in brackets are its labels.

## What does Git give a pre-commit hook? `subject:hook-environment`

A hook runs inside a commit that does not exist yet. Git names the index
that commit will record.

| Commit being made | `GIT_INDEX_FILE` | `GIT_DIR` |
| --- | --- | --- |
| Of what is staged, or one that ends a merge | `.git/index`, relative | Not set |
| With `-a` | The absolute path of `.git/index.lock` | Not set |
| Of named paths | The absolute path of `.git/next-index-<pid>.lock` | Not set |
| In a linked worktree | The absolute path of that worktree's index | The worktree's own Git directory |

### `.git/index` can be the wrong one

With `-a` or named paths, `.git/index` still holds what was staged before. Only the file
in the variable holds what will be committed. (H1 to H4. The merge case was
tried with 2.53.0 only.)

### A relative value counts from the top of the work tree

It does not count from the current directory. (I1)

## Which commands get the caller's repository in their environment? `subject:variables-git-sets-for-commands`

### In a linked worktree, all that Git starts

`GIT_DIR` then holds the absolute path of the worktree's own Git directory. A Git command started below uses it whatever directory it runs in. So a program that
makes a repository of its own elsewhere writes into the caller's. Tried with Git 2.53.0 on Linux on 24 December 2026.

| Started by | In the main worktree | In a linked worktree |
| --- | --- | --- |
| `git rebase -x` | `GIT_SEQUENCE_EDITOR` | `GIT_DIR`, `GIT_SEQUENCE_EDITOR` |
| `git bisect run` | | `GIT_DIR` |
| A pre-push hook | | `GIT_DIR` |
| A pre-commit hook | `GIT_INDEX_FILE`, `GIT_EDITOR` and the author | The same and `GIT_DIR` |

`GIT_EXEC_PATH` and `GIT_PREFIX` were set in every case.

### Removing them

githooks(5) advises `unset $(git rev-parse --local-env-vars)` before working in another repository. That list leaves out the editors. A test of ours that ran `git rebase -i` with an
editor of its own then failed below `git rebase -x`, since `GIT_SEQUENCE_EDITOR` counts more than the setting `sequence.editor` it used.

`path@version-control@docs/grounding/material/variables-for-commands.sh` runs these again.

## Which settings change the form of an answer? `subject:configuration-changes-output`

A program that reads Git's text can lose or misname entries when a user has
one of these set. We found them by setting them on purpose. Nobody reported
one.

### Settings and the option that overrides each

| Setting or default | Effect | What fixes the form |
| --- | --- | --- |
| `log.diffMerges` as `combined`, `remerge` or `off` | `git log -m --raw` leaves out what a merge brings along its first parent (L1) | `--diff-merges=first-parent` |
| `diff.relative=true` | In a subdirectory, `git log --raw` names only the paths below it, relative to it (L2) | `--no-relative`. `diff-tree` is not affected. |
| `log.showSignature=true` | GPG's lines come before the record of a signed commit. Tried with 2.53.0 and a false signature. | `-c log.showSignature=false`. `rev-list` prints the id alone. |
| Commits dated before their parents | `rev-list --reverse` can list a child before its parent. Tried with 2.53.0. | `--topo-order` |
| `core.ignorecase=true` | `check-ignore Build/x` matches a rule for `build/` (V2) | `-c core.ignorecase=false` |
| `core.ignorecase=false` where the file of a tracked `A` is named `a` | `ls-files --others` lists `a`, and with `true` it does not (V3). Tried with 2.53.0 on a disk that keeps case apart. | Leave the clone's own value |
| Any `GIT_*_PATHSPECS=1` variable | `check-ignore --stdin` exits 128 (V1) | Unset it |

### Two commands that answer more or less than expected

- `git rev-parse --symbolic-full-name --end-of-options <rev>` prints
  `--end-of-options` as its first line. With `--verify` it does not. (P1)
- `git rev-list --objects` names a blob once, even when a range added it under
  several paths. (L3)

## How do you tell "no" from "Git failed"? `subject:exit-codes`

### The exit code can be the same for both

- `git rev-parse --show-toplevel` exits 128 in a bare repository and outside
  any repository. `--is-inside-work-tree` prints `false` in the first and exits
  128 in the second. (T1)
- Asked both at once, Git exits 128 in either case. Its message says "this operation must be run in a
  work tree" in the first and "not a git repository" in the second. (T2, with 2.53.0)
- With `core.worktree` set, `--show-toplevel` exits 0 and names that directory even where
  `--is-inside-work-tree` prints `false`. (T3, with 2.53.0)
- `git merge-base` exits 1 when two commits have no common ancestor.
- `git check-ignore target` does not match a rule `/target/` while the directory
  is absent. `target/` does. When `target` is a link the question fails with 128.
  (material/worktree-facts.sh, I1 and I2)
- `git check-ignore --stdin` exits 128 and answers about no path if one of them leads through a link or into a
  submodule, or begins with the magic of a pathspec, such as `:!a.md`. It takes `:/a.md` for the `a.md` at the top of
  the repository. `./` in front makes it read both as names of files. (By hand with 2.53.0, 25 December 2026)

## What does a shallow clone hide? `subject:shallow-clones`

### From its merge base, the range of a linear branch is whole or absent

We cloned a branch of three commits, cut from a main branch that had moved on, at several
depths. Where the clone was too shallow to hold the common ancestor, `git
merge-base` exited 1. From the first depth that held it, the range had all
three commits. So the merge base never came out as a wrong commit. (S1)

This holds for a linear branch. A branch that merged main can hold a merge base and still miss commits. A test of `commits` clones such a branch at depth 2, and the clone has the merge
base while commits from before the merge are missing. See `design@check@branch-shas-are-refused`.

### A range that starts at a branch can be cut without a word

In a clone of depth 2 of a linear branch of three commits, `git rev-list origin/main..HEAD` listed two and exited 0, while `git merge-base` exited 1. The
commit where the clone was cut appears to have no parent. `commits` refuses such a range, per `design@check@one-command-judges-messages-after-the-commit`. (24 December 2026)

### A search for the origin of a line names the commit where the clone was cut

The first of five commits wrote a line. In a clone of depth 2, `git log -S`, `git log --diff-filter=A` and `git blame` all named the fourth commit, and none of them
reported anything. Only `git blame` marks it, with `^` before the hash, and it marks the first commit of a complete clone in the same way. That commit appears to have no parent, so everything in it looks new. `git rev-parse --is-shallow-repository` prints
`true` in such a clone. `git fetch --unshallow` repairs it. In a trial from a linked worktree it also moved `origin/main` and added a tag, which every checkout of the repository then saw. (By hand with 2.53.0, 2 January 2027)

### A fresh clone has no history of its remote refs

`git reflog show origin/main` prints nothing after a clone. The first fetch
that moves the ref adds an entry. (S2)

## What do replace refs and grafts hide? `subject:replaced-objects`

### Reading the raw object shows the stored parents

| Reading | Under `git replace --graft` | Under a line in `.git/info/grafts` |
| --- | --- | --- |
| `git cat-file commit` | Shows the replacement | Shows the stored parents |
| The same with `--no-replace-objects` | Shows the stored parents | Shows the stored parents |
| `rev-list --parents --no-replace-objects` | Shows the stored parents | Still hides them |

Git calls the grafts file deprecated each time it reads it. (G1, G2)
