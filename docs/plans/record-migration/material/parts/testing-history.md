# History of `cargo-reader` and `testing`

Questions: why does the project read Cargo manifests and metadata with its own crate, and how did the way
we test the checker and its extensions come about?

Read at 767ec17aa (slot 17). "Second hand" marks an owner quotation that survives only in a plan or commit
written by an agent. Harness transcripts of this project start in late November 2026, so every quotation from
before that is second hand. I found no transcript of 7 November or earlier.
L numbers are lines of `cargo klarch transcript show --all-projects SESSION --from-line N`.
"codex" is session codex:01a27ad6-b575-76d1-a4c6-9d7154ca0a42.
"Split plan" is `git show 00533a5ca^:docs/plans/milestones/component-split/README.md`, its last slice
`integrated-tests.md` beside it. "Changelog plan" is `git show 38c93f347^:docs/plans/milestones/per-crate-changelogs/`.
crates-history.md in docs/plans/record-migration/material/root/ already covers why these are separate crates. I agree
with it and repeat only what the subjects need.

## 1. cargo-reader

### Short answer

No defect in reading Cargo led to the crate. The per-crate changelogs needed facts of `Cargo.toml` and `cargo metadata`
in three places, and an agent proposed one crate for them on the model of `git`. The owner approved it and later said
it was a correct choice. The defects came from the crate's own first version. Reviewers found them before merge by comparing
it with Cargo's book and with Cargo itself. I found no report of a user or the owner meeting one.

### How it came about

| When | What |
| --- | --- |
| 27 Sep | A worktree sharing a target directory left the live checker running another checkout's build, with 57 false findings (0aaba890b). It recurred from a reviewer's checkout (68de294fa). |
| 29 Sep | The repair refuses such a binary. It has to recognise a second copy of a crate, so `declares` reads one package name from a `Cargo.toml` (d3197be07). This was the only reader until November. |
| 26 Nov | Designing one changelog per crate, an agent's scout found that the checks and `klarch changelog` would need Cargo too. The agent proposed a crate `cargo` and named a module of `model` as the alternative (changelog plan, transcripts/1.txt, 26 Nov 15:06, and `arg-38`). |
| 26 Nov | Built with no caller, then `declares` moved into it (2f0a83aa1). |
| 27 Nov | `include` and `exclude` matching (2e0975b20, e62dff3ac), then `klarch changelog` on `run_metadata` (3c7464180). |

**The owner's words.**

- On the name: "actually I was trhinking knowledge-architect-cargo as a name was a bit misleading, makes it look like we would
  reimplement it. maybe the name could be a bit more explicit with 2 words ?" (0cd7bacd L617), then "go for cargo-reader"
  (L650), to the agent's first of four names.
- On 5 December an agent showed that the crate failed the reuse test the owner had proposed for splitting. The owner: "I do think cargo-reader and
  transcript as their own crates were correct choices. The "domain" test was the criterion I was missing, good idea."
  (a47600b3 L172). So the reason "a domain of its own" is an agent's, adopted by the owner.
- I found no owner statement on any choice inside the crate: errors, field types, defaults, `[project]`, the workspace
  search or the patterns.

### Each behaviour: who had a problem?

| Behaviour | Where it came from | Did anyone suffer? |
| --- | --- | --- |
| A failing Cargo is an error | Claim 3 of the slice: "not as an empty graph". It follows the older rule for Git. | No incident with Cargo. The risk is real in `klarch changelog`, where an empty graph would mean "no changelogs". |
| A failure names the Cargo that ran | The message said `cargo` when `$CARGO` had run (01cf035ca). | Found in review. |
| A wrongly typed field is refused | The first version. | No incident. |
| `{ workspace = true, other = 1 }` inherits | The first version refused it. Cargo accepts it with a warning. Moving `declares` had therefore made the foreign-build check miss such a copy (01cf035ca, b4113ec02). | A regression, found by three reviewers. Nobody had such a manifest. |
| A manifest is read as written, no defaults | The agent's choice. Its reason is that defaults depend on Cargo's version: `version` became optional in 1.75. | No incident. The caller of `publish` does need to tell "absent" from "set". |
| `[project]` is read as `[package]` | The first version returned "no package". A reviewer measured that Cargo reports one (01cf035ca). | Nobody. No project with such a table is mentioned anywhere I looked. |
| The caller finds the workspace manifest | The agent's choice, so that reading touches no file. | See below. |
| Patterns follow gitignore as Cargo reads it | See below. | See below. |

**Finding the workspace manifest.** The search is in `model` (`inherited` in crates/knowledge/model/src/changelogs/crates.rs). Its first
version took the nearest `[workspace]` above the crate. Cargo uses the one `package.workspace` names, or the nearest that
does not exclude the crate. A reviewer working from Cargo's book found it (d0c56391 L1871), and e62dff3ac repaired it. The
lesson concerns `model`'s search. Keeping the reader free of files did not prevent the mistake or cause it.

**The `include` patterns** are the largest file, 693 of the crate's 1,794 lines of source, tests included. They serve one check: a
crate with a changelog must not leave it out of its package. An agent proposed it to replace an assertion of a test in
`xtask` (changelog plan, `arg-40`).

- The first matcher gave false findings: `include = []` was read as "nothing", and an escape or a trailing space as part of the
  name. The reader working from Cargo's book found 6 of 14 readings wrong (d0c56391 L1871). The rewrite compared 110 rows with `cargo package --list`
  (e62dff3ac).
- I found no occasion where the check caught a missing changelog, in this project or another.
- Nobody weighed asking Cargo itself with `cargo package --list`, or a library for gitignore patterns. The checker also judges staged and
  committed trees, where running Cargo is harder. That is my remark, not a recorded reason.
- Nobody weighed the published crates that read manifests or metadata. `cargo_metadata` appears once, when choosing a name.

**"No other crate may parse a `Cargo.toml`"** is an agent's rule, made on review (7f7c83af1). No incident supports it. Tests, `xtask`
and the release workflow are outside it, and `xtask` gained another reader today (9324fa767).

### What we learned about Cargo that cost effort

All with cargo 1.98.0. The grounding files hold them with commands, and I would keep them.

- A table with `workspace = true` inherits whatever else it holds. `workspace = false`, or a table without it, is refused.
- `[project]` still works without an edition and is refused under 2024. I repeated the first half.
- `cargo metadata` without a lock: `--locked --offline` exits 101 and writes nothing, `--offline` alone writes the lock.
- In a directory without a manifest, `cargo metadata` answers for the package that encloses it. This would have printed the wrong
  project's changelogs, so the command passes `--manifest-path` (c46fc310f).
- `include = []` means no `include`. `readme` and `license-file` are packaged whatever the patterns say. In `exclude`, a directory left out
  cannot be brought back with `!`.

### Current subjects against this evidence

| Subject | Supported? |
| --- | --- |
| `failed-cargo-is-an-error` | The behaviour, yes, by the general rule in `check`. It has no story of its own, and could be a sentence pointing there. |
| `a-field-is-refused-by-its-type` | The `workspace = true` case is a real regression caught in review. That judging combinations "would answer for the Cargo it was written for" is an agent's argument with no incident. A plain reason is enough: callers ask for single facts, and an `Ok` does not promise that Cargo accepts the manifest. |
| `a-manifest-is-read-as-written` | The fact about 1.75 is from Cargo's book. No incident. |
| `project-table-read-as-the-package` | Measured, but nobody needed it. A line in grounding and the code comment would do. Its two rivals are the first version of the code and a review's remark (3e12fe327). |
| `the-caller-finds-the-workspace-manifest` | Convenience for tests and callers. It leaves out the one mistake that happened, which a caller made. |
| `cargo-reader-crate` (root) | The domain reason has the owner's agreement. The passage weighing "default criteria" and "signals" is written to the old rules. |
| `tools-read-cargo-through-the-crate` (root) | An agent's rule. No support beyond convenience. |

The five subjects answer one reader's question: what may a caller conclude from what this crate returns? One subject could
hold them, with the two real mistakes as examples. The crate has no open issue.

## 2. testing

### Short answer

The owner asked for this crate, for two reasons: extension authors need published means to test, and mock projects should exist once when the
checker becomes several crates. Tests of the binary moved in when a constraint of the plan turned out false.
The owner has since called testing through the real binary "a significant architectural issue". Mock projects have hidden real gaps,
the largest being four days in which nearly all tests ran on a record format we were about to drop.

### How it came about

| When | What |
| --- | --- |
| Aug | Mock projects appear with the checker, inside thaum. |
| 30 Aug to 5 Sep | Test texts that look like citations are reported as ours. First they are reworded (5b20bc31b), then the checker stops reading strings of its own source (7441314e6). The exclusion narrows to the mock projects (9725e6cff). |
| 5 Sep | Every family of checks gets a planted defect (4df133a04). |
| 27 Sep | The checker leaves thaum with its own copies of the mocks. Thaum keeps those of its rules (c97e5da03). |
| 1 Oct | Mock tests become unit tests, "so they need no public item" (65a86ef73). An extension is first tested through the public API (345c8edb9). |
| 6 to 8 Oct | Thaum's suite pinned findings and text of our checker. The advice for extension tests follows (below). |
| 2 to 7 Nov | The checker is split. The owner asks for a shared crate, and the choice of 1 October is reversed (d04705b91). |
| 24 Nov | Tests stop filling `/tmp` (6b734a7e5, 664818ccc). |
| 7 Dec | Most tests of findings read values in process, no longer printed text (f3fb7206d and after). |
| 14 Dec | The owner questions the nested build. |
| 23 Dec | The mocks move to the current record format (4657aadfe, b1f4812ba). |

### Why the crate exists, in the owner's words (split plan, second hand)

- `arg-40`: "our mocking tools need to be published, because we support writing extensions, which needs the mocking tools
  publsished. It could be published as its own crate too, though."
- `arg-41`: "centralizing mock testing in one crate here might be meaningfull, to avoid duplication of mock projects in multiple
  crates that need them, or crates reaching into mock projects of others. This problem did not exists with the project as a single core crate,
  but it will surface under the split."
- `arg-37`: "there is value in moving integrated testing with mocks or similar out of unit tests, and sometimes out of the
  crate themselves, so that they focus on testing the actual public API, and not internals"
- `arg-62`, on the cost of rewriting tests: "I think that the cost of rewriting the mock tests to use the public API is a good thing. If the API does
  not exposes enough, we will see it clearly. This will drive us to improve this public API, and thus also benefit consumenrs who write extensions."
- `arg-102`, the limit: "If the test is trying to reach into an internal that would have no observable effect to a public consumer, then the
  test is in the wrong place and should not be an integrated test using mock proejcts."
- D2, on a dependency of its own for extension authors: "consumers should pull testing separately, I believe. It seems more natural to me." The agent had
  recommended the opposite. The review had found that the first agreed shape made a dependency cycle.

The hedges matter. "Might be meaningfull", "I believe". The record turned D2 into a ranking.

**Use today.** Thaum's rules extension is the only outside user I found (tools/rules-corpus/tests/mock_projects.rs there). The library re-exports
seven names from `check`.

### Why no crate depends on it

The harness and `cli` would have depended on each other (split plan, D2). The present subject calls this avoiding a cycle "as development guidance asks". The
owner had said that thaum's case for its testing crate "was a dev dependency cycle, but that does not apply here I think"
(`arg-38`, second hand). The cost named at the time was that a crate would build itself twice for its tests (`arg-18`, `arg-56`). Nobody reported
suffering from it.

### Why tests of the binary are here, and build it themselves

- The plan said that these tests had to stay in `cli`, "the one package where `CARGO_BIN_EXE_klarch` is set". The owner answered: "Q1 maybe thaum testing
  should also centralise the tests of cli that need mock projects." (integrated-tests.md, second hand). The agent then measured that a test can start Cargo
  and build the binary. The constraint was false and had gone to the owner unmeasured (retrospective 2026-11-07-knowledge-architect-integrated-tests, P2).
- The first version computed the path of the binary. With `CARGO_BUILD_TARGET` set, the tests ran an older binary and passed: a mutant survived 198 tests
  (64d050636). The path now comes from Cargo's own messages. A binary that does not build still reads as "caught" in a mutation run unless the run builds it first.
- The same review found that helpers running Git inherited `GIT_DIR` and `GIT_INDEX_FILE`. A suite started from a hook wrote into the
  outer repository's index (64d050636). Two parallel runs also broke each other's copies.
- **The owner's doubt, 14 December:** "The fact that we can't test in process and are forced to use the real binary IMO is a significant
  architectural issue from the way I see it. I'd consider improving on that. By having Cli::parse be a function, and cli::run pure. The binary would just be a
  shim around those functions and we would be able to either just trust it works (if its only a few simple function calls that are duplicated in a test case I guess
  we can trust it tbh), or just do a few smoke tests of the binray from the usual build from a separate "gate" of cargo x gate. This is more work though,
  not for this session. That would save a bit of test time already IMO." (79378b66 L2556)
- An issue holds this proposal. The design subject still argues that running in process "does not replace" the binary and does not mention the doubt. Since
  7 December the checker's commands return values, so part of its argument has gone. `Cli::parse()` is still in `main`.

**Costs measured** (79378b66 L2552, CI on Linux): the file with the nested build took 14.0 s, and 29.2 s with optimised crates. On Windows, most of
117 to 173 s went to starting processes (the issue's figures).

**External facts, repeated today with cargo 1.98.0** in two scratch packages: in another package `CARGO_BIN_EXE_<name>` is unset both when compiling and
when running, a dev-dependency does not build the binary, and `artifact = "bin"` requires `-Z bindeps`.

### Why the scaffold test is here

It writes a project with `init` and builds it. It moved from `xtask` when the owner drew the line by what a test needs, not by where its
project is stored (510bdb3ab, e6aa587b7, second hand).

- It is the slowest test. The owner: "I hardly see a way to improve on that tbh. Except running it only at release" (79378b66 L2556).
- It held about 890 MB in `/tmp` at its peak (f12cd479 L122). It now builds in the target directory.
- On 10 December crates.io yanked `serde` 1.0.229, and the test failed on every branch, since it builds offline without our lock (687552bf L3528). The repair
  moved our lock. The cause remains, and the issue is accurate.

### Why the test files are outside the checker's walk

The mocks are other projects with errors planted on purpose. That part is plain, and the owner said so: "The mocks should never be considered for
anything when the checks are running on the real knowledge architect project itself".

The test files are a different matter. Their strings look like citations, and the checker reads strings in code. After the move, `klarch` no longer linked this
crate, so its exemption for its own source did not cover them. Copied into the walk, the four files gave at least 50 findings, none a real citation. The owner
(integrated-tests.md, second hand):

> "Q3: take the easiest to implement solution here. I want to reopen a discussion later on whether literals in code should even ever be considered
> for linting and for anything else that is being scanned. This is just weird I think. No one would even try to reference entries with literals. I am not
> even sure why wee are doing that right now. Open this as a design issue"

So it is a stopgap by the owner's request. The subject says that the owner "ranked the cost of building a shape above its other costs", and drops the
doubt and the wish to reopen. The price is that nobody checks citations in the comments of these files. The review of 23 December found several stale comments
there (docs/plans/native-delegation/material/review/mocks-correctness.md, finding 5). The issue in `model` is still open. It says that thaum has a use for
reading strings, since its tests name rules there, and that two sessions of another project renamed code because of false findings.

### Advice for testing an extension

Thaum's mocks planted defects that our checker reports, so a change in our checks could fail its suite. The owner answered "Findings and core text"
when asked whether the ruling against testing upstream findings also covered printed text (thaum b782dedb, second hand). From that came the advice
in the crate documentation: plant only what your extension reports, and compare the set of findings, not a count (f9dbcc41b). The advice
did not reach two later sessions, so the setup text pointed to it.

A second trap from the same retrospective: a copy of a mock must carry the real version, since `"fixture"` is accepted only inside a library's directory.

On 7 December the owner asked that tests read findings as values: "The main way to assert that a Finding is present and hold the correct informations and repair
message in a mock project made for testing becomes to look at the list of Findings, and not to capture an stdout or similar." (a3408280 L5), later
"tests-read-the-list agreed" (L213).

### What the mocks hid

| What | How it was noticed |
| --- | --- |
| Two families of checks had no planted defect. The test meant to notice counted a list written by hand (4df133a04). | An agent looking for untested families |
| No mock declared a register of headings (635aca144). | Review |
| The table of planted defects compared only a total, so one lost finding and one gained cancelled out (fb7117c5f). | Review, with a mutation |
| `unsound` stops at an early phase, so nobody read its README, a copy of another mock's (a4a4a77da). | Review |
| **The mocks used a managed block in AGENTS.md that no release ever had.** They kept passing because the checker accepted it. 83 tests failed when it went (429ab06a0 and the issue deleted in 4657aadfe). | Removing the block |
| **All five mocks and the history project set `legacy-records` from 19 to 23 December** (a93779630 to 4657aadfe). Turning it off failed 233 of 491 tests. Many share one cause, the old files left in place, so this does not count separate repairs. | The block, then a trial |
| 250 unit tests had moved to the layout of 0.12.0 unnoticed (429ab06a0). | A fresh reader |
| **The conversion itself emptied a test.** It still passed and checked nothing. A second case, a listing with rows in a staged tree, had lost its only test (b1f4812ba). | A reader who broke the code on purpose |

The owner, on the block: "Okay that is a good argument against providing fallbacks to avoid migration. If our mock projects end up testing
legacy formats of the documentation due to agents negligence we'd be facing lots of risks" (c751a0e2 L4971), then "yes, convert the mocks right after both
PRs merge" (L5046). One lead left with the deleted issue: "Ask of any setting that opens a migration window which mock covers a project
without it." The principle `migration-by-hand` in docs/principles.md tells the story and gives the general advice, without this check. No subject of `testing` mentions it.

Two environment traps belong here too. A copy outside a Git repository walks no files, so every test over it passes for the wrong reason (support/mod.rs
says so). Copies and other test directories filled `/tmp` until it had no inodes left, and a mutation run read a failed build as "caught" (the issue closed by
664818ccc). The owner: "the project should try to cleanup what it writes to tmp whenever it can" (f12cd479 L4), and later "the tmp test directory thing should
probably be a principle" (codex L89230).

### Building small projects in code

The owner agreed that this "would be fairly useful for testing" (codex L3786) and then limited it: "I am not certain of the applicablity of this endeavour
and of its feasibility. It does feel useful right now. Otherwise I think there is little purpose of this builder over a mock project in the tree." (codex L44566). The doubt
is in no subject.

The owner also doubts the number of tests: "overall the requirement of testing claims tend to produce excessive tests I believe" (codex L42361), and "the
test suite should not be expected to have exactly one test per possible mutation" (codex L88645). Comments in this crate still list exact source edits.

### Current subjects against this evidence

| Subject | Supported? |
| --- | --- |
| `binary-tests-in-testing` | The line, by what a test needs, is the owner's at second hand. The paragraphs on choosing a mock are useful and buried. The "rival" paragraph is an agent's. The true reason is missing: one home for the mocks, and the owner's proposal. |
| `nested-cargo-builds-the-binary` | The Cargo facts hold. The argument against running in process is partly out of date and omits the owner's objection. The three failures of 64d050636 are missing. |
| `test-files-outside-the-walk` | The row, yes. "The owner ranked" is wrong in tone: it was a stopgap with a doubt. |
| `testing-crate` (root) | Both reasons are the owner's. The weighing of criteria is written to the old rules. |
| `mock-projects-in-one-crate` (root) | Yes, the owner's `arg-41`. |
| `no-crate-depends-on-testing` (root) | A real cycle in one proposed shape. As a general ban, an agent's rule held by a test. |

**Open issues.**

| Issue | State |
| --- | --- |
| `a-test-of-what-klarch-does-runs-the-built-binary` | Holds. It comes from the owner, but omits "a significant architectural issue". |
| `a-withdrawn-dependency-fails-the-scaffold-test` | Holds. A real failure of CI. |
| `binary-rs-is-past-one-read`, `checks-over-mocks-rs-is-past-one-read` | The first quotes 10,979 lines and 268 tests. The file now has 2,895 lines and 88 tests, so its figures are out of date. Both come from an agent's rule on file size. |

## What nobody weighed

- Existing crates for reading Cargo, or a gitignore library, against our own.
- Whether the check on `include` is worth its matcher.
- Keeping the tests in `crates/cli/tests`, where Cargo provides the binary, once the mocks have one home anyway. The two shapes compared both kept the mocks in `testing`. crates-today.md raises it.
- How a mock says which version of the record format it stands for. The current remedy is a helper that opens the old format in a copy.

## What I examined, and gaps

- Transcripts: owner lines matching test, mock, fixture, cargo and related words in all projects, then the surrounding exchange. Agent lines only for a few
  terms. Subagent files were not searched.
- Git: all commits on both crates, their plans, the milestone documents, deleted issues, thaum's commits on its mocks.
- Retrospectives of both slices and every line in the archive naming a mock.
- Not found: the exchange of 2 to 7 November itself, so I could not check the second-hand quotations or their questions. I do not know who first added the mocks in August or
  why, beyond their commits.
- I ran no test suite. The trial packages are in `binexe/` beside this file.
- I opened the current design and issues after the plans, commits and most transcripts, but saw titles earlier in commit messages.

## Questions for the owner

1. **Do you still want most tests of `klarch` to run in process, with a few smoke tests of the binary?** I recommend recording it as the
   intended direction and describing the nested build as the present means. The subject now argues the opposite.
2. **Is the check that a package includes its changelog worth a matcher of Cargo's patterns?** It has caught nothing I could find. I recommend keeping it, since it is
   written and measured, and not extending it. Dropping it would remove about 700 lines.
