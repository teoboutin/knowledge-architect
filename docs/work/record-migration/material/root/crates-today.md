# How the crates divide the work today, and what users of the packages can rely on

Examined: dcabc64d0 in slot 4, on Linux, with Cargo 1.98.0. Builds used 6 jobs on a machine of 32 threads that
other agents shared, with no compiler cache, so read the times as orders of magnitude.

Question given: how do the crates divide the work today, what does each boundary give someone who changes the code,
and what can users of the published packages really rely on? The two design pages were opened last (section 9).

Files beside this one: `rebuild.sh/.txt` (touch a file), `edit.sh/.txt` (add a function), `cochange.py/.txt`,
`package.txt`, `tests.txt`, `unnoticed.txt`, `in.sh` (runs a trial with `trial/` mounted at /mnt, so no parent
directory holds a Cargo.toml), `trial/consumer` (scaffold plus extension), `trial/nested`, `shared/`.

## 1. Main conclusions

1. **Three boundaries carry real weight.** `git` below everything, `gates` outside the checker, and `xtask`
   unpublished. `transcript`, `worktree-pool` and `history` are separate subjects that need only `git`.
2. **Build time is no argument for the division.** After an edit in any crate, `klarch` rebuilds in 0.4 to 1.1 s
   in dev and 2 to 10 s in release. I did not measure a merged version.
3. **Some crates could merge with little lost**: `cargo-reader` into `model`, `testing`'s 3 lines of code into `cli`,
   `create` into `cli`. Each split costs a published package.
4. **`model` and `check` change together more than apart.** 87 of the 151 commits that changed code in `model` also
   changed `check`.
5. **The clap layer copies every option by hand.** The public `*Args` structs then make each new option a
   breaking change, for callers I could not find.
6. **The record says the hand mutation is no command of `klarch`. It has been one since 83cb6a8e9 (19 December).**
   Three subjects argue from the old state.
7. **Few rules about the division are enforced.** I broke three at once and all tests passed (section 5).

## 2. Each crate

"Together" counts commits since 24 October that changed non-comment lines in `src` (`cochange.txt`, 523 commits). A
squashed or wide commit counts once. "Alone" means no other current crate changed in it.

| Crate | Purpose | Called by | Alone | What a merge into its neighbour would lose |
| --- | --- | --- | ---: | --- |
| `git` | Runs git and says what it answered | model, check, query, create, transcript, worktree-pool, history, gates, cli | 38% | Much. It has no dependency at all. In `model`, the pool, history, transcript and gates would pull in the parsers. |
| `cargo-reader` | Reads Cargo.toml and `cargo metadata` | model, check, query. cli only names its directory. | 2 of 4 | Almost nothing. Every caller already depends on `model`. It changed 4 times in two months. |
| `model` | Reads a project and resolves references | check, query, create, cli | 33% | `query` could no longer be shown to run no check. |
| `check` | Judges the model, holds the extension API and `generate` | create, testing, cli | 41% | See `model`. |
| `query` | `show`, `issues`, `anchors`, `id`, `partition`, `changelog` | cli | 39% | In `check`: the guarantee above. Nothing else. |
| `methodology` | Handbook text and its assembly | check, create | 43% | In `check`: little for a build. It is a distinct activity, which a component without a crate would also show. |
| `create` | `init`, `new-component`, `setup` | cli | 17% | In `cli`: nothing I could find. `cli` links it already. |
| `transcript` | Reads harness sessions | cli. xtask includes three of its files. | 49% | A separate subject with its own dependencies. It is the clearest split after `git`. |
| `worktree-pool` | Slots, scratch, feature worktrees | cli | 42% | With `history`: only the separation of two subjects. With `query` or `check`: independence from the parsers. |
| `history` | Rewrites a branch | cli | 33% | As above |
| `cli` | The program, clap declarations, the public library | the binary, xtask, consumers | 25% | It has to sit on top. |
| `testing` | Re-exports 7 names of `check::run`. Its `tests/` hold 492 tests. | extension authors | - | In `cli`: nothing for users, one version to pin less. See below. |
| `gates` | Runs a project's gates | xtask, consumers | 5 of 14 | In `klarch`: gates could not report a broken manifest, unless exempted as `mutate` is. |
| `mutate` | Applies one mutation and restores | cli, xtask, consumers | 7 of 10 | In `cli`: use as a library alone. Local consumers call only `run`. |
| `xtask` | This repository's own commands | nobody | 29% | Publishing would expose them. It must also stay out of the dev build that the gates replace. |

**`testing`.** `CARGO_BIN_EXE_klarch` exists only in the package that owns the binary. Because the tests sit elsewhere, each
test file starts a nested `cargo build` (tests/support/mod.rs:29). In crates/cli/tests they would not need it.

**xtask pays for one string.** It depends on the whole program for `MANIFEST_NAME`. The comment in its gates.rs says
this "costs nothing". A cold release build of `cargo x` took 18.2 s, and 6.2 s with the constant written out. Any
change to a crate of `klarch` also rebuilds `cargo x`. The example that compiles the scaffold needs only a dev-dependency.

### What a change rebuilds

Crates compiled / seconds, after adding one public function (`edit.txt`).

| Edited | klarch, dev | all tests, no run | klarch, release |
| --- | --- | --- | --- |
| git | 9 / 1.1 | 12 / 3.3 | 9 / 10.2 |
| cargo-reader | 6 / 1.0 | 8 / 2.5 | 6 / 8.4 |
| model | 5 / 0.9 | 7 / 2.6 | 5 / 8.2 |
| check | 3 / 0.6 | 5 / 2.3 | 3 / 4.1 |
| query, transcript, history | 2 / 0.5 | 4 / 2.0 | 2 / 2.1 to 2.6 |
| cli | 1 / 0.4 | 3 / 1.9 | 1 / 1.7 |

From nothing, `klarch` took 15 s in dev. The whole test suite ran in 30 s.

## 3. Three real changes, followed through the crates

**A flag, `transcript show --conversation` (33abe4c84).** One boolean is declared in `cli`, copied to `ShowOptions`, documented
in both places, then added to four test literals. The boundary added work only. The unit test
`show_converts_every_field` sets every flag to true. I swapped `tools` and `full` in the conversion and it passed.
Eight tests of `testing/tests/transcript` caught it. `gates` and `mutate` declare clap in the library and copy nothing.

**A required description per component (19f491efc).** 38 files in 8 components. `model` parsed it once and `check`, `query` and
`create` used the result, so the boundary helped there. `init` needed two layers: `InitArgs.components` is a flat list
of strings that `cli` pairs up again, with a refusal for library callers who pass an odd number.

**A rewrite that must stop (0cc2add67).** The repair is in `git`, and `history` turned it into a refusal. `worktree-pool` changed in the same
commit for another defect. The boundary helped: the pool and `history` share one way to ask git, and neither built the checker.

## 4. What users of the packages may depend on

I wrote an extension with a manifest table, a check, a commit message rule and a generated file, from the crate
documentation, and a test with `knowledge-architect-testing`. The documented `main` compiled unchanged. My one compile error was
calling the field `Document::parsed` as a method. Everything worked, including `commits`.
thaum's extension at 80693b4d (`rules-corpus`, all targets) also compiles against today's sources. I did not run its tests.

| May rely on | Told where | Could wrongly assume |
| --- | --- | --- |
| Commands, options, exit codes 0, 1, 2 | README of `cli`, not on the crates.io page | That 2 means nothing was written. A closed stdout also gives 2, after a write. |
| The last line, `PASSED: no findings` or `FAILED: n finding(s) above` | README of `check` in the repository, and the design page | That finding lines or `--json` are stable. `worktree take --json` is documented with its shape and no warning. |
| `knowledge_architect::…` | docs.rs, which defers to `path@cli@tests/public_paths.rs`, a file no package ships | That a reachable item is supported, or a listed one is all there is |
| `Finding` through its methods, and `Custom` | docs of `testing`, for tests | That other variants are stable. thaum's tests match `ModelFinding::Manifest(_)` twice. |
| `gates`, `mutate`, `testing` as libraries | docs.rs says "Part of the consumer interface" | That their versions are compared with the checker's. Nothing does. |
| Internal crates: nothing | docs.rs of each. The crates.io pages say a project does not name them, not that the API may change in any release. | |

- **The program pins itself.** A manifest that asks for 0.11.0 is refused with exit 2 and the steps to move. `mutate` skips this check and ran.
- **Extension and scaffold do not meet.** With `[units]` in the manifest, `cargo klarch check` of the scaffold fails until
  xtask registers the extension too. The message is good. The handbook's setup page says a custom binary passes its extensions to `Embedding::dispatch`. The library documentation shows a separate binary and does not mention the scaffold's xtask.
- **Packages build.** `cargo package --workspace --exclude xtask --offline` packaged and compiled all 14. Each ships `src`, two licences,
  README, CRATES-IO, changelog and Cargo's four files, 10 to 61 files, at most 1.3 MiB unpacked.

### Non-exhaustive types

Four types carry the attribute, as documented: `cli::Command`, `Inputs`, `ExtensionReport`, `Resolution`. The argument structs inside
`Command` do not. The changelog of `cli` has seven "Migration, major" entries because an `*Args` struct gained a field.
thaum, rootpoint, ventus and our scaffold never name one of those structs.

### Public items nobody outside uses

Compared by name with those three projects and the scaffold, so a same-named local item counts as a use.

- 47 of the 93 names in `public_paths.rs` are unused outside. 31 are argument structs, verbs and their value types. `locate_typed` and `history_without_manifest` serve
  only the older entry that `Embedding::dispatch` replaced.
- `query::audit_inventory` has no caller since the worker manager left. With its tests and page it is 333 lines.
- `ReverseIndex` and `ReverseLookup` are exported from `query` and used only inside it.
- 15 finding families of `check` are public for the tests in `testing` alone.
- Two argument types cannot be named through the facade: `Version` in `ChangelogArgs`, and `DesignTag` in `ShowArgs`.
  A caller has to depend on `model`, which we tell them not to do. `cli::MigrationAction` is public and missing from the list.

## 5. Rules, enforcement and repetition

**Rules nothing enforces.** I gave `query` an inexact pin on `git`, removed its lints, and made `history` depend on `model`. All tests
passed (`unnoticed.txt`). Separately, clippy with `-D warnings` passed after the first two.

| Rule | What happens if broken |
| --- | --- |
| Git tools stand alone | Not noticed |
| Exact versions between crates | Not noticed. A release could then mix versions. |
| Every crate takes the workspace lints | Not noticed, so `unsafe` and `eprintln!` become possible there |
| Stdout only through the writer | `println!` in `query` passes clippy. Only stderr has a lint. |
| No unused public item | `unreachable_pub` sees only unreachable ones. `gates` and `mutate` lack it. |
| Only `git` runs git | `mutate` runs it itself, in run.rs:618 and harness.rs:419 |

**Enforcement of little use.** `dependency_rules.rs` checks that nobody depends on `testing`, where the mistake would do little harm. It leaves out the direction of the Git tools.

**Repeated because of a boundary**
- The stdout writer: 5 copies (`check`, `query`, `transcript`, `worktree-pool`, `history`) and a macro in `create`. All five already depend on `git`.
- The day-to-date calculation, in worktree-pool/src/time.rs and history/src/utc.rs.
- `link_file` in 5 places and `link_dir` in 5, `implied_directories` in 2, path respelling for Windows in 2.
- `component_dir`, `CRATE_DIR` and `PACKAGE` in 11 libraries, listed again in main.rs. The check of the checkout variable stands in 25 files.
- The list of crates to publish: twice in release.yml, and again in the workflow test.
- Three files of `transcript` compile twice, once inside xtask, which repeats their dependencies.

## 6. Tests that check something nobody would notice

| Test | Why |
| --- | --- |
| Eight tests in cli/src/cli/mod.rs: `show_refuses_the_same_combinations…`, and the `run_refuses_…` tests except `run_refuses_init` | They build argument values that clap refuses. No caller I found builds one. I deleted the 18 lines they protect and only these eight failed. Keep `run_refuses_init`: a binary can really make that mistake. |
| `show_converts_every_field` | Passes with two options swapped. Others catch it. |
| `the_binary_names_the_checker_s_directories_and_counts_the_files_under_them` | Pins a diagnostic line with 12 paths, and runs over the whole repository. |
| The exact 12-package `cargo clean` line in `a_tree_holding_the_tool_at_another_path…` | Keep the refusal and drop the list. `a_tree_holding_a_linked_library_…` covers each crate. |
| `a_type_the_model_crate_holds_is_one_type_across_the_crates`, twice | Can fail only if a re-export becomes a new type, which other code would refuse to compile. |
| `public_paths.rs`, for the argument types | Protects names nobody uses. Useful for the rest. |

The workflow tests compare whole files, so every edit of a workflow is made twice. I did not judge whether that has caught a mistake.

Worth keeping: `package_include` (a crate with no list would ship its fixtures), the closed-stdout tests, `extension_api`.

## 7. Behaviour of Rust, Cargo and crates.io the division relies on

| Behaviour | Seen? |
| --- | --- |
| Two checkouts sharing a target directory: the second runs the program of the first. A variable read by `option_env!` prevents it. | Yes, in `shared/` with 1.98.0, both ways |
| Cargo ships the `readme` file even if `include` omits it | Yes. Five crates omit CRATES-IO.md and ship it. |
| Path-only dev-dependencies are dropped when packaging | Yes, `testing` packaged and built |
| `cargo package --workspace` builds packages that depend on each other, unpublished | Yes |
| Rust ignores SIGPIPE, so a write returns an error | Seen through its effect: exit 2 with a closed reader and with /dev/full |
| A dev-dependency does not build the other package's binary | Stated in tests/support/mod.rs. Not tried. |
| Windows refuses to replace a running program | Not seen. No Windows here. |
| crates.io versions cannot be replaced, trusted publishing | Not checked. I read the page sources and the published 0.12.0 sources in the local registry, not the live pages. |

## 8. Defects

1. **`cargo x mutate` and `cargo klarch mutate` resolve paths from different places.** In a project below the top of its repository, the first wants
   `a.txt` and the second `sub/a.txt`, in the same scaffold. The README of `mutate` says to substitute one for the other.
   Reproduce: `git init`, `klarch init sub`, commit, then in `sub` run both with `mutate run --file a.txt --replace hello --with bye --no-baseline -- false`. One answers "cannot stat".
2. **An absent design map is reported as a bad one.** Add a component by hand to the manifest with a README.md and no docs/. `check` says
   `tools/units/docs/design/README.md:1  invalid subject register`, for a file that does not exist.
3. **Two types of the public arguments cannot be named** (section 4).
4. **Stale pages.** The crates.io page of the main package still presents tripwires. That of `mutate` does not mention `klarch mutate`. In the README
   of `cli`, "Finish a migration" goes from step 1 to 3, and its list of crates that hold a command omits `mutate`.
5. **A wrong comment** in tools/xtask/src/gates.rs says the dependency on the program costs nothing.

## 9. The two design pages, read last

### False today

| Subject | Statement | What holds |
| --- | --- | --- |
| `mutation-command-host` | No crate of the checker links the hand mutation, and `klarch` does not host it | `cli` depends on it and `klarch mutate` exists |
| `build-or-test-tools-outside-klarch` | Such a tool is no command of `klarch`. Only `init` and `history` go before the version check. Hosted there, it could not run with a broken manifest. | `mutate` is dispatched first. With an unreadable manifest it ran, while `history` and `check` gave exit 2. |
| `one-program-for-the-tools` | Without a manifest only `init` and `history` run | `mutate` too |
| `xtask-crate` | `mutate` is hosted there because it runs the project's tests | Both programs host it |
| `create-crate` | Holds `init --rust` | The option is gone. Rust is the default and `--docs-only` turns it off. `setup` is not mentioned. |
| `cli-crate` | Its tests are init, fixture_pin and public_paths, and it alone builds the binary | Also setup, mutation and closed_stderr. `testing` builds the binary too. |
| `no-crate-depends-on-testing` | Its tests depend on `cli`, `model` and `gates` | And on `methodology` |
| `a-typed-command-returns-its-outcome` | "Each command's function … prints nothing" | True of `check` alone. The subject admits it further down, so its title is an aim. |
| `this-repository-s-consumer-interface` | The library is the list in `public_paths.rs` | `MigrationAction` is reachable and not listed |
| `package-include-whitelist` | One content for every list | Five lists differ, with the same result |
| `crates-io-page-file` | The page "restates no contract, so it cannot drift" | Two pages have drifted (section 8) |
| `cargo-reader-crate` | `check` needs it for the package name | Also for `include` and `exclude` patterns |

### Describes nothing that exists, or cannot be checked

- "Default Component criteria", "signals for a split", and the domain, use and dependency "grounds", in about ten subjects. No handbook page holds them.
  `design@methodology@component-cut-grounds` now says something else: a component and a crate are separate decisions.
- "Setup requires", "the pinning procedure at setup", "the upstream tool rule", "the convention of parsing in the binary crate": names of rules a reader cannot open.
- `gates-crate` compares itself with thaum at e98e296. That commit is not in the local thaum clone.
- `ne-minimal` says a binary hands its command to `cli::run`. The documentation teaches `Embedding::dispatch`, which neither page mentions.
- "The session ranked", "which no goal ranks", and most rivals. The two pages have 35 lines with "rival". I found support in code or use for few of them.

### Arguments today's behaviour does not support

- Subjects say a change "crosses nothing" or changes "this crate alone". Half of `history`'s commits changed `git` too, and 38% changed `cli`.
- `check-crate` says checks inside `cli` would form a cycle. That holds only because `create` is separate and sits below `cli`.
- `a-copy-of-the-writer-per-crate` weighs a new crate against five copies. It rejects `git` as the place for a rule of its own making. No technical reason stands in the way.

### Questions a contributor still has

1. Where does my new command go, and which files do I touch? The best answer is .knowledge-architect/handbook/references/project/published-crate.md, which neither page cites.
2. When is a crate worth a published package? The cost is spread over many places and stated nowhere.
3. How do I add an option, and why is it a breaking change?
4. Which entry does an extension's binary use, and are the older ones still supported?
5. What may I import, if an item is public but not listed?
6. Which of these rules will a gate catch?
7. Why does the hand mutation exist twice?
8. Which exact words of the output may a script read? For `check` the README answers. The READMEs of `gates` and `mutate` describe their output, and only this page says which of it is stable.

## 10. Limits

- I did not try a merged version of any crates. What a merge would lose is judged from callers, dependencies and history.
- Commits that change crates together show shared work, not that the boundary caused it.
- "Nobody uses" covers three projects on this machine. The packages are public and others may exist.
- Windows and macOS were not tried. I looked for the causes of the old choices nowhere, since another agent has that part.
