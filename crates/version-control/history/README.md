# knowledge-architect-history

The commands behind `klarch history`, for someone who changes them. A user finds
them in the README of the package `knowledge-architect`, under "history". It is
internal, per `design@knowledge-architect@this-repository-s-consumer-interface`.

| Command | What it does | Start in |
| --- | --- | --- |
| `reword` | Replaces or edits the messages of commits | `path@history@src/reword.rs` |
| `move-commits` | Reorders commits, or moves the branch onto a new base | `path@history@src/move_commits.rs` |
| `squash-scattered` | Folds fixups, or gathers commits into one | `path@history@src/squash_scattered.rs` |
| `split-by-path` | Divides each commit that changes files of several groups | `path@history@src/split_by_path.rs` |
| `prune-dead-paths` | Removes the files that the branch adds and deletes again | `path@history@src/prune_dead_paths.rs` |
| `backups` | Lists the backups that rewrites leave, and drops them | `path@history@src/backups.rs` |
| `list-large-paths` | Lists the large files a branch adds | `path@history@src/large_paths.rs` |

The second and the third share `path@history@src/replay.rs`, which applies the commits
one by one, checks the result and brings the files along. `split-by-path` and `prune-dead-paths` share
`path@history@src/same_files.rs`, which writes other commits in place of some and leaves the files alone.

## Calling it

`run` takes the top of a work tree, a `Command`, the base that the project's manifest
declares and a `TreeFixer`, which writes a commit's generated files again.
Give none of the last two in a repository without a manifest. It prints as it
works.

| Result | Meaning |
| --- | --- |
| Exit code 0 | It did what was asked, a plan says that `--apply` would, or there was nothing to fold, to move, to split or to prune |
| Exit code 1 | A refusal, or a failure after a backup was made. The output says which. |
| An `Err` | It could not tell. No ref has moved. The caller prints it and exits 2. |

The API is at <https://docs.rs/knowledge-architect-history>. It needs Git 2.43, per
`design@version-control@git-floor`.

Why it is shaped this way is `register@history@design`.
