# Can a contributor believe the mutation tool today?

Checkout: slot 12, commit 767ec17aa, left clean. Linux, rustc 1.98.0, git 2.53.0. Debug builds of
`klarch` and `xtask` from that commit, in `bin/`. Everything marked "seen" was run here.
cargo-mutants is not installed, so it was not compared. Nothing was tried on macOS or Windows.

Question given: when `cargo klarch mutate` or `cargo x mutate` reports caught or survived, can the
contributor believe it? Is the file always given back?

## Answer

- **The verdict means only "the command exited nonzero" or "zero".** It is right when the command
  ran the intended tests, on code that contains the change, and failed for the intended reason.
  The tool checks none of these three. It checks that the file on disk held the mutant just before
  the build probe or the command, and (by default) that the command passed before.
- **The file is not always given back.** A run that ends normally gives it back exactly, or refuses
  and says so. Ctrl-C, SIGTERM or SIGKILL once the mutation is applied leaves the mutant in the
  file, with no message. `mutate restore` then gave back the exact content in all six such cases
  tried. Uncommitted work was never lost in any trial.

## Defects, most consequential first

1. **A verdict is printed when the tool knows the mutant was gone at the end.** If something puts the
   original back during the run (an editor saving a stale buffer, a formatter, `git checkout`), the
   run prints "f already held its pre-image; nothing to restore", then `SURVIVED` (or `caught`),
   exit 0. No issue covers it. Repro, `files.sh`, "editor puts the original back":
   `mutate run --file f --replace SITE --with MUT -- sh -c 'git show HEAD:f > f; grep -q SITE f'`.
   When the file was changed to a third content, the verdict is printed too, but with exit 1 and a
   long warning. Cause: `unwind` in `src/run.rs` returns true for `AlreadyRestored`, and the caller
   prints the verdict whatever it returns.
2. **A filter that matches no test reads SURVIVED**, exit 0 (seen, `verdicts.sh` 1). So does testing
   another package (10), and `sh -c 'cargo test | tail'`, where the output shows the failure and the
   verdict still says SURVIVED (17).
3. **Any failure reads as caught, with or without `--build`**: a full disk, a `timeout`, a
   command killed by a signal (`issues.sh`). With `--build` the verdict is the bare word `caught`,
   which sounds stronger than it is. A probe that builds less than the command does not separate
   anything: `--build 'cargo build'` with a mutant that breaks only the test code reads a bare
   `caught` (`verdicts.sh` 4). A doc example that no longer compiles also reads `caught` even with
   `cargo test --no-run`, which does not build doc tests (5).
4. **Ctrl-C leaves the mutant in the file and says nothing** (`stop.py`). A later `git commit -a`
   commits it (seen). Only the next `mutate` run in that worktree reveals it. The README and
   `restore --help` speak of a "killed" run; neither says that Ctrl-C is one.
5. **Ctrl-C during the baseline leaves a claim that blocks the next run**, although the file was never
   touched. The refusal advises `restore`, which exits 1 and advises `--discard`. Three commands
   to clear nothing.
6. **A mutant that never reaches the build reads SURVIVED.** With a build script that prints
   `rerun-if-changed=build.rs` and reads another file, mutating that file reads SURVIVED; after
   `cargo clean -p` the same change fails the test (18 and its control). By hand it is the same
   trap, but `src/lib.rs` says the harness "establish[es] that the mutation reached the code that ran".
   It establishes that it reached the file.
7. **A mutant that loops never ends**: there is no time limit. Under an outer `timeout`, the tool dies
   and the file stays mutated. With `-- timeout 60 cargo test ...` the file is restored and the
   verdict is `caught`.
8. **In a nested project the two commands choose different files.** `klarch` resolves `--file` and
   runs the command from the Git root; `cargo x` from the directory holding knowledge-architect.toml.
   From a nested project, `klarch ... --file f` mutated the outer `f`, silently, when both exist
   (`files.sh`). `Cargo.toml`, `README.md` and `src/lib.rs` are such names. The help of both says
   "relative to the project's root". Neither uses the current directory, and `--patch` follows the
   same root, so a path completed by the shell in a subdirectory fails or names another file.
9. **`GIT_DIR` moves the record.** With it naming another repository, the record went there (seen).
   By the code, a killed run would then not be found by a plain `restore`. Rare. The function `git_in` drops these variables,
   `record_dir` does not.

## What works

| Tried | Result |
| --- | --- |
| Ordinary caught and survived, library, doc test, build script, `include_str!` data | right |
| Workspace member, path from the root | right |
| Non-building mutant or panicking build script, with `cargo test --no-run` as probe | `unmutatable here` |
| Same with no probe | `caught`, with the warning that it cannot tell |
| Test already failing | refused, exit 2. With `--no-baseline`, everything reads caught |
| Command that cannot start | no verdict, exit 1 (2 at the baseline) |
| Edit saved during the baseline | kept, run refused |
| Edit saved during the mutated run | kept, record kept, reverse command printed |
| Two runs at once | second refused; `restore` and `--discard` refused while the first lives |
| Reader closes the pipe | file restored |
| Windows line endings | kept exactly. A multi-line `--replace` or a patch with Unix endings is refused |
| Not UTF-8, read-only | refused, nothing changed |
| File permissions | kept. A mode change in a patch is silently dropped |

Stopping, by stage (`stop.py`, each with Ctrl-C to the group, SIGTERM and SIGKILL to the tool):

| Stage | File | Next run | `restore` |
| --- | --- | --- | --- |
| Build probe or command on the original | intact | refused | exit 1, needs `--discard` |
| Build probe or command on the mutant | mutant | refused | exit 0, exact content back |

SIGTERM and SIGKILL to the tool alone left its command running every time; Ctrl-C did not.

Patches accepted: `git diff` with `a/` and `b/`. Refused: `diff -u f g` and `git diff --no-index`
(the other name is taken for another file), `--no-prefix`, mnemonic prefixes (`i/f`), a hunk without
context, and `--file ./f` with a patch naming `f`. All refuse before writing.

## Compared with doing it by hand

- `git checkout f` afterwards loses uncommitted work. The tool does not.
- Copying with `cp -p` and moving back restores the old time, and `cargo run` then still ran the
  mutant over the good source (seen, `hand.sh`). The tool writes a new time, so Cargo rebuilds.
- `sed` can match nothing or several places. The tool refuses both.
- Neither tells whether the right test ran or why it failed.
- Same in both: the built binary stays the mutant's until the next build (seen).

So the tool earns its place through the exact edit, the baseline, the restore and the recovery.

## Who uses it

- Command line only: `klarch` (`crates/cli/src/cli/dispatch.rs`), xtask, and the xtask that `init`
  writes. CI and the gates do not run it. `references/oracles.md`, `methods/implement.md` and
  `roles/correctness.md` send people to it. `oracles.md` already says to check which test ran.
- Transcripts of this project's Claude Code sessions, 24 November to 24 December (`use.py`; Codex and other
  projects not counted; output cut by the harness is missed, and quoted output may be included):
  about 1,830 verdicts in 802 calls: 1,334 caught, 494 survived. Peak 360 on 7 December,
  14 since 17 December.
- 1,408 of the 1,452 calls that name `mutate run` (sessions other than today's investigation) used `cargo x`, 2 `klarch`. About seven in ten used `--build`,
  one in sixteen `--no-baseline`, one in eleven `--patch`.
- Six in ten matched a loop, a shell function or several runs in one call. As many piped
  the output through a filter. In 494 of the 802 calls the agent's
  output held a verdict and no line about any test, so it could not have noticed defects 2 or 3 there.
  Some wrote full logs to a file, which this count cannot see.
- `restore`: of the real uses I read, one was a planned trial and the others checks that found no record. I found
  no loss of work. The refusal most often met was "the pattern occurs N times" (36 calls).
- The owner values it as a standalone tool, and has also said agents "had gotten the habit of
  overusing mutate for everything".

## The 16 issues

| Issue | Today | Worth |
| --- | --- | --- |
| a-filter-that-matches-no-test-reads-as-survived | reproduced | **Most important.** |
| an-environment-failure-reads-as-caught | reproduced | **Important**, same remedy: show the end of the output, or the counts, beside the verdict |
| the-mutation-run-s-false-verdicts-on-one-branch | a grouping | Drop: the two above belong together, the reused pid does not |
| a-list-of-mutations-runs-as-a-loop-of-the-session | reproduced by use | **Keep.** Its "second real use" has long happened |
| a-repeated-text-cannot-be-replaced-at-one-of-its-occurrences | reproduced | Keep: 36 calls met it, not the "single instance" it gives |
| a-mutation-of-a-manifest-leaves-the-lock-file-rewritten | reproduced; its unmeasured mechanism is confirmed, and `--locked` does read as caught | Keep; naming other changed files at the end would do |
| target-specific-mutation-precautions | proposal | Merge what is left into the previous one. The owner asked whether `.cargo/config.toml` ever needs mutating |
| the-target-directory-holds-the-last-mutant-s-build-after-a-run | reproduced | One sentence in the README closes it |
| a-mutation-of-several-files | reproduced | Keep, low. 3 calls met the refusal |
| a-mutation-that-creates-a-file-cannot-be-applied | reproduced, with its missing line number, also when last lines are removed (it had left that open) | Low |
| a-patch-line-that-removes-or-adds-a-line-opening-with-two-signs... | reproduced | Low; refuses safely |
| a-patch-that-makes-the-target-a-symlink... | reproduced | Very low: nobody writes this by accident |
| a-reused-pid-reads-as-a-live-run | reproduced by writing a pid; a zombie reproduced for real | Low. A container whose first process does not reap could keep it so (inferred) |
| a-run-s-liveness-is-read-wrongly-outside-linux | not tried | Keep while those platforms count |
| the-hand-mutation-fails-in-several-ways-on-windows | only its CRLF part tried on Linux: reproduced | Keep |
| a-test-of-refused-modes-fails-when-run-as-root | not tried | Not judged |

New, with no issue: defects 1, 4, 5, 6, 7, 8 and 9 above.

## Tests and code

81 tests pass in under a second. 14 mutations of the crate's own code (`self.sh`, `self2.sh`):

- Caught: overwriting a concurrent edit, a claim that is not exclusive, an edit saved during the baseline,
  exit code after a refused restore, the live owner check, an incomplete record. Two more are caught only by
  `crates/cli/tests/mutation.rs`: the working directory and the root comparison.
- **Survived the crate's own suite** (only those last two were also tried against the CLI and xtask tests):
  - Putting the old timestamp back after the restore. This is the silent failure the design warns of
    first, and no test here holds it.
  - Panicking on a closed pipe, which would leave the file mutated.
  - Clearing the record after a failed write (two forms). My attempt to reach this with a file size
    limit was stopped earlier, by the record's own write, so it is hard to reach.
  - Dropping the read-back check. It can only fail if something writes in the same instant.
- No test covers defect 1, a signal other than SIGKILL, or a kill during the baseline.
- `plan_replace`, `single_hunk_diff`, `restore_verdict`, `target_is_mutable`, `Record`, `Recorded` and
  `PlanError` are public and only tests use them outside the crate. `Recorded::patch` is read by tests alone.
- Eight tests round-trip the printed reverse patch. `git merge-file f <record>/mutant <record>/pre-image`
  gave the same result as the better of the two printed commands at all six edit positions tried,
  with no patch to generate. On an adjacent edit it leaves conflict markers, where `git apply` leaves the file alone.

## The current design subjects, opened last

False or misleading today:

- *how-a-run-restores*: "prints the mutation's patch". It prints commands that name the patch file.
- *hard-kill-leaves-the-command*: speaks of SIGKILL alone. SIGTERM does the same, and no subject says that
  Ctrl-C leaves the file mutated, or why nothing handles it.
- *one-command-owns-the-interval*: "the tool asserts both ends". It compares at the end, then ignores the
  answer for the verdict (defect 1).
- *baseline-runs-by-default* and *build-probe*: "a verdict tells two causes apart from a catch". True only if the probe
  builds everything the command builds (defect 3).
- *mutation-command*: waits for "a second real use" of lists. See the loops above. Its account of
  cargo-mutants, "by default replacing a function's body", is incomplete as I remember it: it also swaps operators.
  Not checked here.
- `src/harness.rs`, comment of `record_dir`: says the pool's `take` and `prune` skip a slot with a record. The pool's
  own documentation (`worktree-pool/src/lib.rs`) and *discard-is-the-callers-word* say such records are disposable in a released slot.
- `src/lib.rs`: "the mutation reached the code that ran" (defect 6).

The line-ending, record location and one-file subjects match what I saw. I found no subject describing something that does not
exist.

Questions left open for a contributor: what must I check before I believe a verdict? What happens on Ctrl-C?
What if the mutant loops? Which root applies, and why do the two commands differ? Which probe matches which
command, doc tests included? When is the tool not worth using?

## Not established

macOS, Windows, running as root, power loss (nothing is flushed to disk), cargo-mutants. Whether any past false verdict
entered a commit message: I did not trace verdicts to commits.

## Files here

`env.sh`, `lib.sh`, `setup.sh` (trial workspace), `verdicts.sh`, `files.sh`, `issues.sh`, `stop.py`, `hand.sh`, `self.sh`,
`self2.sh`, `use.py`, `look.py`; output in `logs/`. The scripts recreate their trial directories under `trial/`.
