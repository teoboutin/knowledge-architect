---
kind: observation
---
# A test of `worktree-pool` failed once at random, and we do not know which or why

On 26 December 2026 the `test` gate failed once, in the unit tests of `worktree-pool`, on a branch that changed no code there. The session ran the gates again before it read
target/gates/test.log, which each run replaces. Nothing kept a copy then, so we do not know which test it was. The same tests then passed 131 times alone and the gates five times.

We suspect one of two causes. On 29 December 2026 the test of two racing takes in the same crate failed at the 0.15.0 tag, because Git can fail to read its list of
worktrees while another process changes it. That may have been it on the 26th too. It should not come back, since our commands wait for one another, per `design@worktree-pool@one-command-at-a-time`. If nothing fails here for some months, close this issue.

The other cause is one that we have met elsewhere. Linux refuses to run a file that a process holds open for writing, with “Text file busy”. The test closes the file it
wrote, but a child that another thread started in the same instant can still hold it. `path@xtask@tests/gates_bin.rs` failed on that and now links its program and never writes it.
`checkout_hook` in `path@worktree-pool@src/test_support.rs` writes a Git hook and Git runs it, and tests in other crates do the same with hooks and with a stand-in for `git` or `gpg`.

## Leads

- When it fails again, look for “Text file busy” in the copy that the report names in target/gates/failed/. It would settle the cause.
- Let a child process write the file, such as `sh` that reads it from its standard input. Then no other child can inherit it. A link does not serve here, since the
  content differs from test to test.
