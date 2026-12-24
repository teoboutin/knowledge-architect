# What a passing `cargo x gates` establishes today

Question: when `cargo x gates` says that a tree passed, what has a contributor or CI really
established today? When could the verdict or the output mislead them?

Revision 767ec17aa, pool slot 10, Linux, 2026-12-24. cargo 1.98.0, git 2.53.0. "Seen" means I ran it.
Scripts beside this file: `lib.sh` (source it, then `g LABEL [flags]`), `consumer/` (the trial project),
`headers.py`, `mut.sh`, `one-pipe.patch`, `usage.py`, `hidden.py`, `reruns.py`. `slot-run.txt` is this
workspace's own run.

## Answer

Exit 0 means that each command of the project's list exited with success (and, with `--merge-ready`, that git
listed no change), once, on the files on disk, in this shell's environment. I found no way for output handling to
turn a failed gate into a pass. That promise holds. The verdict is wrong about something else: **what was judged**.
It is not a verdict on the commit, nor on the main branch as it is now, even with `--merge-ready`.

The report is weaker than the verdict. It can name the wrong test binary, drop the cause of a failure, and stop
halfway without a sign.

| Run | What exit 0 adds |
| --- | --- |
| `cargo x gates` | The files on disk pass, uncommitted, untracked and hidden edits included. A drifted `Cargo.lock` is rewritten and passes. |
| `cargo --locked x gates --merge-ready` | Also: no tracked or unignored change when `clean` ran, no hidden index mark at the top level, and HEAD contains the **local copy** of the base |
| CI, `check` job | The same on a fresh checkout with a freshly fetched main. That is where ignored files, leftovers and a stale base are caught. `--ci` itself adds nothing here (see below). |

## Defects, most consequential first

### 1. `--merge-ready` passes a commit that does not compile, when a needed file is ignored
Seen. `mod local;` committed, `src/local.rs` covered by `.gitignore`. All 8 gates `ok`, exit 0. A clone of the same
commit fails with E0583. The API doc says "no untracked file that no ignore rule covers", which is right.
crates/gates/README.md says "the tree holding only what HEAD holds", which is false. `git status --ignored`, or a build in a
fresh checkout, would show it. Only CI's checkout catches it today. A project without CI has nothing.

### 2. The report blames the wrong test binary
Seen. `run_captured` reads stdout and stderr through two pipes with two threads. Cargo writes `Running tests/b.rs`
to stderr, libtest writes `failures:` to stdout, so their order is a race. The log has the same disorder.

| Trial (12 test binaries) | Runs with a wrong or missing header |
| --- | --- |
| all 12 fail, no extra load | 15 of 25 |
| all 12 fail, CPU loaded | 17 of 25 |
| one fails | 5 of 100, each naming a binary that passed |
| one fails, plain `cargo test > file 2>&1` | 0 of 50 |

Cargo's closing list `N targets failed:` stays right. One pipe given to both streams (`std::io::pipe`) fixes it:
0 of 25 under load, all tests of gates and xtask pass, and it has neither of the two losses I retried from the design's list
against a shared file (`/dev/stdout` reopened, late output of a descendant). Patch: `one-pipe.patch`. Not tried on Windows.

### 3. The extract drops causes as soon as one other binary has a `failures:` block
Seen, each beside an ordinary failing test. The log has the lines, the report does not.

- Stack overflow: `thread 'overflows' has overflowed its stack` is gone. Only SIGABRT is left.
- A `harness = false` test: its own message (`FAILED golden comparison: tables/3.csv differs`) is gone.
- A failing test whose captured output has a line starting with `test result:`, such as one that runs cargo: the
  block ends there and **the panic message is lost**. Captured lines starting with `Running ` are dropped, and `Doc-tests ` lines can appear as headers.
- `CARGO_TERM_COLOR=always`, common in workflows: cargo's `error:` and `Running` lines are no longer
  recognised. A binary that aborted beside a failing one is **not mentioned at all** (4 lines in the log, 0 in the report).
  Progress lines also stay in the clippy extract.

The code comment says "Unrecognized output is shown, never hidden". That holds only without any `failures:` line.

### 4. A run that was cut short looks like a shorter passing run
Seen. TERM during the third gate leaves `one ok`, `two ok` and nothing else in the file. There is no list of gates to
come, no closing line, no commit. The running gate's log does not exist, so its output is lost, and its child keeps
running (it finished 13 s later). Only the exit code (143) tells. In the background, an agent often reads the file.

Related, all seen:
- Logs of an earlier run stay. After `--fail-fast` stopped at gate one, `target/gates/two.log` still held the old result.
- A run with an empty list prints nothing and exits 0. `no_gates_is_a_pass` protects this.
- If xtask does not build, or the outer `--locked` refuses, the exit code is cargo's 101. The README lists only 0, 1, 2.

### 5. The caller's environment decides some verdicts
Seen.
- `RUSTFLAGS="--cap-lints allow"` makes `clippy` pass a warning it otherwise denies. Only `RUSTC_BOOTSTRAP` is
  removed and only rustdoc's flags are pinned.
- `GIT_DIR` naming another repository makes `rebased` pass on an unrebased branch: it runs plain `git`, while `clean`
  goes through the git library, which drops the variable. A Git hook can set it.

### 6. Smaller
- A gate killed by a signal, or exiting without a word, shows `FAILED` and an empty extract. The exit status is
  discarded in `run_captured`, so "killed" and "exit 7" look the same (seen).
- A process left behind by a gate holds the run until it ends: `sleep 20 &` made a 20 s gate (seen).
- An unwritable log prints a warning, yet the report still points to it (seen with a gate named `x/y`). Two gates of
  one name share a log, and the passing one erased the failure's log (seen).
- A failing test that prints 200,000 lines gives a 9.7 MB report, with the panic at the end. A gate printing 1.5 GB
  used 4.4 GB of memory (seen).
- `fmt`'s extract holds colour codes even in a file. rustfmt does this when `TERM` is set (seen).
- `--full` prints a failing gate twice, live and as an extract (seen). In CI that is every failure.

## What passes silently by design of the plain tools
Seen green: a broken `#[ignore]` test, a test target behind `required-features` that cannot compile, a test that skips
because a tool is missing. The report gives no count of tests, ignored or skipped. A test that writes an unignored file into the tree passes `--merge-ready`,
since `clean` runs first. `rebased` passes against an unfetched base (seen: 0 before `git fetch`, 1 after); the README
does not say to fetch. The Git section of guide.md does.

What fails properly (seen): failing tests, an aborting test, a missing cargo target (all of fmt, clippy, doc, test), an unknown
`--test`, an uninstalled cross target, warnings, a missing program (`could not run`, exit 1), a missing base branch.
A "panicking gate" exists only as a command that exits 101: a project cannot add Rust code as a gate.

Submodules under `clean` (seen): edited file or other commit fails, also with `ignore = all`. Untracked file, hidden edit and a
submodule that is not checked out pass.

## Output routes (seen)

| Route | Result |
| --- | --- |
| `\| tail` | refused, exit 2 |
| `> >(tail)` | refused, exit 2 |
| `> file; tail file` | accepted, and the command's exit code is tail's: 0 after a failure |
| pseudo-terminal piped on | accepted |
| stdout closed, or `/dev/full` | the run's exit code is kept, the report is lost |
| `GITHUB_ACTIONS=true` with a pipe | accepted |

Claude Code gives the Bash tool a regular file as stdout, so the refusal does not disturb it (seen).

## How agents use it
Claude Code transcripts of this project, main and subagent files, found by pattern (so counts are approximate; Codex not counted).
457 runs, nearly all `> file 2>&1; echo $?; tail -N file`.

- Flags typed: `--merge-ready` 43 (all with the outer `--locked`), its predecessor `--require-rebased` 106,
  `--fail-fast` 2, `--full` 1. So CI is the user of `--full` and `--fail-fast`.
- Of 59 foreground runs with a printed failing exit code, **36 showed no `FAILED` verdict line to the agent**. Verdict
  lines come first and extracts last, so `tail` shows the end of the last extract. In 15 of those the very next call read the
  report or a log.
- 17 commands grep for words such as `PASS` that the report never prints. In 16 runs the gates passed while the harness
  showed the filter's failure as the command's.
- Reruns just to see more are rare: at most 6 of the 36 were followed by a run with no edit visible, and I could not
  establish why. The logs do their job. The cost is the extra read.

A closing summary (failed gates, gates not run, commit, clean or not) would address this and defect 4.

## Local, CI and `--merge-ready`
One list serves all. CI's command differs by flags, checked by `tools/xtask/tests/workflows.rs`. Windows runs without
`--merge-ready` and blocks nothing.

- **`--ci` has no reader here.** No test outside the gates' own reads `KNOWLEDGE_ARCHITECT_CI`. I found
  none in the three nearby consumers either. It was added for a test that parsed saved workflows with node, which is gone.
- **The tool's `--locked` adds almost nothing.** With the outer one, a drift stops cargo before xtask (exit 101). Without
  it, cargo has already rewritten the lock when the tool's flag applies: every cargo gate passed and `clean` failed on `Cargo.lock`.
  That answers the open question. The one case left is a lock that changes during the run.
- This revision itself is red: `check` reports 169 findings, those I read being design subjects without internal headings. The other seven gates
  pass (1808 tests, 5 min 15 s on a loaded machine).

I did not query GitHub, so I have no count of branches that passed locally and failed in CI.

## Tests
Mutations against `cargo test -p knowledge-architect-gates -p xtask` (`mut.sh`):

| Mutation | Result |
| --- | --- |
| **a gate that could not start no longer fails the run** | **survived** |
| fail-fast ignores a gate that could not start | survived |
| `--full` streams nothing live | survived |
| the slow-tests line never printed | survived |
| a closed stdout panics; a failed live write stops the capture | both survived |
| children inherit stdin | survived |
| log empty or cut in half; extracts dropped | caught |

The first is the one that matters: with cargo missing, the run would print six "could not run" lines and exit 0.
Also untested: the order of the two streams, a killed run, and the losses in defect 3.

Tests I would not miss: the two on the padding of a verdict line (cosmetic, one added when another test was split);
`no_gates_is_a_pass` (protects the wrong answer); `the_entry_is_relative_and_forced`, which repeats two config values.

Code without a caller in this workspace: `process::run_captured`, `Spec` and `announce` as public API. xtask uses `complain`,
`say` and `project_root`.

## Parts and what would be lost without them

| Part | Users | Without it |
| --- | --- | --- |
| list, logs, exit code | agents, CI, consumers | the one shared verdict |
| `rebased`, `clean` | merge procedure, CI | locally, forgotten files. On CI's fresh checkout `clean` can hardly fail. |
| test extract | agents | 1,811 passing lines to read, but see defects 2 and 3 |
| pipe refusal | agents | `\| tail` would hide the exit code. `; tail` still does. |
| `cross_clippy` | this workspace | Windows compile errors would wait for CI |
| slow-tests line | nobody seen acting on it in what I read | little |
| `--ci` | nobody | nothing today |

## Open issues

| Issue | Today |
| --- | --- |
| edit behind a mark inside a submodule | Reproduced. Small beside ignored files; one statement of `clean`'s limits could hold both. |
| no end-to-end test under `--full` | Holds, the mutation survived. A test closes it. |
| no pipe refused outside Unix | Holds by reading. Not run. |
| three tests start `sh` and `true` | Reproduced with only git on the path: 3 fail. Low value. |
| cache run runs every test | Holds by reading. It is a feature request. |
| distillers beside the list | Holds, but it is about file layout. The defects above matter more. |
| fake program busy | Not seen in the full run or about a dozen runs of the suite. The tests now link a built program. Looks closable. |
| tool's `--locked` beside cargo's | Answered above. |
| head on the tip alone | About how a design argues. Drop it with the rewrite; keep the fact that commits before the tip are unbuilt. |
| merge predicate, release checks, lost line continuation | Not about the verdict. Still no command or gate for them. |

## Current design subjects (opened last)

**False today**
- `the-clean-gate` and `merge-checks-behind-one-flag`: "the tree holds only what HEAD holds", and other gates' verdict "is the commit's only when the
  tree is clean" read as a guarantee. Ignored files break it. The subject mentions ignored files but not this consequence.
- `streams-through-two-pipes`: "Two pipes have none of the three losses" is true, but order is presented as a small gain
  of the rival. It never considers one shared pipe, nor that the test extract depends on order.
- `distill-over-full-logs`: "always written". Not for a killed gate run, nor when the write fails.
- `gates-scrub-rustc-bootstrap`: presents that variable as the false green to exclude. `RUSTFLAGS` gives another.
- tools/xtask/README.md: scripts "can trust the code without reading anything". True of the gates, not of the commit.
- `a-project-holds-its-gate-list`: "a project writes no gate logic", then lists an exception for one consumer.

**Describes nothing that exists**
- `ci-flag-for-ci-only-requirements`: "every later requirement CI holds" has no instance.
- "The nearest rival" passages, such as a script run by `sh -c`, one flag per check, or one failure code for refusal
  and failure. I found no sign in the subjects that anyone proposed them; the history report can settle that.

**Questions left open for a contributor**
- What may I conclude from green, locally and in CI? What can still fail after it?
- Which environment and configuration can change a verdict?
- When must I read the log instead of the report?
- How do I tell a finished run from a cut one, and a fresh log from an old one?
- What must a new distiller do with output it does not recognise?

**Worth keeping**: the verdict never comes from output, every gate runs, the rustdoc flags table, the cross-clippy
measurements, the cost of waiting for a descendant.

## Limits
Linux only. No Windows, macOS or real Actions run. The trial's checker was a stub, so `check` and `commits` were not exercised
there. The trial project built into the slot's target directory. The first build went to its own `target/`, since removed.
