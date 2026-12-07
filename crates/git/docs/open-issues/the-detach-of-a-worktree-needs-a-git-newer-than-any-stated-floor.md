---
kind: defect
---
# The detach of a worktree needs a git newer than 2.43.0, which no floor the project states names

## Summary

`detach_at` of `path@git@src/worktree.rs` runs `git checkout --quiet --detach --end-of-options
<commit>`. git 2.43.0 refuses that command line. The floors the project states are lower: the git
library's README names 2.38, 2.30, 2.31 and 2.40 for its other functions and none for the detach,
and the setup skill asks an installing project's machines for `git` 2.40 or newer. On a machine that
meets every stated floor, git 2.43.0 among them, every take of a slot of `cargo klarch worktree` fails, and so does the
test suite.

## Details

### What

Reproduced with git 2.43.0, in a new repository holding one empty commit:

```sh
git checkout --quiet --detach --end-of-options HEAD
# fatal: git checkout: --detach does not take a path argument '--end-of-options'   (exit 128)
```

- The doc comment of `detach_at` already says the release notes of git 2.43.1 report that
  `--end-of-options` failed before that version to make `checkout` read a value starting with `-` as
  a revision. Assumption, not measured: that 2.43.1 accepts the command line, and that 2.40 to 2.42
  refuse it as 2.43.0 does; only 2.43.0 was run. The same doc comment says that whether an older git
  refuses such a value is "an assumption no run has checked": the probe above shows 2.43.0 refuses
  the command line whatever the value, and the function's `# Errors` list names no such refusal. Neither `path@git@README.md`, section "What it needs and guarantees", nor the setup
  skill's ask, `skill@knowledge-architect-setup@asks-of-a-project`, names 2.43.1.
- `cargo x gates`, run with git 2.43.0 on a cloud container, failed the test gate with 47 failing
  tests in six targets: the library of `git`, `history`'s test `matches_rebase`, `mutate`'s test
  `modes`, `testing`'s test `worktree`, and the library and the test `closed_stdout` of
  `worktree-pool`. 44 of the 47 fail on the detach: two tests of the git library's worktree module
  on `detach_at` itself, and the rest on a take whose new slot is skipped with "git cannot detach
  it".
- Not established: the cause of the other three failures of that run, which name no detach. They
  are `a_write_of_a_symbolic_ref_never_reaches_its_target` of the git library's refs module, whose
  `create_ref` through a dangling symbolic ref was not refused; `the_replay_gives_what_a_scripted_rebase_with_the_same_todo_gives`
  of `history`, where `git rebase --abort` found no rebase in progress; and
  `a_refusal_before_the_write_leaves_no_record` of `mutate`, which exited 0 where it expected 2.
  The container ran as root, which can write a file whose mode refuses writing; whether git 2.43.0,
  root or something else causes each was not checked.

### Why it matters

`goal@every-target-project-can-adopt-it` asks that a project can adopt the tool from what it
states. A project whose machines meet the stated floor meets a refusal of every worktree take,
which the review skill's slots and the adversarial reviewers rely on, with no floor to upgrade to.
It makes false the statement of `design@git@merge-replay-needs-git-2-40` that the rest of the
library keeps the floor of `design@git@git-floor-for-commit-trees`.

### What would close it

Either the floor becomes the first git measured to accept the command line, for the detach, in the git library's README and in the setup
skill's ask, with a changelog entry and a refusal naming the floor before git runs, as the merge
replay does for 2.40; or `detach_at` takes a command line git 2.40 accepts, such as the commit's
object name resolved first and passed after `--detach` with no `--end-of-options`, with a test run on
that git. Either way the doc comment of `detach_at` states what the probe measured, and the cause of
each of the three other failures above is established, and fixed or recorded in an entry of the
Component that holds its test.
