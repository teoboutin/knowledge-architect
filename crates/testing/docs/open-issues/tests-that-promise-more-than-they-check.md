---
kind: opportunity
---
# Some tests promise more than they check, and some check the same twice

Two readers of the comments in our tests noted these on 25 December 2026. They were found by reading, and nobody has met a failure from them.
Take them when you change the file anyway.

## Less than the name or the design says

- `path@testing@tests/binary/refusals.rs`: the test of a build from another checkout leaves out `changelog`, `transcript` and `mutate`, which
  `design@check@a-foreign-build-is-refused` says run. A new command is not noticed, and neither is a new verb in the lists of
  `path@testing@tests/worktree.rs`. Comparing with the commands that clap
  declares would notice it.
- In the same file, `a_manifest_without_the_key_refuses_every_command` tries a few commands.
- `path@testing@tests/extension_api.rs`: the test of reserved paths has no case for the handbook sources, the archived
  history and Git's own directory. Its comment says so.
- `path@testing@tests/checks_over_mocks.rs` shows several absences with `!contains`, against
  `design@knowledge-architect@cause-text-by-fragment-unless-absence`.

## Git started with the caller's variables

Several helpers that start Git in the tests do not remove `GIT_DIR` and its kin. Cargo's runner does it on Linux and macOS. On Windows, or without
that runner, tests started from a hook could write to the contributor's repository. `design@knowledge-architect@tests-apart-from-the-callers-git` says that Windows is not covered. One
helper for all of them would close this.

## Said twice

- In `path@testing@tests/check_outcome/commits_trees.rs`, `a_tree_that_stops_early_fails_and_its_message_is_not_judged` covers almost all of two
  others: the one of a blob that is not text, and the one of a last commit that stops early.
- `check_fix_over_a_stopped_tree_writes_nothing` and `check_fix_writes_no_generated_file_over_an_incomplete_model` differ in
  which required document is missing.
- Five files spell out the opening of a crate's changelog by hand.
