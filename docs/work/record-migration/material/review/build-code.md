# Correctness review of df1df700d..b9a02f4ea, plus 361983a9b, 335b4e5e8, 334f78293

Slot 4 at b9a02f4ea. The questions were the five of the assignment: the Cargo runner, the narrower
refusal of a foreign build, init/new-component, the gates' report with remove_worktree and retired
homes, and whether the merge lost anything. The owner's sentence "Yes leave out and open an issue" was
copied into my context. I did not have the conversation that produced the work.

## Findings

### 1. The narrowed refusal has no effect in this repository (defect, reproduced)
Case: the klarch built in one worktree of a clone, run in the clone's principal checkout. `check`,
`commits`, `model`, `generate`, `setup`, `migration`, `new-component`, `move-commits` and
`squash-scattered` refuse with "built from another checkout", as intended. `show`, `id`, `issues`,
`anchors`, `partition`, `changelog`, `transcript`, `worktree list`, `history backups` and
`history list-large-paths` also exit 2:

    error: "self" is only valid where the checker is built from this tree

Cause: dispatch.rs calls `refuse_another_version` for every command after the narrowed check, and
knowledge-architect.toml:20 has `checker-version = "self"`. Of the commands the design table
(design@check@a-foreign-build-is-refused) lists as "Runs", `mutate` alone returns before that check
(read in the code; I ran only its --help). The test in
crates/testing/tests/binary.rs passes because its sandbox pins no "self".
Who: contributors and agents here who use another checkout's binary to read. The design gives an agent
doing so on purpose as the reason for the change. The message is also less helpful than the old one,
since it advises changing the manifest or tracking a Cargo.toml.
Not a data risk. Projects with a normal pin that contain a linked crate do get the new behaviour.

### 2. `init` can declare a personal feature branch as `base` (reproduced; consequence read, not run)
Case: `git clone -b feature/x <repo>`, then `init --docs-only`. There is no local `main`, so the
manifest gets `base = "feature/x"`, although origin/HEAD names origin/main. `integration_branch` in
create/command.rs looks at local branches only. The rust_project gates then use `feature/x..HEAD` and
`merge-base --is-ancestor feature/x HEAD`, which hold trivially on that branch.
A closing note tells the user to check, which limits this.
Related: on a branch such as `fix#1` without main, `base` becomes `main`, which does not exist, and
no note is printed, since the note depends on `base != "main"`. Reproduced; rare.

### 3. A killed Rust `init` cannot be repeated and gives wrong advice (reproduced with SIGKILL)
Case: kill `init` while it writes .gitignore. Nothing has been printed, since the log comes at the end.
No manifest exists. Running `init` again refuses because Cargo.toml exists, and recommends
`--docs-only`, which is not what the user wanted. They have to find and delete the files themselves.
The window is short. No file of the user's is lost. With --docs-only the second run says that an
interrupted run can have left the files, which is right.

### 4. The runner takes a program for a test below a directory named `deps` (reproduced, rare)
Case: checkout at .../deps/repo, `cargo run` from a subdirectory. Cargo then passes an absolute path,
which matches `*/deps/*`, and the program loses GIT_INDEX_FILE. `klarch check --staged` would read the
wrong index. From the checkout's top Cargo passes a relative path and it works, and Git starts
pre-commit there. An absolute target directory below `deps` would have the same effect (not tried).

## What held

Runner
- Arguments with spaces, empty, `*` and `$x`; exit code 37; abort; checkout path with a space;
  examples; doctests (/tmp/rustdoctest.../rust_out matches); target directory of another name.
  The script ends in `exec`, and `ps` showed the program with no shell around it. I did not deliver a
  signal to a running program: that trial's kill missed its target.
- Nested checkouts: the inner configuration wins with its own script. An inner checkout without a
  runner uses the outer script. If an outer configuration names a missing script, an inner checkout
  without its own runner cannot start anything; no commit has that state.
- Real pre-commit hook in a linked worktree of a throwaway clone, `cargo klarch check --staged`:
  a partial commit with a broken citation was refused, and a clean partial commit passed while a broken
  file was staged.
- `git rebase -x 'cargo test ...'` in that worktree over testing, git, worktree-pool, mutate,
  cli and history, with signing on, showUntrackedFiles=no and a foreign hooksPath: no failure.
  Shared configuration, refs and status were unchanged.

init and new-component
- New Rust project, unborn `master`, own AGENTS.md, .gitignore, README.md and docs/goals.md.
- Nine write failures injected with strace (handbook pages, .gitignore, AGENTS.md, a document, the
  manifest, on open, write and rename). After following the printed advice every run completed and
  no text of the user was lost.

Gates' report
- Real cargo output with a printed fake report, a fake "Running" line, a should_panic that did not
  panic, an Err result, a stack overflow, 50 direct lines and a doctest: all present. With
  --nocapture one panic was lost, when another test printed "test result: ok." afterwards. That is
  contrived, and I did not check that any gate uses that flag.

remove_worktree: read, and its test sets showUntrackedFiles=no.

Retired homes: a live `rejected/` passes; one with an identifier is reported once, other findings are
still shown and `generate` works; `register@proj@rejected` says that it retired. A live page titled
"Tripwires at the border" is reported, as the design says.

Merge: every line added by each commit from 904585cd4 on was looked up in the tip, docs/plans
excepted. The only lines missing were replaced on purpose by 335b4e5e8 (README sentence on closed
output) and 71feed0cf (the refusal in dispatch). 334f78293's files are identical at the tip.
Three tests were deleted by 5b153361e, which says so in its message.

Full suite in the slot: no failed test. `cargo klarch check` passes.

## Not examined
Windows and macOS; `cargo x gates` as a whole; building a new Rust project (needs the published
crates); failures injected into new-component; moved lines within a file in the merge comparison;
docs/plans; the prose of the design subjects beyond those cited.
