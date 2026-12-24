# How this workspace builds and tests today

Question. How does this workspace build and test today, what does each arrangement give a contributor, and what
does it cost? Also: are three tests of the checker worth keeping (the version bump with 64-bit numbers, the
symlinked Cargo.toml, the assembled path as a register index)?

Read and tried at 767ec17aa, on Linux 7.0, 32 threads, cargo 1.98.0, git 2.53.0, on 24 December 2026. The current
subjects in docs/design/build-and-tests.md were opened after sections 1 to 6 were established, except that
the comments of the code cite them throughout. The timing method was corrected after reading them (section 4).

## 1. Defects, most consequential first

### D1. The test suite writes into the contributor's own repository when Git has set `GIT_DIR`

Git sets `GIT_DIR` for the commands it starts in a *linked* worktree, which is where all work here happens.
Observed with 2.53.0 (script in envtrial/):

| Started by | Principal checkout | Linked worktree |
| --- | --- | --- |
| `git rebase -x <cmd>` | nothing | `GIT_DIR` |
| `git bisect run <cmd>` | nothing | `GIT_DIR` |
| pre-commit hook | `GIT_INDEX_FILE` | `GIT_DIR` and `GIT_INDEX_FILE` |
| pre-push hook | nothing | `GIT_DIR` |

So `git rebase -x 'cargo test' main`, an ordinary way to check each commit of a branch, runs the suite with
`GIT_DIR` naming the contributor's worktree.

- **Whole suite**, `GIT_DIR` and `GIT_INDEX_FILE` pointed at a throwaway repository: 605 tests failed, and the
  repository's `main` gained commits such as "The project is created" and "A subject line". Its staged file was gone
  from the index, fixture files were staged in its place, a branch `linked` was added, and its
  `user.name` became `fixture`. Log: log/hook-env.log.
- **One test binary** (`check_outcome`) under a real `git rebase -x` in a linked worktree of a throwaway clone: the
  worktree's index was filled with fixture files, and `user.name = fixture` was written to the configuration that every
  worktree of the clone shares. Later commits of every session there would carry that name. The branch itself had not moved. Log: log/rebase-x.log.

Part of the tests guard against it and say why ("a suite run from a commit hook inherits them, and would otherwise
write into the outer repository"). 16 test files remove the variables. About 40 of the 59 places that start
`git` do not do so within the call, counted by script; the shared fixture `History` of
crates/testing/tests/support/fixtures.rs is one of the unguarded ones, a few lines below a guarded helper in the same file.
The project met the same failure in `mutate` in November (`design@git@one-tested-way-to-use-git`), which
left the real repository with `core.bare = true`. `issue@git@tools-run-git-past-the-wrapper` counts the
tests that start Git themselves but does not say that they can do this.
`cargo x gates` does not remove the variables either: crates/gates/src/process.rs removes `RUSTC_BOOTSTRAP` alone.

One place would be better than 40: for instance the gates remove the variables, and the fixtures refuse to start while `GIT_DIR` is set.
I tried no repair.

### D2. `remove_worktree` deletes untracked work for a user with `status.showUntrackedFiles=no`

crates/version-control/git/src/worktree.rs:355. Its doc promises that Git refuses a worktree "that holds an untracked
file no ignore rule covers". With that setting in the user's configuration, Git does not look, and the worktree goes with
the file. Reproduce: a global configuration with `status.showUntrackedFiles = no`, then the tests
`a_worktree_holding_an_untracked_unignored_file_is_not_removed` and
`an_undo_whose_removal_is_refused_keeps_the_branch`: both fail, the first because the file is deleted (log/cfg2.log).
Today the only shipped caller is the roll-back of a worktree whose creation failed, so little can be lost. The function is
public, and the library's own status calls pass `--untracked-files=all`, so this one is an oversight.
`-c status.showUntrackedFiles=all` on that call would do; not tried.

### D3. Windows code that protects files outside the pool has no test on Windows

`unredirected` in crates/version-control/worktree-pool/src/pool.rs:315 has a branch of its own for Windows, for reparse
points. The tests of a redirected directory (`redirected_scratch_is_not_used`,
`redirected_slot_state_blocks_release_before_unlocking`, `redirected_recovery_and_cache_paths_cannot_delete_external_content`)
are all `#[cfg(unix)]`, make their link with `std::os::unix::fs::symlink` and give no reason. The clippy gate compiles that
branch; nothing runs it. Not established: whether it works. I have no Windows machine.

### D4. The suite depends on the contributor's Git configuration

| Global setting | Tests that fail | Why |
| --- | ---: | --- |
| `commit.gpgsign = true`, with a gpg that refuses | 162 | Fixtures commit without turning signing off. With a working key that asks nothing, all pass (tried with a throwaway SSH key). It bites when the agent is locked or needs a touch |
| `rebase.updateRefs = true` | 2 | The test's own `git rebase`, used as the reference answer, moves other branches |
| `merge.conflictStyle = zdiff3` | 1 | `a_commit_whose_model_is_incomplete_stops_the_rewrite`: `move-commits` still refuses, for another stated reason. A lead for `history`: its answer depends on this common setting. I did not trace why |
| `status.showUntrackedFiles = no` | 2 | D2 |
| `core.autocrlf = true`, `init.defaultBranch = trunk` | 0 | |
| No configuration at all | 0 | |

Nothing tells a contributor. CI has no such settings and never sees it.
A run with `LC_ALL=fr_FR.UTF-8` passed, but this machine has neither that locale nor Git's French texts, so it shows nothing.

### D5. A temporary directory inside a project breaks 60 tests

`TMPDIR=<a pool scratch directory> cargo test --workspace` fails 60 tests, most with "Cargo.toml exists", since the pool puts a
Cargo.toml in each scratch and `init` refuses to nest. The comment on `Sandbox` in crates/testing/tests/support/mod.rs says the
directory must be outside every worktree; the failures do not, and the guide does not. An agent told to keep its files in scratch can meet this.

### Small ones

- The message for `[changelog] assembled` says "which another generated file takes" of a register index that nothing generates any more (section 5).
- A comment in crates/testing/tests/extension_api.rs, near line 963, places pool slots under `.git/klarch/`. They are under `.knowledge-architect/worktrees/`.

## 2. What each arrangement is for, and what would be lost

| Arrangement | What a contributor gets | What it costs | Without it |
| --- | --- | --- | --- |
| Pinned toolchain (rust-toolchain.toml) | fmt and clippy judge alike here and in CI | A download, and one more toolchain on disk | Today nothing would change: stable 1.99.1 passes fmt and `clippy -D warnings` on this tree. The value is at the next release that adds a lint |
| `* text=auto eol=lf` | A clone on Windows has the bytes the tests compare | One line and a test file | With it emptied in a clone under `autocrlf=true`, 7 tests fail beside the 2 of line_endings.rs (log/crlf.log) |
| Lint table shared by every crate | `unsafe` forbidden, `eprintln!` refused, documentation asked of public items | 179 `# Errors` and 34 `# Panics` sections, crate docs on each test file, a few `#[expect]` | An undocumented `pub fn` returning `Result` in `gates` is refused twice by clippy (tried) |
| `disallowed-methods` for `std::env::temp_dir` | A test that would leave its directory is stopped | One exception, in `transcript` | Tried: clippy names the site and the replacement |
| `KNOWLEDGE_ARCHITECT_CHECKOUT` | A shared target directory never runs another checkout's build | One line in 24 files, a test of 120 lines, and a rebuild of our crates at each switch | Shown below: silently the wrong program |
| Dependencies at opt-level 1 | A slightly cheaper suite | A longer first build | Section 4 |
| `tempfile` guards | A run that ends, failed or not, leaves nothing | One dependency for tests | Tried: a run with a failing scaffold test left both directories empty |
| Tests of symbolic links on every system | Windows link behaviour is tried in CI | Six copies of a two-function helper. A Windows developer without the right to make links gets panics | See 3 |

**The tie to the checkout, tried** (tied.sh). Two clones that differ in two printed strings share a target directory, with sources
older than the builds.

| | Build in A | Then in B | Then in A |
| --- | --- | --- | --- |
| As it is | A's text | 11 crates rebuilt, 13 s, B's text | 11 crates, 21 s, A's text |
| Without the `[env]` table | A's text | **nothing rebuilt, 0.2 s, A's text** | nothing rebuilt, A's text |

`klarch check` in B then refuses the foreign binary with a clear message (exit 2). That second guard covers `klarch` alone. The
maintenance tool and the test programs have none, so there the tie is the only protection.
In `xtask`'s checkout.rs, `the_compiled_value_is_this_checkouts_root` and `every_workspace_target_reads_the_variable…` protect it.
`the_entry_is_relative_and_forced` compares a configuration line with itself. It is the only thing that notices a lost `force`, whose
effect no run of the suite can show.

**What a killed run leaves** (kill.py, kill2.py).

| Killed | In the temporary directory | In target/tmp | Still running |
| --- | --- | --- | --- |
| Ctrl-C (SIGINT to the group) during binary.rs | 32 directories, 39 MB, one per test thread | nothing | nothing |
| SIGKILL to the scaffold test alone, after 8 s | 1 directory, 1 MB | 1 directory, **223 MB** | Its cargo and compilers, 6 processes, for a while |

On this machine /tmp held a few dozen `klarch-` directories, some of them in use, and 54 named `.tmpXXXXXX`, whose owner nobody can tell. One
slot of another agent held 182 MB in target/tmp, perhaps in use. Nothing reports or removes them.
Unnamed ones cannot be told from anyone else's: nine calls in our tests use `tempfile::tempdir()` or `TempDir::new()`, with no prefix
(five in `transcript`, one each in `query`, `cli`, `worktree-pool` and `xtask`).

## 3. Rules nothing enforces, and enforcement nobody needs

- **A test left out on a system must say why.** 31 whole tests are left out somewhere, 23 of them with no reference to the rule, and one of these is a whole file
  (crates/cli/tests/mutation.rs) not counted in the 31. Five of the 23 use `unix::fs::symlink` where the portable helper exists. Others need a Git hook, which Git for Windows
  can run: a test in binary.rs already runs one there. `issue@knowledge-architect@a-test-left-out-on-a-system-is-held-by-review-alone` speaks of one
  such test. It understates the case and stays worth keeping. The rule has not held by review.
- **The copies of the link helper must agree.** Nothing compares them. They agree today but for visibility. `transcript` and `git` have shortened forms.
  Two short functions, unlikely to change; I would not add a check.
- **Every crate takes the lint table.** Tried: `[lints]` removed from `gates` with an undocumented `pub fn` added, and
  `cargo clippy --workspace -- -D warnings` says nothing about that crate. A new crate that forgets the two lines loses the ban on `unsafe` and on `eprintln!` with no sign. The tie to the
  checkout has such a test and this has none. It would take a few lines beside it.
- **The `klarch-` prefix.** Nine calls lack it, as above.
- **Documentation lints on the maintenance tool.** They fire on a `pub fn` of `xtask`, a program nobody links. Harmless, and cheaper than a second table: Cargo refuses a crate that takes the shared table and adds to it (tried).

### How do tests compare messages?

By fragment, mostly: about 1360 `contains` and 250 `starts_with` or `ends_with`, of 1774 tests, about 425 of them negated. Values are compared whole with
`assert_eq!`, 3581 times. No test compares an operating system's error text with a real failure: the two places that spell "No such file or directory" build it themselves.
The library reads one English message of Git, and sets `LC_ALL=C` for it. A negated fragment passes when the wording changes. I did not judge the 425 one by one.

### What may a user wrongly assume?

- That a green Linux run covers Windows. A merge does not wait for Windows, and 31 tests and several cases inside others do not run there.
- That we support a given Rust. No crate declares `rust-version`, and README.md says only "Rust". The published crates are tried with 1.98.0 alone. Someone with an older
  Rust gets a compile error in place of Cargo's message.
- That a project made by `init` gets what we have. It gets the tie and the optimised dependencies. It does not get a pinned toolchain, `.gitattributes`, the lint
  table or the refusal of `temp_dir`.

## 4. Build and test times

The machine was never quiet. Other agents kept the load between 37 and 74 on 32 threads, and waiting up to seven minutes for a gap found
none. So wall times mislead by up to a factor of two between rounds of the same setting. Processor time (user plus system) varies by about 5 to 15% and is the better
figure. Settings were interleaved, each with a clone and a target directory of its own, `CARGO_BUILD_JOBS=4`, no sccache. "Edit" adds a
statement inside a function of crates/knowledge/model/src/resolver.rs. Medians, with the range.

| Setting | | Clean build of the tests | Build after an edit | Suite |
| --- | --- | --- | --- | --- |
| Dependencies at 1, ours at 0 (**today**) | wall | 65 s (64 to 80) | 8 s (7 to 12) | 68 s (50 to 104) |
| | processor | 239 s (232 to 253) | 34 s (33 to 37) | 339 s (311 to 355) |
| Everything at 0 | wall | 34 s (28 to 44) | 9 s (6 to 14) | 74 s (55 to 104) |
| | processor | 132 s (118 to 156) | 33 s (31 to 34) | 378 s (345 to 405) |
| Everything at 1 | wall | 139 s (132 to 156) | 20 s (15 to 24) | 47 s (39 to 62) |
| | processor | 477 s (465 to 501) | 73 s (63 to 77) | 294 s (267 to 299) |
| Dependencies at 2, one run | wall | 61 s | 6 s | 49 s |
| | processor | 237 s | 36 s | 317 s |

Clean builds: 3 runs. Edits and suites: 5 runs. Every run passed.

- **Optimised dependencies save little.** The suite takes about 10% less processor time, less in each of the 5 rounds (4 to 67 s). In wall time the noise hides
  it: shorter in 3 rounds, longer in 2. The first build takes about 107 s more of processor time and 30 s more on the wall, so it pays back after about three iterations. A fresh clone or a new slot
  pays it once.
- **Our own crates at 1 give the shorter iteration, edit and suite together, in each of the 5 rounds** (median 67 s against 77 s), for the same processor time and twice the clean build.
  This agrees with the measurement on a quieter machine in the message of dff8505d3 (30.0 s against 33.5 s), which also has the reason for staying at 0: the build of the tests in CI went
  from about 30 s to 120 s on Linux. I did not measure CI.
- **Dependencies at 2** did no worse in the single run. One run settles nothing, and the page says it was rejected on a measurement.
- **The larger lever is one test.** scaffold.rs takes about 21 s of the suite whatever the setting, since it builds a project in release from nothing. It is alone in its binary, so nothing
  runs beside it. The next slowest binaries take 4 to 5 s.
- The code states a limit of 60 s for that test on the owner's workstation. It holds.

**A trap in measuring this.** The tests build `klarch` through a Cargo of their own. A `--config` flag on the outer command does not reach it, so the inner build recompiles
everything in the middle of the suite. My first attempt did that and showed binary.rs at 62 s against 5 s, a difference that does not exist. The setting has to be in Cargo.toml or the environment. The
current page says so, and it is right.

## 5. The three doubted tests

### The version bump with 64-bit numbers: remove

`a_release_after_the_largest_number_is_a_finding`, crates/knowledge/check/src/check/changelog/bump.rs. Added on 27 November (3d016e5cb) with the
change that stopped a number of 18446744073709551615 from panicking. No report of a real one; a review derived it. Two other tests cover its
two halves: `a_bump_past_the_largest_number_gives_no_version` in `model` and the empty list in `a_bump_names_what_its_class_admits_and_who_carries_it`. Its own comment says
the words are the other test's. I tried three mutations.

| Mutation | Caught by this test | Caught by another |
| --- | --- | --- |
| `checked_add` wraps round | yes | yes, in `model` |
| The sentence for an empty list dropped | no | yes, in `finding.rs` |
| The check skips an empty list of versions | yes | no |

The third is a mistake nobody has a reason to make, and its victim would need a version number near 2^64.

Keep `checked_add`, which costs nothing. The special sentence for an empty list could go too.

### The symlinked Cargo.toml: remove, with a reservation

`a_symlinked_cargo_toml_is_read_alike_in_the_working_tree_and_the_index`. Added on 27 November (172d51495) after a review compared two code paths. No project was named.
It is the only test that notices the wrong list being passed in `commit_tree` (tried over `check`, `model` and `testing`). What the user would then see is one extra finding from `check --staged`, for a crate manifest that is a link
*and* is named in `skip-files`. In the correct state both commands treat that crate as having no changelog, which is hardly what such a project wants either.
The owner is inclined to refuse every symbolic link (`issue@check@a-linked-manifest-splits-the-readers`), which would make the case impossible.
The reservation: the promise behind it, that `check` and `check --staged` agree, matters. This case is a poor guard of it.

### The assembled path that is a register index: remove, with its check

`an_assembled_path_a_register_index_takes_is_refused`. Added on 27 November (d994556f6), when `index` wrote a listing at that path and both writers fought over one file. That was a real loop. Nothing writes those listings now.
With the check disabled (`let taken = false`), only this test fails, and `check` still refuses the configuration by itself: "sits at the reserved path of the issue register's retired index" (log/probe2.log).
For the paths that are still generated, docs/principles.md, docs/assumptions.md and AGENTS.md, `generate` refuses to overwrite and changes nothing, `check` fails, and for the first two it adds "another generator claims" the path (log/probe1.log).
The other half of the same condition, a file that an extension generates, can still happen and has no test, as the commit says. Before removing the check, see whether the general refusal covers that half. I did not try it.

## 6. Open issues of the area

| Issue | Today | Keep? |
| --- | --- | --- |
| a-test-left-out-on-a-system-is-held-by-review-alone | Reproduces, 23 times | Yes, with the count. Much of its text is about one repaired test |
| a-directory-a-test-holds-may-stay-on-windows | Not tried, no Windows. On Linux nothing stays | Yes. One listing in a CI job would settle it |
| a-cargo-run-rebuilds-or-replaces-a-binary-by-the-system | Not tried, no Windows or macOS | Doubtful. Two readings of source, no one has met either in the time since |
| the-windows-ci-job-is-spent-in-two-test-binaries | Not measured again. On Linux scaffold.rs takes a third of the suite's time here | Yes. The lever is scaffold.rs, which builds a project in release from nothing at each run |
| the-platforms-run-starts-only-once-the-review-is-done | Not examined, it belongs to CI | |

## 7. The current page, read last

### False today

- `scratch-removed-by-a-guard`: "Four test files make one" under the build directory. extension_api.rs is a fifth.
- `nothing-sweeps-a-killed-run`: a test directory without the prefix "reopens the decision". There are nine such calls.
- `platform-skips`: each mark names its reason and the subject. 23 do not. "Five kinds are admitted" leaves out what most of the others need, a Git hook and a carriage return in a name.
- `symlink-helper-home`: it lists six packages with a helper for the three systems. `model` and `worktree-pool` make links on Unix alone, in tests of what a user meets, and are not mentioned.
- `workspace-crates-at-opt-level-0`: "the choice is given on the owner's word" beside "the session ranked". Whether the owner ranked it is for the history report.
- `dev-deps-opt-level`: "the iteration is shorter" is stated without a size. I could confirm about 10% of processor time, and nothing on the wall.

### Describes nothing that exists, or argues from nothing

- `line-endings-of-this-repository` argues against `* -text` for a file added later with CRLF. No tracked file needs carriage returns.
- `tempfile-for-tests-alone` is about one place in `mutate`. The check it gives still prints nothing (tried), but that no user meets a harm from an extra small dependency is not discussed.
- The long comparison with mod-tempdir, testdir and a lock file. The useful part is one sentence: a killed run leaves its directories, and cleaning them is by hand.
- `no-skip-where-links-are-refused` weighs two readings of a rule about tools that a machine lacks. The fact a reader needs is that a Windows developer must have the right to make links, and that is said nowhere they would look.

### Questions of a contributor it leaves open

- May I run the suite from `git rebase -x`, `git bisect run` or a hook? Today, no (D1).
- Which settings of my own Git break it (D4), and where may `TMPDIR` be (D5)?
- How do I clean up after a killed run, and is it safe while others work? Where does the 200 MB sit?
- What do I need on Windows to run the tests?
- Which Rust do our published crates promise?
- How long should a build and a test run take, so that I notice when something is wrong?
- A new crate: which lines must it have (lint table, the `option_env!` line), and what checks them?

### What holds

The tie to the checkout and its account, the pinned toolchain, the shared lint table with Cargo's refusal, the effect of `.gitattributes`, that a completed or failed run leaves nothing, and that `tempfile` stays out of the two libraries. I tried each.

## 8. Not established

- Anything on Windows or macOS. I read the tests and the comments. I made no request to GitHub, since the brief keeps everything on this machine.
- Times on a quiet machine. See section 4.
- Whether tests pass with Git in another language, or as root.
- Whether the 425 negated fragments still test something.
- I ran few mutations: the five of section 5, the removal of `[lints]`, of the `[env]` table and of `.gitattributes`, an undocumented function and a call of `temp_dir`.

## Scripts and logs

measure.sh, queue.sh and summary.py (times), tied.sh (two checkouts), kill.py and kill2.py (killed runs), logs under log/, raw figures in times.txt
(label, round, step, wall, user, system, load before, load after, exit code). times-round1-loaded.txt and times-with-config-flag-invalid.txt are the first attempt, not to be used (section 4).
