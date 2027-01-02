# How Git stores, merges and replays commits

We ran these on Linux with Git 2.43.0 and 2.53.0 unless another version is
named. material/rewriting-facts.sh runs them again. The letters in brackets
are its labels.

## Is the message you read the message that was stored? `subject:a-commit-message-can-change-when-read-or-written`

### `%B` changes it

`git log --format=%B` adds a line feed. A message written back from it has one
blank line more at its end. It also converts a message to UTF-8 from the
encoding the commit names. `git cat-file commit` prints the stored bytes. (M1, M2)

### What each command does with bytes that are not UTF-8

| Command | A Latin-1 byte with no declared encoding |
| --- | --- |
| `git commit`, `git commit-tree` | Warns, and converts it as if it were Latin-1. With `i18n.commitEncoding` set, it keeps the bytes and records that encoding. |
| `git hash-object -t commit -w` | Stores it, without a word |

(M3, M4. The setting was tried with 2.53.0.)

### What Git refuses to write

`git commit` refuses an empty message. `git hash-object -t commit` refuses a NUL byte in the
message and an author line with no email. The release notes of 2.40.0 say that it
"now checks that the resulting object is well formed with the same code as "git
fsck"". Without `-w` it makes the same check and writes nothing. (M5, O1)

## What does `git merge-tree` do that a checkout would? `subject:merge-tree`

`git merge-tree --write-tree --merge-base=<parent> <onto> <commit>` applies
one commit's change to another, in memory. `--merge-base` is new in 2.40.0, per its
release notes.

### It merges as `git rebase` would

- It follows renames. An edit lands in the renamed file. (R1)
- It runs the merge drivers that `.gitattributes` names. A driver configured to keep
  our side drops the other change, and says nothing. (R7)
- It reads `.gitattributes` from the files on disk, although it touches none of them. The same
  merge ended in a conflict without that file, and went through once an uncommitted one named such a
  driver. Tried with 2.53.0.
- A file added to a directory that the other side renamed is a conflict. (R5)
- With `merge.renames=false`, 2.53.0 reports a conflict for the renamed file.
  2.40.0 and 2.43.0 follow the rename all the same. (R3)

### It exits 1 for a conflict

It still writes a tree, with markers in the files. With `--name-only` it names each
conflicted path once. (R6)

### Some conflicts name no path

When one side splits a directory and the other adds a file to it, Git cannot tell where the file
goes. It exits 1 and lists no path, and the file stays in the old directory. Only the messages say
so, in a type that starts with `CONFLICT`. (R8)

## When are two changes the same to `git patch-id`? `subject:patch-ids`

### The path counts, and so does the context

The same edit has another id once the file has been renamed, or when
a neighbouring line has changed. `git diff -U0` leaves the neighbours out. So
patch ids tell correct replays apart from their originals, and `git cherry`
prints `+` for a commit that landed after someone resolved a conflict in it.
(R2, R4, and R1 of material/worktree-facts.sh)

## When does Git stop looking for moved files? `subject:renames-above-the-limit`

It pairs a deleted file with a new one by comparing their contents. Above `diff.renameLimit`, 1,000 files by default, it leaves that out, prints a warning and still
exits 0. A caller that reads only the output sees a deletion and a new file for each move.

### Only when the names of the files change too

We moved 1,300 files to another directory in one commit and edited each. (R9, with 2.53.0 alone)

| The files | Moves that `git diff -M` named |
| --- | --- |
| Kept their names in the new directory | All 1,300, without a warning |
| Got new names too | None, with a warning |
| Got new names too, with `-l0`, which lifts the limit | All 1,300 |

So the common move of a whole directory does not show the problem.

## What does `git rebase` do without asking? `subject:rebase-behaviour`

### It drops, folds and keeps by its own rules

- It drops a commit whose change is already on the new base. (A3)
- It goes ahead with unrelated untracked files present. (A4)
- `git rebase --autosquash` without `-i` folds nothing before 2.44.0, and exits 0.
  We measured that with 2.40.0 and 2.43.0. It folds with 2.53.0. (A2)
- `--empty=stop` is refused by 2.43.0. `--empty=ask` works with both. (A1)
- The body of a `squash!` commit goes through the editor's clean-up, which
  deletes its lines that begin with `#`.
- It runs the `pre-rebase` and `post-rewrite` hooks, per githooks(5).

### After a conflict it can change the message

We stopped a rebase of a commit whose message has a line beginning with `## `,
resolved the conflict and tried four ways to go on, with Git 2.53.0.

| Command | The message afterwards |
| --- | --- |
| `git rebase --continue` | Every line beginning with `#` is gone. |
| `git -c core.commentChar=';' rebase --continue` | Complete, with Git's notes on the conflict added |
| `git -c commit.cleanup=verbatim rebase --continue` | Complete, with the notes and the whole editor template added |
| `git commit -q --cleanup=verbatim -C REBASE_HEAD`, then `git rebase --continue` | The same bytes as before |

### `git replay` is still experimental

It appeared in 2.44.0 as "a tool meant on the server side without working tree to
recreate a history", per the release notes. In 2.53.0 its usage line opens with
"(EXPERIMENTAL!)".
