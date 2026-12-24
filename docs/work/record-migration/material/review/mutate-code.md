# Correctness review of commit 3efef1024 (crates/mutate), read and run at 20b86e54d

Questions given: can uncommitted work be lost or a mutant left unnoticed; can a verdict be wrong; are help, README,
changelog and oracles.md true and sufficient; would the tests notice realistic mistakes, and was a protecting test removed.

I started fresh. The harness copied some of the owner's messages into my context, including the statement of purpose.
Programs: debug `klarch` built in slot 27, copied to bin/. Trials are the repositories t1, c1, n1, d1 and o1 beside this file.

## Findings, most serious first

### 1. Defect: the printed recovery command can succeed and leave the mutant (n1)
Conditions: project below the top of the repository, `--patch` made by `git diff --relative`, and the file is edited during the run.
The tool prints `git apply -R ../.git/.../mutation.patch`, "keeping your edit". Run from the project root it exits 0, prints nothing and
changes nothing: Git takes paths under a `diff --git` header from the top of the repository and skips a path outside the current directory.
The next printed step, `restore --discard`, then deletes the only record. "once you have checked the mutation is gone" is the only guard.
The --replace form is safe: its patch has no `diff --git` line, and I checked that it reverses there.
`klarch mutate` is newly exposed, since its paths used to start at the top of the repository. `cargo x mutate` already used the project's root.
Also: with `--file ./src/x.rs` the printed command fails with "invalid path" (exit 128). That one is loud.

### 2. Defect: a failed restoring write cannot be repaired by `mutate restore`, and the message does not say so (d1)
`fs::write` truncates, then fails. Simulated with a file size limit set on the tool while the command ran (EFBIG, the same path as a
full disk or quota; I could not mount a small filesystem). The file kept 1000 of 47791 bytes. Output: "cannot restore f: File too large",
without the location of the original. With space back, `mutate restore` refuses: the file is neither mutant nor original. It blames an edit
and prints two `git apply -R` commands; the first failed when I ran it. The original is intact in the record, so nothing is lost, but the user must
copy it by hand. By reading only: when writing the MUTANT fails midway, run.rs 98-102 promises "`mutate restore` writes it back". The same comparison
would refuse. The design reports three cases of a full disk or quota. The truncation is older than this commit.

### 3. Defect, new here: a background process that keeps printing holds the run (t1)
command.rs line 120 waits for 1 s of silence, not 1 s after the command ended. `sh -c '(loop: echo tick; sleep 0.3) & exit 0'`: the command had
ended, yet the run was still going when I killed it after 8 s, with the mutant in the file. A test that leaves a logging server does this. By reading, the
parent commit used `.status()` and did not wait. The existing test uses a silent background process.

### 4. Defect, new here: output is queued in memory without a bound, and a blocked reader blocks Ctrl-C (t1, d1)
- Mutant printing in a loop (`yes`) and a slow reader: 5.1 GB resident after about 4 s.
- Under an address space limit of 4 GB with output to /dev/null, the tool aborted within its 8 s limit. The mutant stayed in the file. `mutate restore` recovered it.
- SIGTERM while the reader was stalled: 2 s later the mutant was still there. It was restored once the reader ended.
`yes` is an extreme printer. Tests whose output libtest captures do not reach this path. README says "A mutant can loop" and "also after Ctrl-C".

### 5. Defect: a legitimate `cargo test -q` is refused (c1)
Package with no unit test and one `harness = false` test that does check the code. `cargo test --tests` works. `cargo test -q --tests` is refused with
"the command runs no test", and under --no-baseline a survivor gets "no verdict, the command ran no test". `-q` suppresses Cargo's "Running" lines, so
`announced` is 0 and the guard for own harnesses (output.rs 115-120) does nothing. The unit test always supplies those lines. README's own example uses --quiet.

### 6. False help
`mutate run --help` says the path starts at "the top of the Git worktree for `klarch mutate`". This commit made it the project's root
(lib.rs 80-82). README, changelog and oracles.md are right, and oracles.md sends the reader to this help.

### 7. Smaller documentation gaps
- README: `--patch` "takes the output of `git diff`". Refused for a project below the top (needs --relative), a path with a space
  ("the patch names src/a"), diff.mnemonicPrefix, and `--file ./x`. The refusals are safe; the first is new for klarch.
- README recommends `timeout 60 cargo test`. That form, like `env X=1 cargo test`, is not recognised as cargo test, so a wrong name gives "SURVIVED, but the
  output shows that no test ran", not the refusal promised two bullets above.
- Design table: after Ctrl-C or SIGTERM, what to do: "Nothing". SIGTERM to the tool alone under a real `cargo test` with a looping mutant left the test
  binary at 90% of a CPU. README mentions leftovers only for a run that was killed.
- A file the command removes comes back with default permissions: 755 became 664. README says "exactly".

## Would the tests notice?
13 targeted mutations, run with the tool itself, each with a build probe. Selection: --lib, modes, harness and mutation tests.
- Caught (11): kill after the grace period, LINGER, own-harness guard, no-test refusal, edit during baseline, failing baseline, file put back meanwhile,
  repeated text, project root in mutation_root, symlink on restore, live owner.
- Survived, a gap: `take_while(|dir| dir.starts_with(&end))` removed from `mutation_root`, the function moved by hand. 580 tests of the packages
  knowledge-architect and knowledge-architect-testing pass without it. It keeps a repository nested in another project from mutating that project's files.
  The behaviour is correct today (o1).
- Survived, harmless: the interrupt check just before the mutant is written. The run would apply, stop and restore.
One further attempt on the failing baseline changed nothing by my mistake; I repeated it correctly and it was caught.
Missing tests: findings 1 to 5.
Removed tests: `a_non_unique_pattern_refuses...` and `a_red_baseline_refuses...` repeated others. Mutating both behaviours was caught.

## What withstood the trials
SIGTERM during the command, SIGINT with SIGTERM against a command that ignores both (restored, ended by the signal), two runs at once, restore during a live run,
read-only target, CRLF without final newline (same checksum), an edit during the run (kept), file moved away, doc tests (named), compile failure (shown), exit 124.
The mutate tests (95) and the cli mutation tests (3) pass.

## Not established
nextest is not installed; I only read that parser. No real full disk, no read-only record, no power loss, macOS or Windows. I did not judge the closed issues or the
rewritten design beyond the statements above. The parent commit was read, not run.
