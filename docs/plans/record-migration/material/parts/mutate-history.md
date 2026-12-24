# Why this project has its own tool for targeted mutations

Checkout read: pool slot 11 at `767ec17aa`. Paths and commits are of this repository unless "thaum" precedes them. Thaum is `~/dev/thaum`, where the tool began.
`CX` below is the session `codex:01a27ad6-b575-76d1-a4c6-9d7154ca0a42`. "Milestone" is `docs/plans/milestones/development-and-components/README.md` at `9b27f2743`. The claims about what was said before 23 November 2026 rest on it and on commit messages, because no transcript that old survives on this machine.

Questions given: why the tool exists, what went wrong by hand and with the tool, what the owner wanted, why it became a command of `klarch`, and which of the 16 issues happened to someone.

## 1. Answers

1. **The tool was built after two kinds of accident in thaum in August 2026.** Mutations that never reached the code gave false results, and killed runs left the mutant in the file. Undoing the second kind by a blunt revert destroyed uncommitted work. The owner reported that as frequent. **The current design subjects no longer say so.** They name an "edit inside the window" instead, and never mention the owner's losses. This is the most important thing to restore.
2. **The owner took it in because the caller writes the mutation.** cargo-mutants chooses its own. The owner later added independent use without our method, and a stored list of mutations with the tests expected to fail.
3. **It became `klarch mutate` so that a project can use it without adopting anything else.** The owner answered "q572 yes" to that proposal. Nobody had reported a problem with `cargo x mutate`. Two current subjects of the root still say that it is *not* a command of `klarch`, which is false since `83cb6a8e9`.
4. **The requirement to record a mutation for every test of logic is withdrawn.** The owner thinks it helped at first, then became habit. They still value mutation where it answers a doubt.
5. **Of 16 issues, 9 come from something that happened during work, 2 more from failures of our own tests on hosted runners or in a container, 4 from a reviewer's construction or from reading code, and 1 is only a grouping.** (The one about targets is mixed. See section 6.)

## 2. By hand: what went wrong

| When | What happened | Source |
| --- | --- | --- |
| 13 Aug, thaum | In one unit of work three of five mutation checks were invalid. A scripted edit matched nothing because `cargo fmt` had rewrapped the line, and the run was read as a survivor. A script that looked for `^error` matched cargo's own `error: test failed` and reported a compile error where the tests had caught the mutation. | thaum `11edc505`, message and `.claude/open-issues.md` |
| Before 30 Aug, thaum | A batch was killed by a two-minute command limit. The engine stayed mutated and the suite no longer terminated. Someone found the mutant by grep. | thaum `bc09224e`, lines it removes from `.claude/open-issues.md` |
| Same | "a killed run whose blunt revert took the work in progress with it. The owner reports the second biting often, and sometimes losing significant work." | thaum `bc09224e`, message, written by the agent |
| 16 Aug, thaum | The first sweep had no baseline. A suite red for another reason would have turned every survivor into a false `caught`. A reviewer reproduced it. | thaum `91f0bf6b` |
| 20 Oct, here | Instructions told people to stage, mutate, then `git checkout -- <path>`, which another rule banned. Nothing was lost. | `~/Documents/retrospectives/archives/2026-10-20-knowledge-architect-defined-ids-lints.md:50` |

The owner's own words on the losses are not available. The report is the agent's.

**A correction to the current subject.** `design@mutate@one-command-owns-the-interval` says "two because the edit never applied and one because the verdict was read off a grep". The record made that day describes *one* such edit and *one* grep, and gives the total of three without explaining the third ("Observed twice in one unit"). The "two" appears first in thaum `7e6bfb70`, 17 days later. Say "three of five were invalid" and give the two causes described.

## 3. What the owner asked for

| Date | Words | What they answered |
| --- | --- | --- |
| Before 1 Nov, R2 | "mutation testing does not apply well to every project or kind of tests. It should apply well as long as the tests are on pure logic ... But tests that mock large environments, or golden reference tests, I think this would apply a bit less." | Milestone, `arg-15`. The ellipsis is the milestone's. **A limit given on the first day.** The agent answered that it depends on whether a plausible wrong implementation exists (`arg-20`). |
| R3 | "mutation-command: I see, sot the main value  lies in allowing to write our own mutation on the go, or use a list of recorded ones, right ? Instead of cargo-mutants which chooses them itself automatically ? In that case, I think it is quite worth it to generalize it." | Milestone, `mutation-command`. Conditional on their understanding, and it **includes a list**. |
| R3 | "This is kinda the original reason why we wrote our own mutation tool in thaum." | Milestone, `arg-30`, after "target project are actually the ones that can drive this". It seems to mean that the project with the need built the tool. The milestone shortened the passage, so I would not build a reason on it. |
| R6 | "I would consider making it a separately published crate. It would either be pulled by the xtask crate of consumer projects, or pulled in directly by the gates crate, and as you say, available by cargo x mutate like in thaum." | Milestone, `mutation-command-host`. The agent had proposed the gates library. |
| 1 Dec | "hand-mutation-ask agreed, I thought we had made it so when taking in..." | `bd17b964` L1471. Every Rust project was to have the command. |
| 27 Nov | "it makes sense for a project to use any of these two tools without using klarch itself. I believe they are quite useful on their own" | `c2ce8874` L1033, on `gates` and `mutate` |
| 27 Nov | "klarch being kept free of calls to build/test commands is more of a correctness/reliability choice IMO, because having it build something seems prone to failure to me. Though this may not be a very strong argument. gates and mutate have been subject of similar issues too after all." | Same message |
| 17 Dec | "mutate: here we have a really interesting tool that no one else provides afaik, and completely standalone. I also have plan to think about more powerful capabilities later. The purpose kept about "targeted mutation testing", where you choose mutations to apply. In particular I'd imagine a way to store recorded mutations with the tests that are epected to fail in a project so that mutate can test them all autonomously, in an occasional long job." | `CX` L27742 |

### Why the list is missing
The agent proposed "I'd ship `run`/`restore` alone and wait for a second real use" (`arg-37`). The owner approved the thread. The current subject calls this "the owner's ranking". It was the agent's proposal, approved. Since then there have been two uses in this repository (issue `a-list-of-mutations-runs-as-a-loop-of-the-session`) and the owner's statement of 17 December, so the condition "waits for a second real use" is met.

## 4. Choices of the tool

| Behaviour | Who had a problem without it | What it cost since |
| --- | --- | --- |
| **Caller writes the mutation** | thaum needed to know whether one particular check was tested. cargo-mutants replaces function bodies. | None found. |
| **cargo-mutants** | Read, not adopted. The agent read chapters of its book: "None of the chapters I read offers a mutation you write yourself." No version is given. It ignores rust flags set in Cargo's configuration file, and a diff that touches only tests yields no mutant. The optional sweep the owner called "quite worth it too" has one reported trial and no reported use (`docs/plans/engineering-knowledge/material/implementation/history.md:420`). The program is not on this machine's `PATH`. | I did not check the claim that nobody else offers this. |
| **Apply, run and restore in one command** | Section 2. An instruction in the thaum skill was tried first and failed. | None found. |
| **Show the mutation present** | The rewrapped line of 13 August. | Prints no line number when lines are only appended. |
| **Pattern must occur once** | A silent non-match caused the first accident. | Refused about 48 times in the transcripts, in 35 files. Most were longer patterns away from working. |
| **Baseline first** | Reviewer's reproduction, thaum `91f0bf6b`. Later one reviewer's baseline ran a previous mutant's binary, so `--build` now runs before it (`b74c0b6ca`, repaired in `88c6f8f77`). | Doubles the test time. The owner noted "we do run a lot of test suites for mutation testing overall" (`79378b66` L2528). |
| **Build probe, separate verdict** | A reviewer found that a mutant which does not compile read as `caught` (thaum `7e6bfb70`). | A probe narrower than the command still gives a false `caught` when warnings are denied (`docs/plans/engineering-knowledge/material/review/testing-sensitivity.md`, finding 1). |
| **Restore only over the mutant it wrote** | The owner's lost work. | None found. A later review found two ways it still lost content: an edit saved during the baseline, and a failed write after truncation. Both are repaired (`8be317259`). |
| **No worktree** | **The worktree was the owner's proposal.** It lost on a cold build alone. The owner answered the other objection: a tool can copy the modified files in. | Pool slots now keep their build between uses, so that reason is weaker. Nobody has weighed it again. |
| **Record written first, discharged only by the caller** | A killed run. An automatic check adopted first was refuted: `git apply --check` accepts text anywhere in the file, and the tool deleted the only copy with the mutant live (thaum `7e6bfb70`). | One wasted batch, below. |
| **Record in the Git directory** | Chosen in a design audit (`f16579216`). Nobody had lost one. | Codex's sandbox could not write there in a linked checkout. A repository in scratch worked (`CX` L35110, L35176). |
| **A kill does not stop the command** | Nobody was hurt by it. The session's default, approved by the owner (`9d87794f6`). The owner later asked "on what ground was libc rejected" (`f12cd479` L332), and the agent answered that no goal stood behind it. | Our own test of this left 14 endless `sh` processes on the owner's machine (`f12cd479` L414). Repaired. |
| **One file per run** | Nobody chose it for a reason. It is what thaum's tool did. The goal the owner approved on 2 November was drafted with "no limit to one file" (`8be317259`). | Three cases, section 6. |
| **Caller's environment kept** | Nobody. An audit settled it by argument. | None found. |
| **Git converts nothing in a patch** | A reviewer reproduced a mutant other than the patch's, and `SURVIVED` for a patch that changes nothing (`652bef4b7`). Never met in use. | About 30 lines of subject. |
| **Git's variables dropped** | A reviewer showed that a `--patch` run started from a hook or `git rebase -x` set `core.bare = true` in the main repository (`b8ad81e38`). | None found. |
| **Exit code is not the verdict** | In thaum a mistyped option and a live mutation gave the same code (thaum `47bfff31`). | Callers must read the text, and their filters hid the verdicts of two batches. |

### What a kill has left since
I looked at every `mutate restore` call in the Claude transcripts I could read. **I found no accidental kill that left a mutant in a file.** The calls that found something were a reviewer's deliberate experiment (session `6b746de0`) and one real case. In that case, in thaum around 14 December, a reviewer stopped its own batch during the baseline. The claim remained, and the eleven mutations of the next batch gave no verdict. The one log shown has the refusal. `restore` said nothing needed restoring, and `--discard` cleared it (session `6b0b4034`, agent `a7dc3836`, lines 313 to 324).

### How much it has been used
About 3,200 lines "mutation applied", in the transcripts of 99 main sessions since late November. This is rough: a log read twice counts twice, and a filtered output counts for nothing.

## 5. Why it became a command of `klarch` (`83cb6a8e9`, 19 December)

1. On 17 December the owner called it "completely standalone" (above). The goal `targeted-mutation-testing` followed, under "Projects should be able to use each of these tools without adopting our documentation model or development methodology."
2. Q568, "Should we provide clearly independent installation and usage paths for gates, mutate and history". Answer: "q568 yes" (`CX` L43682, L43691).
3. The agent then argued that a mutation needs only arguments from its caller, while gates need a project's own configuration (`CX` L43732). Q572, "Would you expose mutation testing through the standard `klarch` binary without requiring a documentation project, while retaining its independent Rust library and existing embedding option?" Answer: "q572 yes" (L43741). It was one of five yes answers in a batch.

- **It reversed a decision without naming it.** `design@knowledge-architect@build-or-test-tools-outside-klarch` and `mutation-command-host` still say it "is no command of `klarch`". Neither the question nor the commit mentions them or the owner's reliability argument of 27 November, which the owner had called perhaps not strong.
- The old reason, that a broken manifest would stop the tool, does not apply: the standalone command needs no manifest.
- The commit also stores the root in the record, so that `restore` from another entry point cannot write a file of the same name elsewhere. The commit gives this as a possibility. I found no occurrence.

## 6. The 16 issues

| Issue (shortened) | Origin | Still holds? |
| --- | --- | --- |
| filter matches no test, reads `SURVIVED` | **Happened** at least five times: 2 Nov (`8be317259`, message), 8 Nov and 11 Nov (retrospectives), and twice in session `a3408280` in December (agent `aba19ce8` line 179, and main line 11731). The issue knows of two | Yes. **The most frequent false verdict.** A warning did not prevent it. |
| environment failure reads `caught` | **Happened** three times, full disk or quota | Yes |
| list of mutations is a loop | **Happened**: 11 verdicts hidden on 12 Nov, about 13 on 7 Dec. The owner's idea of 17 Dec is folded in | Yes |
| repeated text | **Happened.** The issue says one instance. The 7 Dec retrospective adds one, and section 4 counts many refusals | Yes |
| several files | **Happened** three times, two in other projects | Yes |
| creating a file | **Happened** once to a reviewer. The missing line number also happened | Yes |
| manifest leaves `Cargo.lock` rewritten | **Happened** to a reviewer and a session in another project. The cause is assumed, not measured | Not tried |
| target directory holds the mutant's build | **Happened** once to a reviewer, one wrong probe | Yes, by reading |
| precautions for particular targets | **Mixed.** The lock file happened. The nested Cargo configuration was found by argument in a review (`5da23be68`) and reproduced later. A broken runner was provoked by a reviewer. The remedy is the owner's proposal | Yes |
| test fails as root | **Happened** to our own test in a cloud container. No user affected | Not tried |
| liveness outside Linux | **Observed** in our own tests on hosted runners. No live run was ever misread. The Codex part is inferred | Yes, by reading |
| reused process id | **Imagined.** A reviewer replaced the number by hand | In theory |
| patch line opening with two signs | **Imagined**, read in the code by a reviewer, then reproduced | In theory |
| patch that makes the target a symlink | **Imagined**, constructed by a reviewer | In theory |
| Windows | **Mostly imagined.** The entry says most was "read in the code and not run". The line endings and one printed path were observed. Nobody has developed there | In theory |
| false verdicts on one branch | **Neither.** It groups three issues, one of them imagined | Its grouping only |

Not recorded as issues, and met in use:
- `--replace '--ref ...'` is refused by the argument parser. `--replace='--ref ...'` works. (`pending/2026-12-14-knowledge-architect-release-and-dev-profile-klarch-workflow.md:36`; the patch issue mentions the form in passing.)
- `--file` is required even with `--patch`. It is only inside the issue on several files.
- A recorded mutation quoted in a test's comment makes the pattern occur twice, so the tool refuses (7 Dec retrospective).

## 7. Mutation in the methods

**Before the tool.** The rule came from thaum's skill: name the mutation, not just the outcome. An author's own mutations already missed things. Thaum recorded two such cases in one session (thaum `bc09224e`).

**From 2 November to 0.12.** The development skill said "**Every claim's test is shown to fail against a plausible wrong implementation.**" and "Run the mutation with `cargo x mutate run`, never by hand." A recorded check had to quote the changed lines, the file, the function and the verdict (`v0.12.0:crates/agent-skills/content/skills/development/SKILL.md:58-111`). The rule came from the agent's proposal, answering the owner's remark that "agents tend to add lots of tests on a whim". The owner answered "test-economy: this is a good idea."

**What it brought.** Reports of the time defend it: "It cost many mutation runs, and it found survivors that mattered" (27 Nov, changelog checks). Reviewers kept finding survivors the author had missed.

**What it cost.** In `c590b21c7` the only Rust change was a row in a table of a test, and it received a mutation. 221 comment lines in Rust still record mutations (`material/across/verification.md:96`). In the smoke test an agent wrote new ones by imitation although the new method does not ask for them.

**What the owner thinks now**, oldest first:

- "overall the requirement of testing claims tend to produce excessive tests I believe. In particular when the claim is "manufactured", then agents are encouraged to write a test that pins a manufactured claim." (`CX` L42361, 19 Dec)
- "for non pure logic, adversarial review and required mutation testing tends to create overly robust code." (same)
- "q437 yes. I think initially mutation testing was helping prevent the addition of tests that were "debatable" due to requiring mutations. Then, with the addition of the mutation tool simplifying that, and of strict requireemtns of claim verifiction, I think agents started using more and more the mutations on "weird" aspect. For exemple, testing that a file name change is caught, though this one is still defensible. But also testing a mutation done to Cargo.toml.  I am very unsure what purpose this really serves. I think agents tend to apply mutation testing without thinking of the value there could be in doing that." (L42424)
- "q1181 yes this is a better scope. In particular, the test suite should not be expected to have exactly one test per possible mutation, or measure the coverage with mutation caught. those are very independent metrics I think." (L88645, 21 Dec, on using mutation when sensitivity is in doubt)
- "For very specific operating conditions of mutate like this cargo.toml case, I'd consider trying a different delivery in the long term. Such as having mutate detect it and refuse with an error message that explains the problem, and tells how to run it safely, plus a special mandatory flag to accept running on a cargo.toml." (L89539)
- "Is there really a need to even mutate .cargo/config.toml ?" (L89575). The agent found one useful case in two.
- "I think agents had gotten the habit of overusing mutate for everything." (L89629)
- **On the other side**, for 15 mutations on a change to `history`: "q1366 I lean yes" to the volume being appropriate in that case. "q1367 Agreed, against" keeping the recipes in test comments (L100668, 22 Dec).
- "I think that storing evidence of verificaition work is not always very relevant beside code. It has to be discussed. In any case, it should not stay as a justification to perform excessive busywork checking every claim." (L103270)

These are the owner's impressions, and they hedge them. Nobody has measured how often a mutation was pointless.

## 8. The current subjects, read last

| Subject and argument | Support |
| --- | --- |
| `mutation-command`: the caller's mutation answers another question than cargo-mutants | **Yes**, the owner's R3 |
| Same: cargo-mutants is "an external install that a project's build does not pin" | Agent only. Nobody complained |
| Same: a list waits, "the owner's ranking" | **Wrong attribution, and out of date** (section 3) |
| `one-file-per-run`: a patch with dropped hunks gives a verdict about another mutant | Sound, but added at a review. Say plainly that the limit was inherited |
| `one-command-owns-the-interval`: the edit inside the window | **The real incident, the killed run, is missing.** I found no incident of an edit inside the window. The count needs correcting |
| `git-converts-no-line-ending` | Reproduced by reviewers, never met in use. The list of settings belongs beside the code |
| `report-not-gate`: a nonzero code "would read as the tool failing" | Agent only. In thaum the argument was another one: a sweep always has survivors. The part separating "never started" from "look at the tree" has support in thaum `47bfff31` |
| `build-probe-separates-unbuildable`, `baseline-runs-by-default` | **Yes**, reproductions, and one real stale baseline |
| `caller-environment-kept` | **No problem behind it.** Candidate for removal, or one line in the code |
| `restore-by-comparison` | **Yes.** It should say why: lost work. The figures for `git apply -R -C1` were measured, after a first claim did not reproduce |
| Same: a renamed copy keeps its old time, so Cargo runs the mutant | Present since the first commit here with no account of an incident. The mechanism is plausible. I did not run it |
| `discard-is-the-callers-word` | **Yes**, a reproduction |
| `record-survives-the-run` | **Yes**, killed runs. The truncated write was reproduced with a simulated full disk |
| `hard-kill-leaves-the-command` | "the session ranked" is accurate. Long for a harm nobody met |
| `record-lives-in-the-git-directory` | A sound argument from an audit. Missing: the Codex sandbox |
| Root: `mutation-command-host` and `build-or-test-tools-outside-klarch` | **False since `83cb6a8e9`** on `mutate`. The separate crate was the owner's suggestion, and its reason today is independent use |

## 9. Worth keeping for others
- `git apply --check` accepts a hunk at any offset, so it cannot prove that a change is gone from its place (thaum `7e6bfb70`, version not given).
- `git apply -R` refuses if anything within three lines of the change moved. `-C1` recovers an edit two or more lines away (same).
- Git exports `GIT_DIR` to a program it starts. A `git init` run there re-initialises the real repository and can mark it bare (git 2.53.0, `b8ad81e38`).
- `cargo test` with a filter that matches nothing exits 0, with `--exact` too.
- Cargo merges configuration from every parent directory, so a checkout inside another inherits its settings (`5da23be68`).

## 10. Limits
- Transcripts before 23 November are gone. The owner's words of August to 1 November come through agents, some shortened.
- I ran none of the issues' reproductions. Another agent looks at today's behaviour.
- My counts read Claude transcripts, not Codex tool calls.
- I did not check whether another tool today applies a mutation written by its user.

## 11. Questions only the owner can answer
1. **Should the false verdicts be repaired before the stored list is designed?** A stored list built on a tool that reports `SURVIVED` when no test ran would repeat that error unattended. *Recommendation: repair the empty filter first, then design the list. Close the group issue, or limit it to verdicts.*
2. **Would you accept closing the imagined issues** (reused process id, two signs, symlink patch) with one sentence of limits in the README? They fit "Sometimes accepting failure under adversarial conditions is acceptable." *Recommendation: yes. Keep Windows and liveness, which matter if Windows development starts.*
3. **How often did killed runs cost you work, and what did you lose?** Only an agent's sentence remains. *Recommendation: one sentence from you in the subject. Without it, attribute the agent's report.*
