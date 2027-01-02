---
kind: defect
---
# A project in a directory whose name is not UTF-8 cannot use some commands

On Linux a project can lie below the top of its repository, in a directory such as `p\xff`. `worktree_prefix` of
`path@git@src/repository.rs` then returns an error, though a path should stay as Git's bytes, per `design@git@a-path-is-bytes`. macOS refuses to create
such a directory.

In a trial on 25 December 2026, `check` and `commits` worked there. `history move-commits` and `squash-scattered` with `--apply`, and
`worktree take`, `list` and `feature`, exited 2 with "invalid utf-8 sequence". By the code, the gate `clean` and the migration of registers fail too.

## Leads

Return the prefix as bytes and adapt the callers. Some already turn it back into bytes. The test
`a_worktree_prefix_is_the_path_from_the_top` expects the error today and makes such a directory on Linux alone, per
`design@knowledge-architect@platform-skips`.
