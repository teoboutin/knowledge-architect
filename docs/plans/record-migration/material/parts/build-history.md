# How this workspace came to build and test the way it does

## The assignment

How did this workspace come to build and test the way it does? Which problem did each choice answer, for whom, and
which reasons have real support? Scope: systems and skipped tests, symlink tests, line endings, the pinned
toolchain, documentation lints, how tests compare error messages, temporary directories and killed runs,
KNOWLEDGE_ARCHITECT_CHECKOUT, optimisation levels, the shared or separate `target/` and what consumers were asked.

Read at 767ec17aa. Transcript references are `session Lline`, for `cargo klarch transcript show SESSION
--from-line N --all-projects`. "Owner" means words the owner typed. The main sessions are

| Session | What it holds |
| --- | --- |
| f12cd479 (24-25 Nov) | temporary directories, commit range up to 9f1efd7be |
| 1e82b811 (25 Nov) | Windows and macOS port |
| d0585b8d (1-2 Dec) | optimised dependencies, which system blocks |
| 79378b66 (14 Dec) | our crates at level 0, caches |
| 5cd482cf (5 Dec), 98cff759 (2 Dec, thaum) | permanent `target/` per slot, sccache |
| codex:01a27ad6 (15-22 Dec) | doubt about the foreign-build refusal, Linux-only development |
| c751a0e2 (23-24 Dec) | macOS leaves pull requests |

**Main limit.** The oldest transcript on this machine is of 24 November. For everything earlier (the toolchain
pin, the lints' first form, the checkout tie, the refusal) only commits, saved transcripts and agents' accounts
remain. "The owner chose" in a commit of September or October could not be checked.

## Summary by choice

| Choice | Who had the problem | Support | What to do with the current text |
| --- | --- | --- | --- |
| Build and gates on Windows, macOS | The owner, for consumer projects | Strong, own words | Keep, state the aim in the owner's terms |
| Skips | Nobody was hurt by a skip; one wrong skip reached main | Rule is the owner's; the "five kinds" are two batches | Keep short |
| Link helper copied, no skip where links are refused | Nobody | None beyond the port needing a helper | Reduce to a comment |
| LF checkout | Predicted by simulation, then a real Windows test failure from the same setting | Good for the need, none for the ranking of the two attributes | Keep the need, drop the ranking |
| Pinned toolchain | No incident found | Plausible, never met | Say it is a precaution |
| Lints on every crate | Nobody; came from an ask we made to consumers | Owner agreed to proposals only | Say so. One table is a cargo constraint |
| Fragments in tests of messages | Nobody named | Session's default, agreed to | Mostly drop |
| Guard on scratch directories | The owner and every session on the machine | Very strong | Keep, shorten |
| No sweep after a kill | The owner decided | Strong, own words, corrected twice | Keep, two sentences |
| `tempfile` for tests only | Nobody | Session's, one site | Comment at the site |
| Tie to the checkout | Three sessions misled, 27 September to 4 October | Strong for the defect | Keep. The need is rarer now |
| Dependencies at level 1 | The owner wanted shorter iterations | Strong, measured on three systems | Keep |
| Our crates at level 0 | Same | Measured, but the owner found it "a bit hard to rank" | Keep, add the owner's expectation that it will flip |

## 1. Which systems, and why

### What the owner wanted

1e82b811 L4: "I don't have  a windows  development machine available, so in order to proceed, we will first need to
add a ci job running on windows, and need to catch problems from running it. While we're at it, we might as well do
the same task for a port to macos, with its own CI job."

L209, the statement that decides the scope: "To clarify, the goal of this port is not necessarily to make agentic
development under this project and the installed workflow possible on windows. The point is more that the project
itself can at least build on windows, in particular the gates library, because the point of the gates library is to
unify everything that must block a merge, to end up with as little deviations possible between dev environment, CI,
and various platforms. The goal being that a consumer project can keep building on windows (to deliver its product,
not for development purposes) even when depending on knowledge-architect, and use its gates command to test itself
there too, without having to duplicate the logic that decides what to run there. Ultimately, I'd consider catering
more closely to development on windows, but we can leave it out of this piece of work for now."

The day before, f12cd479 L205: "Windows support is something I want to add, but I don't think it needs its own goal
here. There is already a few about adoption IIRC, and they should already cover the fact that our project needs to
build on windows, because consumer projects themselves might want to. And I have consumer project that I want to
start building on windows soon."

18 December, codex:01a27ad6 L38938: "TBH we never claimed to be able to support "development under the workflow"
anywhere outside of linux. The multi platform CI is more about building, passing the tests, and gates being
functional. The agent orchestrator can be designed for linux only."

macOS had no user. It came along because the work was similar.

### Was the problem real?

Yes. On clones of both consumer projects, the libraries we had published (git 0.10.0, and the checker 0.8.0) did not
compile for Windows (1e82b811 L336). Nobody had yet tried to build there.

### What the other systems caught since

| When | What | Kind |
| --- | --- | --- |
| Port, 25 Nov | 118 tests failed on Windows, 5 on macOS. `cargo x gates` could not replace its own running xtask.exe | mixed |
| 30 Nov, run 46517048652 | `transcript show --redact` left a Windows home path unredacted, because `{:?}` doubles a backslash | **a real leak**, Windows only (df46c259 L1353) |
| 5 Dec | A test wrote a raw Windows path into a Git configuration | test only (722c0170 L2745) |
| Pool branch | Two Windows failures, both in tests (autocrlf in a fixture, a printed path) | tests only (4c2ca87f L5656) |
| 17 Dec | Redaction missed a checkout reached through another spelling of its path, and a file name the disk refuses | **one real gap**, seen on macOS (codex L26231) |
| 20 Dec | A test expected `/` in a message | test only (codex L62091) |

The list comes from searching what agents reported and may be incomplete. In the 18 runs up to 1 December,
one pull request had a defect that only Windows showed (d0585b8d L3100). Both real product defects concern
redaction, where a miss publishes private data. That is the best argument for running the tests, not only
compiling. The clippy gate for Windows passed over the first defect.

### What it cost, and how the rule was loosened

- d0585b8d L3071, owner: "The other thing that still bothers me is CI taking so long on windows (plus the recent lag on
  finding a macos runner). It is slowing down merges a little bit. TBH these checks are not truly needed on every
  merge actually. They only really matter at release time."
- L3101: "the only target project using main is knowledge-architect itself, and development of knowledge-architect
  happens only on linux systems, which I can guarantee as the owner and only contributor as of now." The condition "as
  of now" matters. Another contributor would reopen this.
- c751a0e2 L7014: "Tbh I'm more and more considering removing the macos job there, GitHub never has any runner free for
  these recently, and amcos never had any failure linux did not afaik." The count corrected that belief: two tests had
  failed on macOS alone, one of them on a pull request, and 31 of 231 jobs never got a machine. The owner then
  said yes to Q1499 (L7617).

### The current text

`platforms-served`: supported, except for "The nearest rival, the gates on Linux alone", which nobody weighed as such.
The owner did propose Linux only on pull requests with a weekly run. "Extending the matrix needs a
reason to take on recurring verification" was written by an agent.

`principle@consider-portability`: I found no owner statement asking for it as a principle. The nearest is f12cd479
L125: "the logic to determine were to write such temporary files and cleanup would have to be portable." It was
written in ae9698464 (20 Dec) by an agent. A foundations review examined it afterwards. The /proc example comes from
the owner's "can be designed for linux only", and points the other way from the title.

## 2. Tests left out on a system

- The rule is the owner's, 1e82b811 L309: "Tests can be skipped on windows only if they are about about things
  "development workflow", which would not happen there (yet, but I want to aim for it later). Issues can be opened for
  everything that is not working on windows, since ultimately I'd like for the full workflow to be followable on a
  windows dev machine".
- For Unix mode bits, named pipes and refused file names, L471: "Q3 agreed those can be skipped too, with the reason and no
  issue, since running them there brings nothing."
- /dev/full and a removed working directory are "d3 d4 accepted" (L690), a default agreed to. The owner gave no reason.
- A file name that is not UTF-8 cites an open defect. L1308: "q6: this cannot happen on windows ? we can keep the default
  for now anyway." That is a doubt, and the record does not show it.
- One skip that fitted neither kind reached main, `a_symlinked_cargo_toml_is_read_alike_in_the_working_tree_and_the_index`.
  A review of the next slice found it. Nobody lost anything. `issue@knowledge-architect@a-test-left-out-on-a-system-is-held-by-review-alone`
  asks for a check on that one case. I found no second one.

The "nearest rival" (skip wherever it fails) was argued by nobody. It is the rule restated.

## 3. Tests that make a symbolic link

The port found 37 uses of `std::os::unix::fs::symlink`, which do not compile on Windows. A helper was needed. 18 of the 24
test functions that did not compile needed only that (1e82b811 L203).

- **A copy per package.** Proposed after an agent looked for a home, in a table the owner answered with "Nothing to
  contest". Three copies are byte-identical today (`cli`, `mutate`, `testing`).
- **Failing where links are refused.** The session said why at L468: "this removes a skip rule copied six times". No
  machine has refused a link. GitHub's Windows runners allow it. Two subjects and three reliances rest on this.

Worth keeping, and it cost effort: on Windows a link is made to a file or to a directory, and a relative target must use
the system's separator, since Windows follows none that holds `/`. That sits in the comment of links/mod.rs and
could move to grounding. Git for Windows' `ln -s` copies the file instead (`issue@mutate@the-hand-mutation-fails-in-several-ways-on-windows`).

## 4. Line endings

**The problem.** Git for Windows usually sets `core.autocrlf=true`. A clone made with it on Linux gave 38 findings from
`klarch check` here (16 stale indexes and 22 installed files) and 3 in a new project. This was a simulation. Later, two tests
of the Git crates did fail on the Windows runner for the same setting (4c2ca87f, about L5143).

Two repairs answer it. The attributes file protects this repository. Comparing generated text without line endings protects
a consumer, who may have no such file. The second is the one with a user.

**The ranking.** The session replaced `* -text` with `* text=auto eol=lf` after noticing that the owner had not been shown the
alternative (L664, D3): "It suits your later aim of developing on Windows." The owner answered "d3 d4 accepted". The current
text is honest that the session ranked it. The difference concerns a file nobody has added.

**Measured then:** with the attributes removed and the setting on, 8 tests fail (message of 2a291c9cb, with the script).

## 5. The pinned toolchain

- It arrived with the import from thaum, 831519e8b, 1 October. The reason given then is the one given today, that on
  floating stable a new clippy lint fails CI on a tree that passes locally.
- **I found no such failure**, in transcripts, commits or retrospectives. It is a common precaution, not an incident.
- On 7 October an agent removed the subject as not worth recording. A reviewer objected, and it came back on the
  owner's words "Agreed for Q2 and Q3 actions too" (a7db37ab4). So an issue then asked whether practices a tool documents
  deserve a record at all.
- The file's comment says everything the subject says.
- **What it has given since.** The pin fixes which cargo our observations hold for. One measurement was made outside the
  checkout and ran under 1.99.1 instead of 1.98.0 (a78edfb97). A scratch directory outside the repository does not get the pin.
- 14 December: an agent asked whether moving the pin should repeat the optimisation measurements. The owner, 79378b66 L4242:
  "agreed the toolchain pin move needs nothing."

**External lead.** On the same day the owner pointed to cargo 1.99's changelog and thought it was moving the dev
profile towards our practice. An agent read it: 1.99 adds a `debug` profile "as a preparation for transitioning the `dev`
profile away from debugging", and turns incremental compilation off when `CI` is set. 1.101 has an unstable
`hints.min-opt-level`. I did not read the page again. Our profile could become redundant at a later pin move.

## 6. Documentation lints

**Where they came from.** Work on a development method in November had us ask consumers with a published crate to enable
`missing_docs`, `missing_errors_doc` and `missing_panics_doc` (87fea4651, 2 Nov). This repository did not follow its own ask.
An issue recorded that, and the owner chose to do it later (D3, "the default").

**The adoption**, 16 November, session saved in git: `git show ee2e34274:docs/plans/specs/doc-gate-and-lints/transcript.txt`.
The owner's part is "I'd like to solve [...] the-documentation-lints-on-one-branch.md and the two issues it bundles", "I'm in favor of
A too" (that is about the doc gate for every project) and "nothing to contest, I agree with your proposals". **The owner gave no
reason for linting every crate**, and nobody reported being misled by missing documentation.

- One shared table has a solid ground. Cargo refuses `workspace = true` beside a crate's own lints ("cannot override
  `workspace.lints` in `lints`", cargo 1.98.0). `unsafe_code` and `print_stderr` need the table anyway.
- "Internal callers need contracts too" in `documentation-lints-on-every-crate` is a later argument with no source I could find.
- The cost was documenting every public item once, and the premortem named the risk of empty text written to satisfy the lint.
  Nobody has looked since.

## 7. How tests compare messages

Two different things are easily confused.

**The recorded rule** (`cause-text-by-fragment-unless-absence`) began on 16 November when a session closed surviving mutants (a2f2b6667). A
test for the mutant had to read a cause's text, and the question was whole text or fragment. The owner took the default twice,
Q1 then Q2 (a78edfb97). The exception exists because older tests already compared whole. No incident. Its claim that a whole
comparison would need "a test edit at every rewording" is reasonable and was never counted.

**What the owner asked for** came later and matters more. a3408280 L5, 7 December: "The main way to assert that a Finding is
present and hold the correct informations and repair message in a mock project made for testing becomes to look at the list of
Findings, and not to capture an stdout or similar." And: "Repair text exact contents of knowledge architect are never considered
stable consumer interface that a target project can rely on, even if the Finding type is one. A target project writing an extension
should never pin in any way the repair texts that knowledge architect emits (an ask to such target projects)."

That removed most of the reason to read text in tests. **The current subject cites neither sentence.** It mentions values only in passing.

Messages did break tests on Windows, always through a path in them. The repair on 20 December had a good question: does the tool owe
callers one spelling? For a local scratch path it did not, so the test changed (codex L62633).

## 8. Temporary directories

### The incident

`/tmp` on the owner's machine is held in memory. By 7 November it held 78,558 entries from our test runs and had 97% of its inodes
used, then reached 1,048,465 of 1,048,576. Builds and links failed with "No space left on device" and "Disk quota exceeded". One
mutation run recorded such a failure as `caught`, which is false evidence (retrospective 2026-11-07-knowledge-architect-integrated-tests,
P3, and f12cd479 L122).

A run then left 129 directories for good and peaked at about 900 MB, nearly all one test's cargo build. `target/tmp` had grown to
1.1 GB and 260,000 inodes in under three weeks. **Every session on the machine paid for it, and so did the owner's other programs.**

The owner, f12cd479 L4: "Even in normal cases, filling /tmp can lead to other programs getting slow, and I think most machines only
clean it at reboot. For these reasons, I think the project should try to cleanup what it writes to tmp whenever it can, especially if
anything of relatively large size gets written."

### The remedy

Guards (`tempfile`), the build on disk, one copy per test. Afterwards a run left nothing and peaked at 45 MB, checked by the main
session. 67 places changed. A failed assertion had skipped the old cleanup, and only 8 of 22 files had a guard.

The lint was proposed by the agent. The owner agreed and wanted more, L236: "actually what I wanted was for this setup to carry over to
my own consumer project, as a general good practice. This is something I kind of want to deliver with this project, that these kinds of
generalisable solutions to technical issues get inherited by my own projects using knowledge-architect." **This wish is still unmet.** It lives in
`issue@methodology@a-one-time-technical-setup-has-no-place-a-project-gets-it-from`.

The shared prefix is the owner's, L205: "TBH using the klarch/ subdir feels much less useful if we clean up behind. A shared prefix is
enough. This avoids the potential trouble of the writing rights."

### Killed runs

The owner, L792: "I just think the logic of doing a sweep on leftovers from killed run is not worth the extra hassle of the
implementation." The decision was taken with the corrected figure, about 45 MB. An agent had first said 7 MB.

On a crate of ours, L771: "The crate has to actually factorize something meaningful and reusable to be justified IMO." and "if you sow me
there was actually something worth factorizing in a crate with its own design decisions, then we might reverse the decision and go back to
a crate."

"The owner reported having no need soon [...] of a published crate" is accurate, and the owner corrected an earlier version of it at L792.
It answers a question nobody asks any more.

I found no case since then where a killed run's files hurt anyone. A crash on 22 December had `/tmp` at 12 GB, in a Codex session whose
large files were not traced to tests (codex L100918). Removing the guards would still bring back the November failure.

### Processes, not files

One test left an endless `sh` per run, and 14 were alive when found (f12cd479 L414). Repaired in 6bc49ed0d. A temporary-directory guard says
nothing about processes, and no text here mentions it.

A program that a test has just written can fail to start with ETXTBSY while another thread's child still holds it open. It hit twice, 10 and
14 November (`issue@xtask@gates-binary-tests-fail-when-a-fake-program-they-wrote-is-busy`). The tests now link to a built program. The issue asks for three more
merged branches without it. Many have merged since, and I found no third occurrence, so it can probably close.

### Not supported, or out of proportion

- `tempfile-for-tests-alone`: one site in `mutate`, decided by the session. Its first ground (`libc`) was withdrawn after the owner asked
  about it (L332, L350). The reason that stands is that a scratch inside the recovery record goes with that record after a kill.
- mod-tempdir and testdir as "rivals": surveyed honestly on the owner's request for existing crates, but no longer a choice anyone faces.
  The reading in `grounding@knowledge-architect@cleanup-guarantees` is worth keeping. It is dated and versioned.
- Whether a directory stays on Windows is still unknown, `issue@knowledge-architect@a-directory-a-test-holds-may-stay-on-windows`.

## 9. A build tied to its checkout

### Who was misled

| When | What happened |
| --- | --- |
| 27 Sep, 0aaba890b | After a review in a worktree built into the live `target/`, the live check reported 57 findings in files nobody had touched. "costs a session a bisection to find it is the build" |
| 27 Sep, 68de294fa | Again, 57 findings, from another reviewer's checkout. Whether it had shared the directory was not established |
| 29 Sep, d3197be07 | Reproduced: the other checkout's *code* ran, not only its paths. 61 false findings |
| by 4 Oct | thaum had listed a third run, from a probe |

First remedy, 29 September: refuse to run. Second, 4 October: thaum tied its builds and we copied it the same hour (thaum c2091fe6, ours 4fe466b5c).
The tie prevents, the refusal detects.

### Does the need remain?

- Since 5 December every slot and feature worktree has its own `target/`, so sharing no longer happens by default.
- It still happens. On 18 December an agent pointed a feature worktree at the main checkout's `target/` to reuse its dependencies
  (codex L36892). With the tie this is safe.
- I found no foreign build run after 4 October.
- 19 December, owner, codex L61303: "Do you think the refusal of binaries from other checkouts is truly useful ? I wonder whether it might be
  guarding an unlikely failure mode." The refusal had just stopped a legitimate use. The answer was to keep it and reconsider its reach,
  `issue@check@where-to-refuse-foreign-builds`. **The issue does not say that the doubt is the owner's.** The doubt was about the refusal, not the tie.

The tie costs little: 28 lines that read the variable, one test file. A single checkout pays nothing.

### Knowledge about cargo that others could use (cargo 1.98.0)

- Two checkouts sharing a target directory can run each other's program. A member's fingerprint holds paths relative to the package, and freshness
  compares modification times.
- Cargo does not track `CARGO_MANIFEST_DIR`. It does track a variable a crate reads through `env!` or `option_env!`.
- A build script needs its own `rerun-if-env-changed`.
- `[env]` is read from where cargo starts, not from `--manifest-path`.
- `cargo run` passes `[env]` to the program, so an inner cargo needs `force = true`.
- In a worktree nested in another checkout, cargo merges both configurations field by field, so a missing `relative` can be hidden by the outer
  one (4fe466b5c). The current text does not say this.

These are facts about cargo and belong in grounding. Today they fill the design argument.

## 10. Optimisation levels

### Dependencies at level 1

The owner brought it from thaum (d0585b8d L2923): "I changed the default build/test procedure to run the test suite in optimized build but with
debug_asserts still on. I think this is a fairly good practice to accelerate development in a project, by shortening iteration time when running
tests regularly". In thaum one test run had gone from 153 s to 24 s (8a72baa0 L775).

The proposal was the whole workspace. The measurement changed it. One iteration (edit in a function, build, suite), Ryzen 9 9950X, sccache off:

| | all at 0 | all at 1 | dependencies at 1 | dependencies at 2 |
| --- | --- | --- | --- | --- |
| iteration | 31.5 s | 27.7 s | 26.6 s | 27.2 s |
| build after the edit | 1.5-2.0 s | 3.5-3.8 s | 1.4-1.5 s | 1.5-1.6 s |
| clean build | 7.7-8.8 s | 16.6-19.4 s | 10.6-10.8 s | 12.3-14.1 s |

CI showed no difference beyond noise with dependencies at 1. The owner explained the result, L3071: "This optimized dev build is worth it when the test
suite holds heavy work done in rust code, such as thaum does, while here it is a lesser part of the work done during test suite".

And the split that consumers received, L3123: "Probably, it is always worth it to ask for deps to be built with some optimisation, since we don't rebuild
them all the time. While for the crates of the project, it does depend on whether our test suite is heavy or not."

Useful detail: `touch` measures nothing, since incremental compilation reuses everything. An edit inside a function is needed.

"Building the tests in release instead loses": this was the session's argument, about replacing the running xtask on Windows. Sound, not measured.

### Our own crates at level 0

At the 0.12 release the local iteration had become shorter at level 1 (30.0 s against 33.5 s, three repetitions). CI became longer: the Linux job took 251-253 s warm
at level 0 and 306-365 s at level 1, because CI rebuilds our crates every time (dff8505d3).

What the owner said, 79378b66:

- L2488: "Hmm I think that our test suite is only going to grow more expensive overall, so switching to W is probably going to end up winning on both CI and local
  iterations at some point."
- L2528: "Hmm the gain on local loop right now is not very substantial I think. Though we do run a lot of test suites for mutation testing overall. It is a bit hard to
  rank here."
- L2579: "agreed on your default for workspace-level. To be remeasured later, at next release I guess".

So the owner agreed to a default, found the ranking hard and expected it to flip. The current text says "the choice is given on the owner's word", which is too strong,
and leaves out all three remarks. The commit message holds them. The reopening condition (warm Linux job no longer than now) is the session's.

`release.md` step 9 asks for both measurements at each release. 0.13 is the next, so this is due soon. The measurements are scripted by hand each time.

### What consumers were told, and no longer are

0.12 asked every Rust project to repeat the local measurement at each pin move. The owner had wanted "it needs to be watched once in a while" (d0585b8d L3144) and accepted
the pin move with a reservation, L3155: "It is not optimal IMO, it would need to be watched in a way that does not depend on knowledge-architect releasing new versions, but in
the short term I plan to keep releasing versions, so its enough for now". Later, 79378b66 L4492: "But TBH the recheck costs little in any case. I'm in favor of leaving it be."

**The handbook of today does not mention it.** The step went when the workflow was replaced on 17 December (25ec38900). The plan
for that replacement said to "Retain [...] workspace-opt-level-measured and workspace-opt-recheck" (caf69475b). A later comparison put these subjects under
"Can safely go" as "Claude-skill packaging mechanics", which they are not (material added in 2f5af47ef). The gap itself is already recorded, in
`design@methodology@workspace-opt-level-measured` under "This advice does not reach adopters today". I found no owner decision to drop it, and
no entry about it in the next release's changelog. `klarch init` still writes the dependency table. Our `release.md` still speaks of "the recheck ordinarily due at a pin
move", which exists for nobody else.

## 11. One `target/`, or many

| Date | What was asked or done | Why |
| --- | --- | --- |
| 29 Sep | Reviewers build in a target directory inside their worktree | The foreign builds above, "per the owner" (commit's words) |
| 4 Oct | Consumers asked to tie every library, binary and build script | Same |
| 2 Dec | The owner asks for one shared store of dependencies for all projects (98cff759 L1433) | Build times in thaum |
| 2 Dec | sccache tried, found defeated by our own instruction | see below |
| 5 Dec | Permanent slots, each with its `target/`; consumers must ignore `target/` | Build times |

**One shared directory was considered and left** for two facts. Cargo locks the directory for the whole build, so parallel reviewers wait. And the tie rebuilds our crates at each
switch. The first is from an agent's knowledge, and I found no measurement of it.

**The purpose of slots is warm builds.** Owner, 137579f3 L2047: "The point of this pool is that these worktree have a permanent target dir and the whole dependencies do not get
rebuilt at every review". Also 5cd482cf L204: "The disk space of persistence is needed in any case (even if only temporarily) so no cost is actually added by persistence." Today 22
slots exist and single ones hold 18 and 23 GB (`cargo klarch worktree list`), so the disk cost is no longer small.

**Setting CARGO_TARGET_DIR.** The owner doubted it, L204: "target-dir-sentence IMO this looks like an environmental defect of the user. Do people use such options ?" After the
explanation, "agreed to keep" (L302). It has a cost nobody weighed there: **an absolute `CARGO_TARGET_DIR` that differs per worktree defeats sccache**, which puts every `CARGO_*` variable
in its key. sccache 0.18.0, cargo 1.98.0, thaum's checker in a fresh worktree: 0 hits of 82 with the variable set, 62 with it unset (retrospective
2026-12-02-thaum-split-shape-klarch-workflow, W3). Unset, cargo builds in the worktree's `target/` anyway. The current handbook no longer asks for the variable, so the proposal is met
by removal. sccache is commented out in the owner's cargo configuration today and I found no reason why. Only `material/version-control/pool-history.md` in the migration plan
holds the measurement. It deserves grounding.

**The ask to ignore `target/`.** Needed because Git refuses to remove a worktree holding untracked files, and because `clean` and history rewriting need a clean tree. The owner on such
rules, codex L644: "this is a relatively cheap cost IMO". That was about the pool's new location, not `target/` itself. I found no owner statement about `target/` alone and no
project that lacked the rule. The home of this ask is the open question in `issue@knowledge-architect@the-target-ask-has-its-home-in-one-of-the-three-components-that-rely-on-it`. The need is
Git's, shared by three tools, so the root or `version-control` fits better than the pool.

**What a new project gets.** `klarch init` writes `<PROJECT>_CHECKOUT` and reads it in xtask alone. Until 17 December the setup text told projects to read it in every library root and build
script. Now setup.md says only "Keep checkout-sensitive builds separate or arrange for Cargo to rebuild when the checkout changes." A project created today is tied for its checker and not for the
crates it adds, and nothing in the generated configuration tells it so. I read this and did not run it.

## Current issues of the area

| Issue | Still holds? |
| --- | --- |
| a-cargo-run-rebuilds-or-replaces-a-binary-by-the-system | Two readings of cargo's source, never run, nobody met either. Move to grounding or drop |
| a-directory-a-test-holds-may-stay-on-windows | Open, unmet. One listing at the end of a Windows run would settle it |
| a-test-left-out-on-a-system-is-held-by-review-alone | One case, repaired. Its trigger has probably passed several times |
| the-target-ask-has-its-home-in-one-of-the-three-components | Holds, and this part of the migration can settle it |
| the-windows-ci-job-is-spent-in-two-test-binaries | The cost is real, but it stopped delaying merges on 2 December. The owner's leads: `scaffold.rs` at a release only (79378b66 L2556), and commands that can be tested in process |
| the-target-project-and-its-asks-are-stated-to-no-adopter | Written about texts that are gone. Needs a fresh look, as it says itself |

On in-process tests the owner was emphatic, 79378b66 L2556: "The fact that we can't test in process and are forced to use the real binary IMO is a significant architectural issue from the
way I see it." It is in `issue@testing@a-test-of-what-klarch-does-runs-the-built-binary`. It bears on build time more than any profile setting.

## What nobody ever weighed

- Whether macOS deserves a place at all. It has no known user.
- Whether documentation lints on internal crates improved anything.
- A new clippy release breaking CI, as an event, before the toolchain was pinned.
- The disk used by slots since their number grew.
- The value of `tempfile` over other ways, beyond a survey made in one afternoon. This is fine as it is.
- Phrases such as "the nearest rival", "loses on it" and "no goal ranks" in `platform-skips`, both link subjects,
  `tempfile-for-tests-alone` and `cause-text-by-fragment-unless-absence` have no source outside the sessions that wrote those subjects under the 0.12 rules.

## What I examined and what I could not

- Owner lines in all projects for Windows, macOS, target directories, optimisation, temporary files, links, toolchain, lints, error messages, killed runs, sccache and ignore rules. An
  owner remark in other words may have escaped.
- f12cd479, the opening and design exchange of 1e82b811 and the relevant ranges of d0585b8d and 79378b66 read in full. Their subagents were not read.
- Commits touching the configuration files back to 1 October, and the September commits in thaum's history. Thaum's own checkout was read for one commit.
- Retrospectives by search, four of them opened. The old review reports under `.git/klarch/scratch` were listed, not read.
- Nothing was built or measured. Figures are those reported at the time, with their conditions.

## Questions only the owner can answer

1. **Should Rust projects still be told to compare optimisation levels once in a while?** The step left with the old setup skill, although the plan said to keep it, and no word of yours settles it. *Recommendation:* one paragraph in
   the setup reference with your rule (dependencies always, own crates when the suite is heavy in Rust code), no obligation at each pin move, and a changelog line.
2. **Is the refusal of a binary from another checkout still worth having, now that each checkout has its own `target/` and builds are tied?** You doubted it on 19 December. *Recommendation:* keep the tie,
   and limit the refusal to `check` and the commands that judge the tree. No misuse has been seen since October.
3. **Should a new project's own crates be tied to their checkout, or only its checker?** *Recommendation:* only the checker, and say so in the generated configuration, since a wrong
   checker misled people and nobody reported it for a product crate.
