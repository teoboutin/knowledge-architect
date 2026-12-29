# knowledge-architect-worktree-pool

The commands behind `klarch worktree`, for someone who changes them. A user
finds them in the README of the package `knowledge-architect`, under "worktree". It is
internal, per `design@knowledge-architect@this-repository-s-consumer-interface`.

One clone shares a pool of slots, which are checkouts that agents lease. A slot keeps
its build from one lease to the next, and nothing else. The pool also makes the
worktree in which a session works on its branch.

| Command | Start in |
| --- | --- |
| `take` | `path@worktree-pool@src/take.rs` |
| `release` | `path@worktree-pool@src/release.rs` |
| `list` | `path@worktree-pool@src/list.rs` |
| `prune` | `path@worktree-pool@src/prune.rs` |
| `feature` | `path@worktree-pool@src/feature.rs` |

`path@worktree-pool@src/pool.rs` knows where everything lies and
which slots belong to the pool. Each command is one function that takes the project's
root and its arguments, prints nothing except that it waits, and returns what it did. The module `render` prints
that and gives the exit code. An `Err` is a failure that the caller prints before it exits 2.

`feature_path` prints nothing. It gives the place of a branch's worktree, also when
the worktree has gone, and helps `transcript` find the sessions that worked there.

The API is at <https://docs.rs/knowledge-architect-worktree-pool>. It needs Git 2.43, per
`design@version-control@git-floor`.

Why it is shaped this way is `register@worktree-pool@design`.
