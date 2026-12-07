---
kind: todo
---
# Three cases of the merge replay have no test: a named move that changes the tree at HEAD, a swap of two commits with one subject, and the lines a plan prints

## Summary

Slice 2 of `milestone@plans@history-commands` built `move-commits` and `squash-scattered` on the
merge replay of `design@history@a-tree-changing-rewrite-replays-by-merge-tree`. Three cases that its
code handles have no test that would fail against a wrong implementation.

## Details

### What

- **A move of named commits whose merge changes the tree at HEAD.** The verification of
  `design@history@a-replay-is-verified-before-the-move` refuses it, exit 1, no ref moved. The test
  `the_replay_gives_what_a_scripted_rebase_with_the_same_todo_gives` of
  `path@history@tests/matches_rebase.rs` reaches that refusal with a gather alone, at the case
  `crossed` at the oldest; no test of a move reaches it.
- **A swap of two commits that carry one subject.** No test gives two commits of the range the same
  subject, swaps them, and checks that each keeps its own change and message.
- **The lines a plan prints.** The tests read the refusal lines and the exit codes; no test reads
  the `plan:`, `→` and `(moved here)` lines of `move-commits` and `squash-scattered`, which an
  agent reads to judge a plan before `--apply`.

### Why it matters

A change that breaks one of these cases passes the gates: a move that writes another tree at HEAD
would then be found only by the verification itself, a swap could exchange two messages, and a plan
could print another order than the one `--apply` writes, which `design@history@report-before-apply`
forbids.

### What would close it

A test for each case, each shown to discriminate by a recorded mutation: a move of named commits
whose merge changes the tree at HEAD, refused in the plan run and with `--apply`; a swap of two
commits with one subject, each commit's change and message checked after `--apply`; and the plan
lines of each command read against the order `--apply` writes.
