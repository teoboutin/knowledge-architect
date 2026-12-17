---
kind: design
---
# `binary.rs`, the tests of the `klarch` binary, is past one read

## Summary

`path@testing@tests/binary.rs` holds the tests that run the `klarch` binary as a caller runs it,
more than a session reads whole in one pass: a Read with no range refuses it. The size signal for a
split of `design@agent-skills@module-split-guidelines` holds, and one signal against. No work has
yet needed the split, so it is weighed again at the design or the planning of the next work that
changes the file's code, per `design@agent-skills@split-issue-reenters-at-planning`.

## Details

### What

- **Size.** A Read of the file with no range returned no content, with the message "File content
  (464.4KB) exceeds maximum allowed size (256KB)", measured on the branch that wrote
  `design@agent-skills@split-not-needed-is-an-issue`; `wc -l` gave 10979 lines then. It holds 268
  tests, counted by `grep -c '^#\[test\]' crates/testing/tests/binary.rs` on the same branch.
- **The signal against.** The tests share `klarch()`, the one build of the binary, and the sandbox
  helpers. These are in the support module `path@testing@tests/support/mod.rs`, which binary.rs and
  another test file include, so that sharing holds across files and does not by itself argue for
  one file; not established that the build stays one, since each file under `path@testing@tests/`
  is a test crate of its own.

The instances: the spec of the record search's saved workflow, added by the commit "[plans] The spec
of the record search's saved workflow, with the closing sections and the verdict order a passing
`worklist --verify` writes", decided no split in that work, and so did the work of the commit
"[review] A cause's text is compared whole for a claim of absence, and four issue entries the review
found stale or missing are repaired", which argues it.

A later instance: the commit "[model] A plan document's directory holds its transcripts and its
search files numbered, one per design discussion and per design audit" changed the file's code,
and its branch weighed the size signal against no signal against a split: that work, built before
its spec, took in correctness changes only, over taking in a split, which no goal ranks: the owner's
ranking. The weighing passes to the next work that changes the file's code after it.

A later instance: the commit "[testing] Each test over a mock owns its copy, and the scratch
directories that `testing` makes in the temporary directory go when its tests end" changed the
file's code, and its branch weighed a split in its design discussion and found that the work needs
none, which the commit "[clippy] A test or a tool that calls `std::env::temp_dir` fails the clippy
gate, which names the guard to hold instead" argues. The weighing passes to the next work that
changes the file's code after it.

A later instance: the work that had the gates run on Windows and macOS changed the file's code, the tests of line endings, the helpers that write a path into JSON, and the cases that a system lacks. It
weighed a split and made none, since nearly every edit replaces one call at one site and a move beside such
edits would hide them, which the commit "[model, check, query, create, xtask] A project-relative path is
printed with slashes on every system, by one function of the model" argues. The weighing passes to the next
work that changes the file's code after it.

A later instance: the commit "[testing] The binary's builder and the sandbox move into a support
module the test files share" moved `klarch()`, `Sandbox` and the helpers a new test file needed out
of the file into `path@testing@tests/support/mod.rs`, which both files include. Its branch weighed
the split by command at its slice's design audit, recorded in the commit "[plans] The design audit
of slice 1 of the per-crate changelogs: the glob findings in phase 2, the touched heads listed with
their verdicts, and four defaults for the owner", and made none: that work added no test of a
command to the file, and its new tests went in a file of their own. The weighing passes to the next
work that changes the file's code after it.

A later instance: the commit "[testing] The transcript tests of the binary move to a file of their
own" moved the tests of `transcript` out of the file into `path@testing@tests/transcript.rs`, as the
first step of the work that gave `transcript show` its options `--redact` and `--to`, which adds tests
of that command alone.
It weighed the split by command and took only that command's part of it, since the whole split reads
every other command's tests, which that work does not touch. The entry stays open for the other
commands, and the weighing passes to the next work that changes the file's code after it.

A later instance: step 4 of the spec of the permanent worktree slots, which added the command
`klarch worktree`, changed two lines of the file to name the new crate: the `cargo clean -p …` line
that `a_tree_holding_the_tool_at_another_path_than_the_binarys_is_refused` expects, and the list of
directories of `the_binary_names_the_checker_s_directories_and_counts_the_files_under_them`. It made
no split, since a move beside those two lines would hide them, and its tests of `klarch worktree` went in a file of their own,
`path@testing@tests/worktree.rs`. The weighing passes to the next work that changes the file's code
after it.

A later instance: slice 1 of `milestone@plans@history-commands`, which added the crate
`knowledge-architect-history` and the command `klarch history`, changed the same two lines of the
file to name the new crate. It made no split, for the same reason, and its tests of `klarch history`
went in a file of their own, `path@testing@tests/history.rs`. The weighing passes to the next work
that changes the file's code after it.

A later instance: the work that made a finding an enum of kinds, `design@knowledge-architect@a-finding-is-an-enum-of-kinds` moved the tests of the checker's commands, `check`, `commits`, `index` and `install-agent-skills`, out of the file into `path@testing@tests/check_outcome.rs` and its modules, where they assert on the outcome the library returns. The entry stays open for the tests left, those of the query commands among them: measured again after the move, the file holds 92 tests, counted by `grep -c '^#\[test\]' crates/testing/tests/binary.rs`, and a Read of all its 2799 lines, with no size override, was refused at 49400 tokens, both taken again after the repairs of that work's review before the merge, against a reader's limit of 25000. The weighing passes to the next work that changes the file's code after it.

Slice 6 of `milestone@plans@executable-methodology` extends the package and directory
lists in existing tests. Moving tests by command would obscure those changes and leave
these checks of the whole binary without a single command to group them under. Keep them
together. Put tests of the new commands in a separate suite. Weigh a split again at the
next change to this file's code.

### Why it matters

A review of a change to the tests of one command reads in parts a file it cannot read whole, which
`design@agent-skills@module-split-guidelines` names as the failure a split prevents.

### What would close it

A split of the file by command, planned and committed before a piece of work that adds tests of a
command to it, as `skill@knowledge-architect-planning@cutting-steps-and-slices` says of a split,
with the shared build and helpers in one support module; or that work's argued decision that no
split pays.

### Suspected mechanism

Each work that adds a test of a command appends it to the one file, and none weighed a split.

### Re-entry point

The design discussion or the planning of the next work that changes the code of
`path@testing@tests/binary.rs`, such as one that adds tests of a command to it.
