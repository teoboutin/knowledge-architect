# cargo-reader and testing, as they behave today

Revision 767ec17aa, pool slot 18, cargo 1.98.0 (797e8a9bc 2026-08-05), Linux, 24 December 2026.
The machine was busy (load 40 to 70), so times are indications. CPU seconds are steadier than wall time.

**Questions.** Who uses crates/cargo-reader and what would they get wrong without it? Does the suite in
crates/testing notice the mistakes that matter, at a reasonable cost?

I opened the two design files last. "Observed" means I ran it. "Read" means I only read the code or a text.

---

# Section 1. cargo-reader

## Short answer

Three crates use it, for four purposes. Two purposes matter to users: finding which crates hold a
changelog, and showing a project what changed in its dependencies. Without it, inherited fields, the
workspace lookup and an unpublished crate would be read wrongly, or each caller would parse TOML itself.
About half of its code answers a general question that is only ever asked about one file name.

## Who calls it (read, complete search of crates/ and tools/)

| Caller | What it uses | What goes wrong without it |
| --- | --- | --- |
| `crates/knowledge/model/src/changelogs/crates.rs` | `read_manifest`, `Package::inherit` | `check`, `generate`, `commits` and the history commands could not tell which components are published crates. They also read trees from Git objects, where `cargo metadata` cannot run. |
| `crates/knowledge/check/src/check/changelog/include.rs` | `include_matches`, `exclude_matches` | A crate could be published without its CHANGELOG.md. Cargo does not warn. Its users would then see "cannot be read" from `klarch changelog`. |
| `crates/knowledge/query/src/changelog.rs` | `run_metadata` | `klarch changelog` would have no list of dependencies or of where Cargo unpacked them. |
| `crates/knowledge/check/src/build_origin.rs` | `read_manifest`, for the package name alone | The refusal of a binary built from another checkout. A direct TOML lookup of `package.name` would do almost as well. |

`crates/cli/src/main.rs` only registers the crate as a linked library. The first two rows matter only to a
project that declares `[changelog]`. xtask, gates and mutate do not use the crate. The release workflow runs
`cargo metadata` with jq by itself.

**Actual use.** The transcripts on this machine hold one real upgrade of another project that ran
`cargo klarch changelog knowledge-architect --from 0.10.0` (session 98cff759, line 83). The other hits I
looked at are development of the command, reviews and quotations of its README.

**Is a separate crate needed?** `check` and `query` both depend on `model` already, so these modules could live
there. Being a crate costs a README, a crates.io page, a changelog, a design register and a row in `main.rs` and in
two test lists. I found no user who would notice the difference. That is an inference, not a recommendation to move it.

## Compared with Cargo

**Manifests: 25 cases (observed, `manifests.py`).** Types, inheritance, `[project]`, a byte order mark, CRLF and TOML 1.1
syntax agree. The reader accepts seven manifests that Cargo refuses: `publish = true` without a version, a version
that is no version ("one", "1.0"), an invalid or empty name, `[project]` under edition 2024 and a field
inherited where the workspace lacks it. The documentation says that an `Ok` does not mean Cargo accepts the manifest,
and `inherit` reports the last case. I found no harm in the others, since Cargo itself then refuses to build.

**Patterns: 4,500 random lists against `cargo package --list` (observed, `patterns.py`).**

| Lists | Differences |
| --- | --- |
| 1,500 built only from patterns people write | 0 |
| 1,500 with odd fragments | 17 |
| 1,500 with odd fragments, in a Git repository | 29 |

Two causes, both confirmed:

1. **A bracket can match `/` in Cargo.** `/docs[!x]CHANGELOG.md` and `/docs[/]CHANGELOG.md` package
   `docs/CHANGELOG.md`. Our matcher says no.
2. **Cargo refuses an unclosed bracket that holds a bad range**, such as `[a-*`. We take the `[` as a plain character.

Neither can produce a wrong finding today. The first needs a path with a slash, and we only ask about
`CHANGELOG.md`. In the second, `cargo package` fails loudly by itself.

**Workspaces (observed).** A virtual workspace, a member directory, `members = ["crates/*"]`, inherited `version` and
`include` work, both through the library and through `klarch check`. A missing inherited `publish` gives a finding
that names the key.

**A failing Cargo (observed).** No lock file, no manifest, a broken manifest, a missing program, an unknown toolchain and a
program that prints nothing each give an error with the reason. Two messages mislead:

- A directory that does not exist reads "`cargo metadata` did not start: No such file". That blames Cargo. No caller can reach it today.
- `klarch changelog` ends every Cargo failure with "where the pin was just edited, run `cargo fetch` first". It says so
  after a syntax error in a Cargo.toml too.

**Offline (observed).** `--locked --offline` writes no lock and says how to get one. A root without Cargo.toml is refused
with a clear sentence.

## Defects, most consequential first

1. **The promise that `klarch changelog` reaches no network is tested by nothing.** I removed `--offline` in
   `crates/knowledge/query/src/changelog.rs` and all suites of testing, check, model, query and cargo-reader passed.
   crates/cli/README.md makes the promise. Removing `--locked` is caught.
2. **Users are not told about the command where the README says they are.** crates/cli/README.md and the comment on
   `changelog()` say that the pin move in setup guidance runs it. The setup reference does not contain the
   word "changelog" at all. Only the message that refuses another version names the command
   (`crates/knowledge/check/src/commands/mod.rs`, line 258).
3. **The grounding is wrong about brackets.** `grounding@cargo-reader@file-patterns` says that `*`, `?` and `[]` "match no `/`".
   The Cargo book says so of `*` and `?` only, and Cargo behaves otherwise. The comment on `Token::Class` repeats it,
   and the README says the match is "as `cargo package --list` lists the package's files".

## Code nobody needs

- **`Graph`, `Node`, `root` and `dependencies` are public and no caller reads them.** `graph` is used once inside the
  crate, to filter packages that Cargo was measured never to add. The branch for `--no-deps` has no caller either.
- **`include.rs` has 693 lines, about half of them tests.** It is a full gitignore matcher for one name at the package
  root. The loop over directories in `exclude_matches` never runs. Two simpler routes exist: match that one name, or
  use the `ignore` crate, which Cargo uses. The second adds dependencies to a published crate. I did not measure how many.
- **`repository` of a manifest is read only to notice that it is inherited.** `klarch changelog` takes the repository from `cargo metadata`.

## Its grounding

It is used: every subject is cited from code or from a design. What I ran again held, namely the types of fields, inheritance, `[project]`,
`--locked` with and without a lock, exit 101 outside a project, `root` in a virtual workspace, and unclosed or refused
patterns except as above. The quotations I compared with the book shipped with 1.98.0 are faithful. I did not run again
the network cases with `itoa` or the pin-change case.

Some facts serve no code: what `root` holds with and without `--manifest-path`, `--no-deps`, and `"publish": []` for xtask.

## Its tests

Section 2 lists all the mutations. Those of this area: `CARGO` ignored, an inherited readme not
rebased, a crate's own readme not counted, `publish = []` taken as published, the changelog run unlocked. Each is caught by exactly one
test. Only the network one survived. `tests/this_repository.rs` pins our own naming scheme and our own version. It would fail when we rename a crate, which is no
defect of the reader. The inline tests already cover inheritance.

There is no open issue for this component.

## Its current design (opened last)

- **False:** nothing I could show false about behaviour.
- **Describes nothing useful:** four of five subjects repeat that items are "named in prose" because of an issue about Rust
  names. The rivals (an empty answer on failure, applying Cargo's defaults) have no named user.
- **Left open:** who uses the crate; why we match patterns ourselves, which is its largest part; why we read manifests
  by hand instead of asking `cargo metadata` (trees in Git objects); why `CARGO` is preferred over the path; what offline and locked mean for a user.

---

# Section 2. testing

## Short answer

**Yes, the suite notices what matters, and its running time is fine except for one test.** 20 of 21 mutations were
caught. One test uses about three quarters of the processor time of the whole workspace, and two lines can halve it.
The real cost is reading: 24,000 lines, with groups of tests that state the same thing twice. Some mock files can be deleted
without any test noticing, because the tests that rely on them only ask that nothing is reported.

## What it is for

It is two things in one crate. The published part is 86 lines that re-export `foundation`, `run_with` and their types
for authors of extensions. The rest is our own integration suite with five mock projects, never published.

## Where the time goes (observed, `time-tests.sh`, `workspace.log`)

The whole workspace, already built: 41 s wall, 254 s of processor time, on 32 threads.

| Test file | Wall | Processor (user) |
| --- | --- | --- |
| scaffold.rs | 16 to 34 s | 190 s |
| check_outcome.rs | 1.3 to 3.7 s | 22 s |
| binary.rs | 1.7 to 5.7 s | 13 s |
| transcript.rs | 2.4 to 2.7 s | 8 s |
| foundations.rs | 0.7 to 2.3 s | 7 s |
| extension_api.rs | 0.9 to 2.7 s | 5 s |
| the 21 others | under 1.5 s each | 16 s together |

`a_project_written_by_init_rust_builds_and_checks` builds a new project in release mode, because the `klarch` and `x` aliases do.
Setting `CARGO_PROFILE_RELEASE_OPT_LEVEL=0` for that build took it from about 250 s of processor time to 110 s, measured twice each
and including the build of the test, and from 28 to 34 s of wall to 15 to 17 s. The test still passes.

I did not measure Windows. The issue on running the built binary gives 117 to 173 s there, from before most tests moved to the library.

## Does it notice mistakes? (observed, `mutants.py`, `mutants.txt`, `mutants-2.txt`)

I ran the suites of testing, check, model, query and cargo-reader, without the scaffold build.

| Mutation | Failing tests |
| --- | --- |
| the references check drops its findings | 57 |
| the lists check drops its findings | 3 |
| the agents check drops its findings | 7 |
| phase 2 never stops a run | 53 |
| Rust files not walked | 14 |
| `commits` exits 0 on a failure | 14 |
| `commits` swaps passed and failed | 4 |
| **`commits` prints no finding** | **3, all in legacy_installation.rs** |
| the verdict line counts one too many | 10 |
| an extension's findings dropped | 3 |
| an extension's generated files ignored | 6 |
| an extension not asked about a message | 1 |
| any pinned version accepted | 6 |
| a foreign build never refused | 9 |
| a wrong directory for one linked library | 1 |
| `klarch changelog` without `--locked` | 1 |
| **`klarch changelog` without `--offline`** | **0** |
| `CARGO` ignored; inherited readme not rebased; own readme not counted; `publish = []` published | 1 each |

**One gap is waiting to open.** Nothing in binary.rs notices when `commits` prints no finding. Only
legacy_installation.rs does. By its name and purpose that file is a candidate to leave with the legacy support
(`issue@model@retiring-legacy-records`). Move that assertion first.

## Can a mock pass while checking nothing?

**An empty or ignored mock cannot (observed).** With the mock ignored by Git, `foundation` stops, since README and goals are missing.
Outside a repository, building the model fails with Git's message. The comment on `Sandbox` still says that such a copy "walks
nothing and every test over it passes for the wrong reason". That is no longer true.

**A single file can (observed, `mock-files.sh`).** I deleted each of the 184 mock files in turn and ran 17 test files. For 156, a test
failed. For 28, nobody noticed:

| Files | Why nobody notices | What to do |
| --- | --- | --- |
| `planted/free/all-placeholder.md`, `entries-placeholder.md`, `planted/docs/open-issues/a-well-formed-one.md` | Their tests assert that the file has no finding. A missing file has none. | Assert that the file was walked. |
| nine files under `material/` (dirhome 5, planted 1, unsound 3), `unsound/.../a-slice-file.md`, `planted/CHANGELOG.md` | They hold text that must not be reported. Same weakness. | One assertion that they exist in the tree and are absent from the walk. |
| three issue files and the issue README of `unsound` | Identical copies of those in `dirhome`. No test reads them there. | Remove. |
| `unsound/docs/goals/one-goal.md`, `unsound/docs/plans/README.md`, `unsound/.../a-defective-plan/a-step/README.md`, `unsound/.gitignore`, the README of `unsound`'s component issues, and in `planted` two READMEs of `agent-config`, two issue READMEs and one widget issue | Filler that keeps the project plausible. | Remove, or say what they are for. |

No whole mock is unused. All five have several users.

The same weakness exists by line number. `a_hash_slug_span_and_a_bare_entry_number_are_read_by_no_check` asserts that lines 17, 19 and
21 have no finding, and would pass if those lines were blank (read, not tried).

## Tests that repeat each other

1. **`checks_over_mocks.rs` states the planted findings twice.** `every_check_has_a_row_and_the_run_is_their_sum` compares the whole
   run with the table `PLANTED`, exactly. About ten later tests, from `a_reference_whose_id_the_anchor_does_not_define_is_reported` to
   `every_shape_a_file_register_asserts_has_a_planted_defect`, compare single lines of the same run with the same findings written out again.
   They cannot fail while the first passes. They cost about 230 lines and two edits for each change. They do give a failure a name. A
   comment on the table rows could do that.
2. **21 tests have a twin with the same name** in binary.rs and in check_outcome/. They arose when the checks moved to the library. The twin in
   binary.rs keeps only the exit code and the verdict line. Ten of them concern `commits`, and one mutation of the exit
   code makes them fail together. The code derives both from the outcome in one function
   (`commits` in `crates/knowledge/check/src/commands/render.rs`). Two tests would be enough: one range with unequal counts that also looks for a
   printed finding, and one empty range.
3. **Six tests of the refusal of a foreign build are one table.** They seed one crate each, `history` twice. One loop over
   the linked libraries says it all.

## Tests that pin incidental text

- `the_ci_workflow_a_project_is_shown_runs_on_every_pull_request_on_linux` compares ci.yml line by line with a copy of itself. The
  neighbouring test already parses the flags. Any wording change needs two edits. What matters is the name `check`, the trigger and the flags.
- `a_tree_holding_the_tool_at_another_path_than_the_binarys_is_refused` pins the whole `cargo clean -p ...` command with eleven packages in order.
- `the_binary_names_the_checker_s_directories_and_counts_the_files_under_them` pins the same list as directories, in order. The issue on binary.rs records
  that both had to be edited for each new crate.
- `extension_refusals.rs` compares a whole message, which our own crate documentation tells authors never to do.

196 lines of the test files mention a mutation. The process notes explain why: old instructions asked for them.

## The published crate, tried as an extension's author

I wrote a small extension and followed the example of the crate documentation word for word. The example compiles and works. The
way to a mock is where an author gets stuck.

1. **The documentation does not say what a mock must contain.** A manifest with a name fails for lack of `components`, then of `walk`, then
   for a missing README and goals, then for the design map. Each message is clear, but there are five attempts. The command
   `klarch init --docs-only --name a-mock a-mock` does it at once, in 57 files. The documentation does not mention it.
2. **The example cannot stay green across an upgrade.** It ends with `assert!(report.findings.is_empty())`. A mock without the handbook gets
   findings of the `agents` check. A mock with it holds generated pages, and changing one page gives a finding of the `generated` check. So each
   release that changes a method breaks the author's test with nothing wrong in their extension. That is
   exactly what the documentation warns against. Our own tests avoid it with `mocks::publish`, which authors do not have. (The two findings
   are observed. The upgrade itself is inferred.)
3. **What works:** a mock of four files (manifest, README, goals, design map) that passes phases 1 to 3, and a test that keeps only the
   findings with `finding.custom().is_some()`. I ran this and it passes. The example could be changed to it.
4. **244 findings** appear in the author's own project if they forget to exclude the mock. The documentation does mention that row.

Useful as it stands: another version of the crate is excluded by the exact pin, and a mock that Git ignores fails loudly.

## How to divide the two long files

Both are still too long for one reading: binary.rs has 2,895 lines and 122 KB with 88 tests, checks_over_mocks.rs has 2,039 lines and 87 KB with 33 tests.

**First remove, then divide.** The repetitions above are about 230 lines in one file and 400 to 500 in the other (estimate).
Keep one test program per file name and put modules below it with `#[path]`, as check_outcome.rs and transcript.rs do. Each separate
file in tests/ is a program of its own, which links again and starts its own Cargo to build `klarch`.

| binary.rs becomes | Tests today | Lines today |
| --- | --- | --- |
| `binary/show.rs`: `show` and `id` | 14 | 737 |
| `binary/commits.rs` | 15 | 470, about 120 after removal |
| `binary/writing.rs`: `--fix`, `--staged`, `generate`, the commit hook | 11 | 317 |
| `binary/refusals.rs`: foreign build, version | 11 | 263 |
| `binary/anchors.rs` | 10 | 245 |
| `binary/listings.rs`: `issues`, `tripwires` | 5 | 198 |
| `binary/process.rs`: closed output, no Git, environment, arguments | 22 | 631 |

I grouped by test name, so a few tests may belong elsewhere. A person changing one command would then open one file under 750 lines. `tripwires` could leave with the legacy support.

| checks_over_mocks.rs becomes | Lines today |
| --- | --- |
| `planted.rs`: the table, its helpers and the one whole comparison | about 950 |
| `generated.rs`: stale, edited and missing files, the migration window | about 330 |
| `citation_free.rs`: the levels of `[walk.citation-free]` | about 330 |

The table is data that people look up rather than read. It does not need to be divided further.

## Open issues

| Issue | Still true? | Worth keeping? |
| --- | --- | --- |
| binary-rs-is-past-one-read | Yes | Replace it by the division above. 1,272 words, most of them instances of nobody dividing the file. |
| checks-over-mocks-rs-is-past-one-read | Yes | Same, 383 words. |
| a-withdrawn-dependency-fails-the-scaffold-test | The cause is still there: the new project has no lock file. I did not simulate a withdrawn version. | Yes, until repaired. The first lead works: with our Cargo.lock copied into the project, the test builds offline and passes. |
| a-test-of-what-klarch-does-runs-the-built-binary | Partly. Parsing is still in `main` and output still goes to stdout. | Weak. Most of these tests have moved since. The remaining 88 take 2 to 6 s here. Only a Windows measurement could justify it. |

## Its current design (opened last)

- **False today:** "Read CURRENT and PLANTED": there is no `CURRENT`. "Missing and stale indexes are deliberate": no index is generated any more, only a stale changelog is.
- **Describes nothing a reader needs:** the ranking of three ways to exclude the test files by "cost of building a shape", and the rival in which `cli` depends on this crate.
- **Buried:** the useful part, which mock to use for what and how to stage a change, opens a subject about where tests sit.
- **Left open:** what an extension's author must put in a mock and how to survive an upgrade; when a test belongs in the binary and when in the library; why one test builds a whole project;
  how to write a test that something is *not* reported; which mock files are deliberate.

---

# What I could not establish

- Times on Windows and macOS.
- Whether the one known project with an extension meets the upgrade problem. I did not look into other projects.
- The mock file deletions ran 17 of the 27 test files, those that read the mocks most. A file marked unnoticed could matter to one of the others.
- One probe with a toolchain that does not exist made rustup ask static.rust-lang.org for it. It carried nothing of the project.

# Files beside this report

`manifests.py`, `patterns.py`, `quotes.py` (compare with Cargo and its book), `probe/` (calls the library), `mutants.py`, `mock-files.sh`,
`time-tests.sh`, `author/` (the trial extension), and their outputs `mutants*.txt`, `mock-files-*.txt`, `times/`, `workspace.log`.
