# Correctness review: command line and gates, revision 20b86e54d

Commits: 39d379f38, ea5aebd2a, 6e21ad12e, 69fdc02c9, 8b2090b4f, 540ef2f59. Linux only. Paths in the slot start at its root.
The questions were: does each command act on the right project, do embedding programs migrate, are help, README and changelog
true, can a gates run pass wrongly or name the wrong cause, and did removed tests protect something. crates/mutate itself was excluded.

## An accident of mine in the shared repository (undone)

My first trial script assumed `klarch init` had made a repository in the scratch directory. It had refused, because that
directory is ignored. The Git commands that followed ran against the principal repository, which my role forbids.

- They created branches `l` and `i` and two worktrees under third-code/t (reflog: 24 December, 11:27:27 and 11:27:28, "Created from HEAD").
- `git add -A` and `git commit` also ran in the principal checkout on main. Nothing was there to commit. main stayed at da1777de8.
  The index was rewritten with the same content and `.git/COMMIT_EDITMSG` was overwritten.
- `git submodule add` was refused. No configuration, `.gitmodules` or `.git/modules` appeared.

I checked that both branches were at main's commit and both worktrees clean, then removed them with `worktree remove` and `branch -d`,
without force. Later trials had a repository of their own, checked, with GIT_CEILING_DIRECTORIES set.

## Findings

### 1. Regression, demonstrated: the test report can drop most panic messages (8b2090b4f)

crates/gates/src/distill.rs, `distill_test`. Any line that starts with "Running " or "Doc-tests " after trimming is taken as Cargo's
name for a new binary, also inside the captured output of a failed test. That resets `reported`. The closing `failures:` list then
looks like the first one, and the drain keeps only the 20 lines before it.

Case (g/ct/tests/m_running.rs): 13 failing tests, one of which prints "Running migration 3" before it panics. On one real log
(cmp/cmp cmp/log):

| | panic messages shown |
| --- | --- |
| the log | 13 of 13 |
| the code before 8b2090b4f | 13 of 13 |
| 20b86e54d | 4 of 13 |

The panic of the test that printed the line was itself lost, and another test's panic appears under its name. The same file without that
line shows all 13. A test that prints the output of a nested `cargo test` would have the same shape. The verdict, the names of the failed tests and the log
stay right, and a marker says earlier lines are in the log. No test covers it.
How far the panics are cut depends on the order in which tests finish.

### 2. Demonstrated, small: texts that are false

- `mutate run --help` (crates/mutate/src/lib.rs, `--file`) says the path starts at "the top of the Git worktree for `klarch mutate`".
  It starts at the project's root. In a project below the top of a repository, `klarch mutate run --file f.txt` took q/f.txt.
  `mutate --help` and the changelog say it correctly. ea5aebd2a wrote the text and 3efef1024 changed the behaviour.
  The design subject `design@cli@a-manifest-above-the-work-tree-is-another-repository-s` also still says that `mutate` never looks for a project.
- crates/cli/README.md, "When there is nothing to show", lists `tripwires` with code 1. The command is gone, and gives 2.

### 3. Demonstrated, rare: GIT_INDEX_FILE switches the new refusal off inside a `.git` directory

crates/cli/src/cli/project.rs:76. The exception is meant for `worktree`, but applies to every command when the working directory has no work tree.
In `trial/.git` inside a project, `check --fix` refuses with 2. With GIT_INDEX_FILE=index it printed "fixed: wrote AGENTS.md" and wrote
to the outer project. I know of no ordinary hook that runs there with this variable. Removing the clause for all commands fails no
test I ran, so the exception itself is untested too.

### 4. Demonstrated: an unreadable outer manifest still stops an inner repository

The manifest is parsed before the work trees are compared. In a repository inside a project whose manifest this version cannot read,
`history` refuses and every other command I tried reports the outer TOML error instead of "another Git work tree". I met it with this
repository's own manifest. The README and changelog say `history` runs there. The design accepts the refusal because the manifest "may
well belong to this repository", but comparing work trees would tell.

## Tests

Ran with every mutation: gates and xtask for gates; cli, testing, check and model for the command line. The unmutated suites of gates, xtask,
cli and testing passed. 24 mutations, all built, 12 caught.

| Survivor | Meaning |
| --- | --- |
| `run_captured` always reports success | **A removed test protected this.** `captures_both_streams_and_the_exit_status` asserted `!done.success`. The gates use `capture`, so no whole-program run reaches this public function, although the commit says they cover it. |
| `cli::locate` without the work tree check | New behaviour the changelog promises to programs of a project. No test calls `locate`. |
| `say` panics on a closed stdout; a closed stdout stops the capture | The code is right (tried by hand). Matters more now that pipes are accepted. |
| Colour codes not stripped by `extract` | `plain` is tested alone, its use is not. The changelog promises it. |
| No slow test line; exit 1 where no log directory can be made; child without its working directory or with stdin inherited | Untested. I did not check whether they were tested before. |
| GIT_INDEX_FILE clause | See finding 3. |
| Paths not canonical; a project outside Git refused by the new check | Little or no visible difference on Linux. Not a gap I would act on. |

The other removals look sound. The unknown-argument test covers all commands. `klarch id` alone still exits 2. An added environment variable is
caught by two xtask tests. The empty list still passes, and prints `gates ok: 0 passed`.

## What withstood the trials

**Project location.** Right project and code from: the top, a subdirectory, `.git`, `.git/worktrees/x`, a linked worktree outside and inside the
project, a pool slot, a scratch directory, a symbolic link to the project, a project below the top. Refused as documented: submodule, inner repository, inner bare
repository. GIT_DIR and GIT_WORK_TREE pointing elsewhere changed nothing. Without Git, or without the git program, each command exits 2 with a clear cause.
I found nothing refused that people need, apart from finding 4.

**Embedding.** I took the v0.12.0 example, applied the three steps literally and added a command of its own. It compiles and works in a
project, linked worktree and inner repository, where `mine` refuses. The variant that keeps `init`, `locate` and `run` compiles too. I read the scaffold's
xtask-main.rs, and its test passes.

**Gates.** No failure passed: SIGKILL, SIGTERM, exit 3, a missing program, a gate printing "gates ok", a compile error, a closed, slow or
absent reader. A killed run prints no closing line. With 12 failing targets, plain and with CARGO_TERM_COLOR=always, the report
gave the cause of an abort, a stack overflow, a harness of its own, a doctest and the ordinary binaries I looked up (z0, z5, n_plain). An unwritable log is reported and does not change the verdict.

**Texts.** I ran the rows of the exit code table except `partition` with an empty register, whose anchor I did not get right.

## Not examined

Windows and macOS, a real GitHub Actions run, a sparse checkout, `--merge-ready` by hand (its tests pass), and `git` refusing a directory of another owner.

## Reproduce

env.sh, mut.py and mut.log, embed/, g/runner, g/ct, cmp/ and rep-*.txt are beside this file. The slot has no edits left.
