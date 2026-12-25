# Changelog of knowledge-architect-mutate

This file holds the entries of this crate only. The changelog of the whole project is CHANGELOG.md in its repository.

Categories, in order: Migration, New features, Workflow.

Versions with no category and no class: 0.1.0.

## Next release

## 0.14.0

- New features, minor: the line of a verdict ends with the names of up to three other files that Git tracks and whose content
  changed during the run, and the number of the rest, such as a `Cargo.lock` that the build rewrote after a mutation of `Cargo.toml`. They are
  not put back.
- New features, minor: `mutate run --replace` takes `--line`, the line on which the text starts, for a text
  that occurs more than once. The refusal of such a text, which already printed the lines, now names the option.
- New features, patch: `mutate run` recognises `cargo test` behind `timeout --signal KILL 60` or `env -u NAME`, as it did behind
  `timeout 60`. If the command then runs no test, for example because its name is misspelt, there is no verdict. Before, it said SURVIVED.

## 0.13.0

- Migration, major: the line of a verdict goes on with its evidence, as in
  `src/view.rs: caught, 1 of 14 tests failed: view::tests::loses_visibility`. A script that compared the
  whole line, or its end, now looks for `: caught, `, `: SURVIVED, ` or `: unmutatable here, `. There is a
  fourth form, `: no verdict, `, with exit code 1. The command under test writes to a pipe and no longer to the
  terminal, so Cargo shows no progress bar, and a command that wants a terminal fails.

- Migration, major: the command under test no longer receives `GIT_DIR`, `GIT_INDEX_FILE` and the other
  variables by which Git names a repository, as with the gates. If it needs one, set it within the command.

- New features, minor: a run no longer calls a mutation caught or surviving where it cannot
  know. It gives no verdict if a signal ended the command, or if the file did not hold the mutant any more when the command
  ended. `cargo test` or nextest that selects no test is refused before the mutation is applied.
  Look at the evidence beside each verdict. It names the failed tests, or shows the first error and the
  last line of the output, as with a full disk. It also says if the output was cut short because
  nobody read it, since a failed test may then be missing.

- New features, minor: Ctrl-C and SIGTERM put the file back. Before, the mutation stayed in it without
  a word. This also works while a pager or another reader of the output has stalled. `mutate restore`
  is still needed after SIGKILL or a closed terminal. It now also repairs a file that a full disk cut
  short while it was being restored.

- New features, minor: in a project below the top of its repository, the printed `git apply -R` takes out a mutation made with
  `--patch`. It could do nothing and succeed, so that the next printed step dropped the only copy of the original.
  It leaves the line endings of the file alone on Windows too.
  The command also works for `pkg/pkg/m.py` in a project `pkg`, where Git looked for another file.
  `--file ./src/view.rs` and a file with a space in its name now work with a patch.

- New features, minor: a refused `--replace` prints the lines on which the text occurs, and `--replace` and `--with`
  take a value that begins with a dash. Where another file of the same relative path could be meant, the run says which one it takes.

## 0.10.0

- New features, minor: the published crate `knowledge-architect-mutate`, the hand mutation: `run`
  applies one mutation the caller writes, runs a command against it and restores the file, over
  uncommitted work, and `restore` unwinds a run that was killed. A maintenance crate carries it as
  `cargo x mutate`.
