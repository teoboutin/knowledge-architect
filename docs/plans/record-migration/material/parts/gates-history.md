# History of the gates command and of this workspace's maintenance tool

Question: what problems led to one command that runs a project's checks (`cargo x gates`, crates/gates) and to
tools/xtask, and what went wrong before and since?

Read at 767ec17aa (slot 9), on 24 December 2026. "thaum" is the owner's other repository, ~/dev/thaum, where the tool
was born. "KA" is this one. Short SHAs belong to the repository named beside them.

## 1. What matters most

1. **The tool comes from thaum, 30 August 2026** (thaum 93de310e, the spec). Agents ran four commands by hand and
   filtered the output by hand. The filters hid needed lines and a pipe lost the exit code. The first repair did not
   stop it: on 6 September a session still piped the tool, "missed a failing fmt gate under it, and committed"
   (thaum ba880377).
2. **The owner's own reasons are different and mostly absent from the record.** Three statements (section 2) give the
   purpose better than any subject does: people must be able to find how to launch every test suite; one place
   decides what blocks a merge, on every machine; and other projects can use it without klarch.
3. **The pipe refusal does not do what its subject suggests.** `cargo x gates | tail -1 && next` still runs `next` in a
   shell without `pipefail`: the refusal exits 2 inside the pipeline and `tail` exits 0. Reproduced today. The same
   finding killed the identical refusal in the checker on 29 September (KA f6407ff44). Nobody carried it back to the
   gates. What protects sessions is `pipefail` in the harness settings (thaum 5f2ecb41, KA 8ca8d6b1f).
4. **Under Codex the refusal hits a run nobody piped.** Codex hands its commands a pipe as stdout. A plain
   `cargo x gates --merge-ready` was refused twice for this reason (section 4.3). No issue or subject says so.
5. **`--ci` has had no reader since 17 December.** Its one consumer, the test that parsed saved workflows with node, was
   deleted (KA 25ec38900). CI and the scaffold still pass the flag. The scaffold gives it to every new project.
6. **Several arguments in the subjects are an agent's anticipation, never an incident**: section 6 lists them.

## 2. The owner's words on what these tools are for

Found in transcripts, so exact. `codex` is session 01a27ad6-b575-76d1-a4c6-9d7154ca0a42.

- On whether to support gates independently (Q21, codex L27742, 17 December):
  > gates: I mean it is fairly convenient, I see no reason anyone would work differently. In particular in a project
  > developed by agents, if tests get all over the place, it can become hard for me to fing exactly how to launch all
  > test suites. I've faced that in other projects, such as python tooling for triocfd: only the agents knew how to
  > launch the test suite with all the correct requirements. And the same can happen in any large project, agents or not.
- On the port to Windows (1e82b811 L209, 25 November), answering whether other systems should block:
  > The point is more that the project itself can at least build on windows, in particular the gates library, because the
  > point of the gates library is to unify everything that must block a merge, to end up with as little deviations
  > possible between dev environment, CI, and various platforms.
  >
  > The goal being that a consumer project can keep building on windows (to deliver its product, not for development
  > purposes) even when depending on knowledge-architect, and use its gates command to test itself there too, without
  > having to duplicate the logic that decides what to run there.
- On why gates and mutate stay out of `klarch` (Q3, c2ce8874 L1033, 27 November):
  > For gates and mutate to not be included in klarch binary, my main argument for that would be that it makes sense for a
  > project to use any of these two tools without using klarch itself. I believe they are quite useful on their own, and in
  > principle the dependence goes only one way, the installed workflow needs them. Though maybe gates itself does require
  > the klarch checks right now in any case...
  >
  > klarch being kept free of calls to build/test commands is more of a correctness/reliability choice IMO, because having
  > it build something seems prone to failure to me. Though this may not be a very strong argument. gates and mutate have
  > been subject of similar issues too after all.
- On publishing it (2 October, quoted in docs/plans/v0-1-extraction.md section 3.10, at KA 84799cf44):
  > I'd be inclined to publish the gates task logic as a reusable crate. Right now, thaum and knowledge-architect will
  > already be sharing most of that
- On the maintenance tool (q1022, codex L81653, 21 December), answering whether one principle should cover worthwhile
  mechanical operations:
  > A local task related to the project that agents have to routinely perform should be automated. The xtask component we
  > ask is the intended destination of such tasks.
- On who runs the gates (codex L32216, 18 December):
  > reviewers are not supposed to be the ones checking something mechanical like that. [...] The implementer should be able
  > to perform such a level of verification itself, just by running the gates before asking for review.
- A uniform procedure (codex L75729, 21 December): otherwise "I have to redefine the procedures of how to use git, how to
  run the gates and how to merge, how to work in a worktree so that the checkout can be shared by multiple sessions, etc."

Limits and doubts the owner expressed:
- "The default rust gates are not mandatory at all actually iirc." (Q57, codex L28608.)
- The `klarch` argument "may not be a very strong argument" (above). Asked on 27 November whether the doubt about the
  criterion of the exception was settled, the owner chose "Doubt stays" (D21, c2ce8874 L3491).
- On the `commits` gate (codex L75076): "TBH this is a check that makes little sense to enforce overall, especially onto
  ourselves, where it is often more problematic than truly useful. In any case this gate has the defect that it does not
  show the same behavior once on main than on the brannch."

## 3. Time line

| Date | Where | What happened |
| --- | --- | --- |
| before 30 Aug | thaum | CLAUDE.md "Verify mechanically" listed four commands. CI restated them as steps, with `--locked` on the tests alone. |
| 30 Aug | thaum 93de310e to cc61c999 | Spec, `cargo x gates` (and `cargo x timings`), reviewed the same day |
| 6 Sep | thaum ba880377 | Pipe refused, after the missed fmt failure |
| 27 Sep | thaum 8f90847a, 31177359, f4ccae28 | CI runs the tool itself. `--locked`, `--require-rebased`, Actions groups and errors |
| 29 Sep | KA f6407ff44 | Checker's pipe refusal built, shown useless and abandoned |
| 1 Oct | KA 831519e8b | Copied to KA with `gates` alone. `timings` and `bench` dropped |
| 2 Oct | KA 55b23baba, 84799cf44 | Runner published as a library. xtask keeps the list |
| 7 Oct | thaum 3edff07d, a4b98fe6 | `--merge-ready` and the clean gate. thaum merges locally because CI is slow and metered |
| 20/24 Oct | thaum 5f2ecb41, KA 8ca8d6b1f | `pipefail` in the harness settings |
| 11 Nov | KA 374ca6ae8, 96dfd6672, a4543abf1 | A refusal exits 2. `--ci` |
| 16 Nov | KA 41972e224, 3ab8bb943, 100e8eeea | `doc` gate, repaired the same day by its review |
| 25 Nov | KA 241355195, 7d5838d3a, e3067ca60 | Windows and macOS, release alias, cross clippy |
| 2 Dec | KA 0e9896659, 7eaeb1489 | Linux alone blocks a merge. Other systems drop the rebase check |
| 7 Dec | KA c64b2fdda | `--no-fail-fast` in the test gate |
| 12 Dec | KA bd5336ea9 to 74918ef88 | `--merge-ready` and `clean` in the library |
| 21 Dec | KA eef159e29 | This repository drops the `commits` gate |
| 24 Dec | KA da1777de8 | macOS leaves pull requests |

thaum still runs its own copy (thaum 2f6dc691, issue gates-not-run-by-the-gates-library). So the sharing that motivated the
library has not happened between the two projects it was drawn from. ventus and rootpoint do use the library.

## 4. Behaviour by behaviour

### 4.1 One gate list, held by the project

- **Problem.** thaum kept two lists, tool and CI. The spec's own premortem feared "gate-list drift" and guarded it with a
  tripwire. I found no case where drift caused a wrong merge. The lists did differ on purpose by one `--locked`.
- **What ended the second list** was the September redesign (thaum 31177359). Its spec attributes the criterion one-gate-list to "the
  owner". The owner's 25 November statement confirms the intent in their own words.
- **Later test.** On 25 November the owner first asked not to run every gate on Windows, then after thinking about it:
  "I'm actually considering retracting my earlier ask of bypassing gates on other platforms CI" (1e82b811 L209).
- **Recommended list.** Proposed by the agent, approved in the batch of section 3.10. The owner approved the document build with
  "I'm in favor of A too" (16 November, transcript at KA ee2e34274).
- **Removing a gate** was used for real: `commits` here, on 21 December. 220 of 246 commits failed today's rules
  (codex L98302). Answer to Q1332, "I favor yes", Q1333 (check each commit when written) "yes I favour this", Q1334
  (no rebuild of each commit's checker) "agreed". The library default was left alone. For consumers the owner recommends "to not care about the commits gate
  during the branch and squash before merge" (c751a0e2 L5751).

### 4.2 Why a library, and not a `klarch` command

- Alternatives considered on 2 October: a `klarch gates` with a list in TOML, a separate binary with a file, no code
  shipped. The first lost because it "would make the document checker a build runner" and "a list in TOML cannot carry
  a distiller". The second reason was withdrawn on 9 October (KA 55c8dce27, F47), since distillers are named from a closed set.
- On 27 November an investigation found nothing else in the record, and the owner gave the argument quoted in section 2.
- That argument was then *rejected as a ground* by the session, because a goal of that time excluded projects without klarch
  (KA dc8c7b37d). It put facts of its own in its place: klarch refuses commands when the pin does not match, and gates depended on clap alone.
  The second is false since 12 December, as gates depends on the git library.
- The obstacle is gone. On 17 December the owner agreed to support standalone use (Q57 "yes", codex L28608), and it was
  tried in a project without klarch: a custom gate ran (codex L28689). On 19 December the owner answered "q573 yes" to keeping gates "as a
  configurable Rust library [...] without introducing a separate declarative language for configuring gates at this stage"
  (codex L43741). **So the owner's own argument can now be the ground.**

### 4.3 Shortened output, full logs, exit code, refusing a pipe

- **Origin.** The spec: "The ad-hoc filters hide lines that were needed, and a mistake in a pipe loses the exit code."
- **What shortening hid since.** One known defect: a build script's line starting with "Generated " was dropped
  (KA 100e8eeea, 16 November). A review found it. The log had kept the line. No user report of a hidden line was found.
- **The refusal.** Cause: the incident of 6 September. The owner, on removing the instruction (codex L89230): "The thing about cargo x
  gates unpiped should be able to stand on setup recommending harness configuration of pipefail in the project. It was
  never enough to prevent agents from piping".
- **Tried today**, slot 9, `cargo x gates 2>/dev/null | tail -1 && echo ...`: the chained command runs without `pipefail`,
  and is withheld with status 2 under it. So the refusal alone protects the reader who looks at stderr, not a chain. A push
  after a piped or `;`-chained check happened repeatedly for the *checker*: "Five of the nine thaum retrospectives analysed", "three of them
  a push of a commit that failed the gate" (thaum 5f2ecb41).
- **What sessions do now.** I counted runs in the Claude histories kept on this machine (24 November to 24 December):
  640 distinct shell calls, today's trials left out. All 640 redirect to a file and 634 use
  `$?`. None pipes. (`runs.json`, `after.py`. It counts one run per call.) 37 of them then commit or push in the same call without `&&`. At least one
  tests the exit code by hand first. In those I looked at the run had passed. One retrospective reports `...; echo exit=$?; grep ... && git push`, where
  the grep would have let a failure through (2026-12-07-knowledge-architect-structured-findings, P2).
- **Codex.** On 18 December 20:45 and 19 December 18:07 the last command of a chain was a plain
  `cargo x gates --merge-ready`, with no pipe. Both were refused with exit 2 (session lines 37044 and 45687). The code comment on
  `stdout_is_a_pipe` mentions "a harness capturing through one", so the case was foreseen in code and never discussed. Both came
  after the push in the same chain. Codex redirects now.
- **Outside Unix** nothing is refused. That is an open issue, and no one has met it.
- **Capture through a file instead of two pipes.** Built and dropped with three reproduced losses, all latent (KA f6407ff44).

### 4.4 Continuing after a failure

- From the spec, by the agent: "an agent's [deliverable] is a complete work list". No owner statement found.
- The first version kept its promise between gates only. `cargo test` stopped at the first failing binary. Who was sorry:
  a thaum session on 11 November, whose script "had to learn that `cargo test` without `--no-fail-fast` hides every binary
  after the first failure", then two runs of the other systems in December. Repaired 7 December (KA c64b2fdda).
- `--fail-fast` locally: 2 of 640 calls.

### 4.5 Reading a verdict

- The owner never asked for a refusal to exit 2. It was an agent's in-change decision on 11 November, for consistency with `klarch`.
- Requested and not recorded in any issue: a duration per gate. A session that measured optimisation levels had to
  rebuild times from GitHub's group timestamps with awk (2026-12-14-knowledge-architect-release-and-dev-profile, C2, still pending).
- `cargo x timings` stayed in thaum. The library kept only the "over 60 seconds" line of libtest. I found no use of that line.

### 4.6 RUSTC_BOOTSTRAP

- **Self-inflicted, then general.** The first design set `RUSTC_BOOTSTRAP=1` to get test times. A review reproduced a
  `#![feature(test)]` doc test that passed the gate and failed plain `cargo test` (thaum 24fab921). Next, an inherited value did the
  same, so the variable is removed from every child (thaum b9be7d46). The owner's ruling was only about not paying a second suite run.
- Nobody is known to have exported it by accident.
- Useful outside: libtest checks only that the variable is present, while rustc reads its value. A crate name that exists nowhere
  gives `--report-time` without enabling nightly features (toolchain 1.96.0, thaum 24fab921).

### 4.7 Documentation gate

- **Who had the problem.** A review of the branch that created `testing` found a link to a removed module in the documentation of `check`.
  `cargo doc` warned, and "every gate passed" (issue no-gate-builds-the-documentation, deleted since, in KA history).
- Went wrong at once: the deny through `RUSTDOCFLAGS` was silenced by an exported `CARGO_ENCODED_RUSTDOCFLAGS`, even empty.
  Found by the review the same day, repaired in 3ab8bb943 with measurements on cargo 1.98.0 and 1.99.1. No user met it.
- Scope: public items for a library, private ones too for a binary. The owner agreed in a batch ("nothing to contest, I agree
  with your proposals") and later approved the binary part. It was failing for nobody.

### 4.8 Clippy for Windows, and the stub

- **Owner's idea.** 1e82b811 L255: "But we can run the clippy gates for windows while on linux ? Maybe we could consider adding that (optin for consumer
  projects), so that such warnings are caught before CI running on a PR marked ready".
- After the agent measured the costs, L339: "Q1 take in and offer it as opt in. If it comes to start failing to something
  external to us, consumers can just opt out, and they lose little because it is only meant to catch some windows failures
  slightly earlier."
- It had found real breakage at once: published 0.10.0 `git` and 0.8.0 `knowledge-architect` did not compile on
  Windows, seen from clones of thaum and rootpoint (1e82b811 L336).
- It has worked since: two failures of it in the local runs whose results I could read, and none of the 8 Windows failures in CI since
  26 November is a clippy failure. All are tests.
- Worth sharing: `CC`, `CXX`, `AR` = `true` let 13 of 16 C-building crates pass `cargo check` for `x86_64-pc-windows-gnu`.
  `openssl` and `aws-lc-rs` fail, `-msvc` fails, `sccache` refuses the stub (script in KA 22b52262c).
- The owner on 2 December (d0585b8d L3071): "I think the trick to run clippy in windows mode on linux should be enough to catch the majority of
  problems in advance, no ?" The CI results say otherwise: what Windows catches is tests.

### 4.9 Who owns the flags, and CI-only requirements

- The library owns the flags: agent's design, no discussion found. It was broken once, on 11 November, when `--ci` was added to
  xtask alone, and moved within the hour by review (KA a4543abf1).
- `--ci`: the owner asked for a node test that runs on CI. The agent first read the `CI` variable. The commit
  reports that the owner chose one flag over one flag per requirement and over the variable. The exchange itself is lost
  (transcripts before 24 November are gone). The owner restated the reason on 25 November (1e82b811 L639): the command "is no longer enough to
  reproduce exactly, which is small but still a potential source of unexpected results", crediting the agent for it.
- **No reader today.** `git grep KNOWLEDGE_ARCHITECT_CI` finds the library, its docs, and the tests of the flag itself. I also searched
  the Rust sources of ventus, rootpoint, thaum and tree-game and found none.

### 4.10 `--merge-ready`: rebased, clean, locked

- **rebased** (27 September, agent): the tree tested must be the tree that lands. Later cost: a macOS job that started after the merge
  failed on `rebased` alone (run 46930090416, 2 December). That produced the rule that only the run a merge waits for passes the flag.
- **One flag, named for the moment**: the owner's proposal in thaum, 7 October, verbatim in thaum 3edff07d: "a renamed flag that is more explicit
  of the use case in the naming, "--merge-ready" or something like this, were it is bundled with require rebased and any other check we might
  need to add later at this step."
- **In the library**, 12 December, the owner (f4329053 L7): "The point is that gates uses an explicit command before a merge, with a fixed name,
  that our workflow can then ask exactly to run before a merge."
- **clean**: proposed by the agent in thaum. The owner: "agreed, good addition." I found no incident before it. The motive, a fixture never added,
  is an example. The one real event I found it catching is a lock rewritten by a merge run without cargo's own `--locked`, in a probe.
- **Marks that hide an edit** (assume-unchanged, skip-worktree): found by an adversarial review in thaum. Nobody has met one. The submodule issue
  is the same kind.
- **Defects of the first library version**, both found by review and repaired before the merge: a project below the repository's
  top missed marks outside it, and a project that does not ignore `target/` failed on the run's own logs. The answer to the second was a hint, not a fix.
- **Mechanism.** The owner first agreed to (c), the library running it outside the list, then chose (c') after the agent
  corrected its account ("go with c'"). The agent admitted afterwards that one premise it had given was false: nothing yet
  stopped a project from removing the gate (f4329053 L1634).

### 4.11 Annotations on GitHub

- Agent's proposal, approved in thaum's September spec, because one step replaced five named ones. Works as intended: I read
  today, through the check-run annotations alone, which gate failed in each of the failed runs in section 5.

### 4.12 xtask: `--locked`, the tip alone, each commit, the alias

- **cargo's own `--locked`.** A review in September showed that the alias rewrites a drifted lock before the tool starts
  (thaum f4ccae28). The tool's `--locked` came first. No one has shown what it still adds. The open issue is right.
- **The tip alone.** Parked in September as too costly for metered CI minutes. In October, when that reason had gone, the owner said
  "leave out." for that change. **Who was sorry:** a thaum branch of fifteen move commits wrote a script that built and tested each commit. It "ran for hours and stopped three times"
  on the flaky test (2026-11-11-thaum-split-oversized-modules, P3, still in pending). It proposes `cargo x gates --each <range>`. The open issue
  here does not cite it.
- **The release alias.** On Windows a gate could not replace the running `xtask.exe`. On Linux it swapped silently. The owner: "use the
  release xtask and gates to fix binary swap everywhere (this binary swap was kinda bothering me anyway)" (1e82b811 L309).
- **What else belongs in xtask.** The owner speaks of tasks agents "routinely perform". The current subject adds that a task performed once can
  justify a command. I found no source for that addition.
- **Its place.** For ventus the owner said "My usual practice is to put in crates/ only the published crates of the proejct" (d7a1575b L843).

### 4.13 CI on other systems

- The owner wanted Windows and macOS to block on 25 November, and changed their mind a week later: "TBH these checks are not truly needed on every
  merge actually. They only really matter at release time." (d0585b8d L3071.) Later "amcos never had any failure linux did not afaik" (c751a0e2 L7014),
  which the count then corrected: two tests failed on macOS alone. The owner agreed to drop it from pull requests ("1499 yes").

## 5. Measurements

- **CI, 26 November to 23 December**, from `gh run list --limit 400` and the annotations of each failed job. The required workflow:
  132 passes, 2 failures. The gates on Linux failed in one of them: a crate yanked from crates.io that day, which that machine's local
  run could not show (2026-12-10-knowledge-architect-flat-record-search, C1). In the other, on 30 November, Linux passed and a Windows test failed, when Windows still blocked. The other systems' own workflow: 86 passes and 16 failures. In 7 a Windows test failed, in 2 of those a macOS test did too,
  in 1 macOS failed on `rebased` alone, and in 8 only the macOS job ended badly, because no machine was found.
  So local gates have been a very good predictor of the required check.
- **Local runs, 24 November to 24 December**: red verdicts visible in 21 results of about 640. `check` leads (7), then `test` (5).
  Most runs in the background or with a cut output do not show their verdict, so this is a lower bound.
- **The flaky test (Text file busy)**: six failures recorded in thaum up to 27 November (thaum a3cc6f7a), two here, , "3 of 29 full workspace runs" on one
  thaum branch. Repaired here on 25 November (KA d0b594fc3) by no longer writing the program. No later occurrence in any transcript, only old
  reports being read. The condition in the issue, three merged branches without it, has long been met. **It can close.** thaum still has it.

## 6. Arguments of the current subjects, checked after my own search

| Subject | Support |
| --- | --- |
| a-project-holds-its-gate-list | Sound, and used on 21 December. Does not give the owner's reasons. |
| recommended-gate-list | Owner approved each addition. "Defaults not mandatory" is missing. |
| cross-clippy-gate, cross-clippy-stub | Strong. Owner's idea, measurements. |
| doc-gate-denial | Strong measurements. The reader who missed a broken link is missing. The three rivals are configurations the agent tried. |
| doc-gate-item-scope | The agent ranked it, the owner approved. No incident. |
| the-library-owns-the-flags | Agent's design. One small slip in support. |
| ci-flag-for-ci-only-requirements | Real choice by the owner. Its use is gone. |
| distillers-are-a-closed-set, gate-checks-are-a-closed-set | "So every one is tested here" is an agent's reason. Nobody asked for another. |
| one-spawn-helper, streams-through-two-pipes | Supported by the two bootstrap defects and three reproduced losses. |
| gates-run-all | Agent's reason, plausible. Real evidence is in the next one. |
| test-gate-runs-every-binary | Strong. Three occurrences. The rival under `--fail-fast` was argued by the agent. |
| verdict-from-each-gate-s-own-result | Supported by the origin of the tool. |
| a-refusal-exits-two | Consistency only. No one hit by it. |
| gates-refuse-a-pipe | Incident real, effect overstated. Misses the chain, Codex, and the checker's precedent. |
| merge-checks-behind-one-flag | Strong. The owner's purpose (a fixed command the workflow can name) deserves to lead. |
| the-clean-gate | The need is an example. The marks are anticipation. |
| annotations-under-actions | Works. |
| distill-over-full-logs | Strong origin. "Aggressively wrong at the cost of one read" is an agent's phrase. |
| gates-scrub-rustc-bootstrap | Reproduced, but caused by our own first design. |
| a-local-task-is-the-maintenance-tool-s | Owner's words exist and differ on "routinely". |
| one-module-per-subcommand | Agent's design from the spec, for fuzzing and training commands. thaum did add fuzzing. |
| gates-list-primary-home, ci-differs-by-flags | Owner's intent is documented (25 November). "Drifts" was feared, not seen. |
| only-the-run-a-merge-waits-for-passes-merge-ready | Supported by run 46930090416. |
| ci-passes-locked-ahead-of-the-alias | Reproduced. |
| checking-contribution-history | Strong, Q1332 to Q1334. |
| ci-builds-the-tip-alone | Weak. Its first reason was metered minutes. |

Also: design@knowledge-architect@build-or-test-tools-outside-klarch lies outside this area, but section 4.2 changes its grounds.

## 7. Open issues

| Issue | Holds? |
| --- | --- |
| a-run-that-fills-a-build-cache-runs-every-test | Yes. Owner's idea: "I'd defer it in a todo rather than drop in full", "Just an idea though" (79378b66 L2416). |
| an-edit-behind-a-mark-inside-a-submodule-... | True, nobody affected. |
| no-end-to-end-test-runs-a-command-gate-under-full | Holds as a test gap. |
| no-pipe-is-refused-outside-unix | Holds. Depends on question 1. |
| the-distillers-are-read-against-cargo-s-output-... | Agent's concern about splitting a file. |
| three-tests-of-the-spawn-helper-start-unix-programs | True, never failed in CI. |
| a-release-s-checks-of-the-tree-are-run-by-hand | Holds, met at 0.11. |
| a-string-literal-that-lost-its-line-continuation-... | Holds, four occurrences. |
| gates-binary-tests-fail-when-a-fake-program-... | Can close, section 5. |
| the-head-on-the-tip-alone-... | Holds. Add the thaum branch. |
| the-merge-predicate-has-no-command | Holds. Many failed waits recorded. |
| whether-the-tool-s-locked-adds-to-cargo-s-own | Holds. |

Not recorded and worth an issue: Codex's pipe, `--ci` without a reader, durations per gate.

## 8. What I examined and what I could not

- thaum and KA history on the tool's files, including deleted specs and subjects. Transcripts of all projects for the owner's lines on these
  words, and the surrounding exchange of those that mattered. Retrospectives by search, with the relevant passages read.
  GitHub's last 400 runs. The current subjects and issues last.
- **Lost**: the oldest kept transcripts date from late November. For August to mid November the owner's words survive only where a commit or
  plan quotes them. So "I found no owner statement" about `gates-run-all`, exit 2 or the flags means none survives.
- I did not search the old review reports in .git/klarch/scratch. I saw no lead that needed them.
- The counts of local runs come from a pattern over shell commands. They can miss a run inside a script.

## 9. Questions only the owner can answer

1. **Should the gates still refuse a pipe?** Agents redirect now, `pipefail` covers the shell, and the refusal does not stop a chain without it. It gets in the way under Codex.
   Recommendation: accept the pipe and print a last line that states the verdict. If it stays, record what it does not protect, and Codex.
2. **Should `--ci` go?** Nothing reads it. Recommendation: remove it from the library, CI and the scaffold before 0.13, and bring it back with the next test that needs it.
3. **May your reason of 27 November be the ground for keeping gates and mutate out of `klarch`?** You then said your doubt on the exact criterion stays. Standalone use has been
   a commitment since 17 December. Recommendation: yes, and drop the substitute reasons.
4. **Do you want a run over each commit of a branch** (`--each`), which one thaum branch had to script? Recommendation: keep it as an opportunity, and do not build it
   until a second branch needs it.
