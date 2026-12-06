# worktree-pool

The worktrees a clone keeps under git's common directory, the pool of permanent detached slots and the feature worktrees, the
logic of `klarch worktree`. What it does for a user is
`path@worktree-pool@README.md`; why it is shaped this way is `register@worktree-pool@design`.

**This crate depends on `git` alone among the workspace's crates, and asks git through it alone**: every question, every
worktree operation and the lease, an exclusive create of git's `locked` file, are functions of `path@git@src/worktree.rs` and
the modules beside it, never a `Command::new("git")` here, per `principle@an-operation-in-git-s-terms-is-the-library-s`.

**`MUTATE_RECORD` of `path@worktree-pool@src/lib.rs` spells the literal of `record_dir` in `path@mutate@src/harness.rs`**:
a rename at one site alone blinds the skip of a slot holding a mutation record.

**`path@worktree-pool@src/output.rs` is the fourth copy of the writer**, per
`design@knowledge-architect@a-copy-of-the-writer-per-crate`: every write to stdout goes through it, a warning goes to
stderr, and a closed stdout ends the command with exit 2, per `principle@exit-code-ladder`, which
`path@worktree-pool@tests/closed_stdout.rs` tests in a child process.

**Each verb's logic takes the time as an argument, and its public function reads the clock**, so a test ages a lease or a
take by the time it passes, never by waiting.
