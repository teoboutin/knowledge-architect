# worktree-pool

What it does for a user is
`path@worktree-pool@README.md`; why it is shaped this way is `register@worktree-pool@design`.

Before writing to stdout or stderr, read the module comment of `path@worktree-pool@src/output.rs`.

**Each verb's logic takes the time as an argument, and its public function reads the clock**, so a test ages a lease or a
take by the time it passes, never by waiting.
