# What our tools share today, and what a consumer has to arrange

Question: which conventions do our tools really share today, where do they differ, and what does a
consumer project have to arrange for them to work?

Revision 767ec17aa (0.12.0 plus unreleased work), in pool slot 4. Linux, Git 2.53.0, cargo 1.98.0.
Written 24 December 2026.

"Run" means I ran it. "Read" means I only read the code or text. Trials were disposable projects made
with the debug `klarch` of this revision. They were seen at a path outside this repository, so that
Cargo and `klarch` found no project of ours above them. `box.sh` beside this file does that, and
`new-consumer.sh` repeats defects 1 and 2. The Rust trial used `[patch.crates-io]` to take our crates
from the slot, because the published 0.12.0 has another interface.

## 1. Defects, most consequential first

1. **A project made by `klarch init` fails its own first `cargo x gates`.** (Run.) The generated
   `xtask/src/main.rs` is not formatted. `.dispatch(command, &mut [])` stands on the line of the closing
   brace, so the gate `fmt` fails and the run exits 1. After `cargo fmt --all` all gates pass.
   - `rustfmt --check` on the template passes up to f918301f0 and at the tag v0.12.0. It fails from
     5b6e5dc4e on, so no release has it.
   - Nothing here notices. `cargo fmt` does not look at the template, which an example only
     `include!`s. `crates/testing/tests/scaffold.rs` builds the project and runs `check`, not the gates.
2. **The gates ignore `[project] base`.** (Run.) The generated `xtask/src/main.rs` has `"main"` in
   its text. With `base = "origin/dev"`, a branch that does not exist, `cargo x gates --merge-ready`
   exits 0 with `rebased ok`, while `klarch history list-large-paths` exits 2. `klarch check` passes a
   base that names nothing. See section 3.
3. **Pins that drift apart pass silently.** (Run. This settles
   `nothing-compares-the-pins-of-the-checker-and-its-two-libraries`.) Checker 0.12.0 with
   `knowledge-architect-gates` 0.10.0 or 0.11.0 builds and passes. With 0.10.0 the gate `doc` is simply
   absent and the run is green. `--merge-ready` is refused with 0.10.0 as an unknown argument, exit 2,
   so our sample CI command would fail loudly. A plain local run would not. `mutate` at 0.10.0
   builds and `check` passes too.
4. **An interrupted mutation leaves the mutant in the file, and no other command says so.** (Run.)
   Ctrl-C, SIGTERM and SIGKILL all do it. `check` passes, and `git commit -a` followed by `commits`
   passes with the mutant committed. `mutate restore` puts the file back, and the next `mutate run`
   refuses and names it. After an edit on top, `restore` writes nothing and explains the way out.
5. **An interrupted `init` cannot be completed.** (Run, 24 of 24 killed runs that had written the
   manifest.) `init` refuses because the manifest exists. `check --fix` stops at missing README.md and
   docs/goals.md. A `.tmpXXXX` file stays at the root. The user has to delete what was made. The CLI
   README says that a run "stopped after its first write ... is completed by `check --fix`". That holds
   only for a closed stdout, which is printed to after the files are written (run, it holds).
6. **A CLAUDE.md that hides AGENTS.md is reported by nobody.** (Run for the tools.
   `grounding@harnesses@agents-file-hidden` has the harness side.) `init --docs-only` beside a
   CLAUDE.md, `setup`, and `check` all succeed without a word. Only the setup page explains it. An
   AGENTS.md of 41,624 bytes, over the 32 KiB at which Codex cuts, passes too.
7. **`generate`, `check --fix`, `setup`, `new-component` and `commits` act on an enclosing project.**
   (Run for `check --fix` and `commits`.) From a repository of its own inside a project,
   `check --fix` rewrote the outer AGENTS.md, and `commits` judged the outer HEAD. `worktree`
   refuses the same situation. See section 4.
8. **Files made by `init` and `setup` can have mode 600.** (Run.) They are written through a private
   temporary file, and only a replaced file gets its old mode back. In one project 17 files stayed at
   600, among them `.gitignore` and project.md, while others had 664. It matters where another user
   reads the checkout. Git does not record it.
9. **A gate that cannot start does not name its program.** (Run.) Without cargo on the path the line is
   `fmt could not run: No such file or directory (os error 2)`.
10. **Logs of an earlier run stay in `target/gates/`.** (Run.) After `--fail-fast` stopped at `fmt`,
    test.log was still that of an earlier run and said ok. The report on stdout is right.

## 2. What each tool needs of a project

| Need | Who needs it | Where the project is told | What happens without it |
| --- | --- | --- | --- |
| A Git worktree | Every command except `init`. `changelog`, `show` and others need the manifest too | Setup page, CLI and check READMEs | Exit 2 with the reason |
| A first commit | `worktree`, `commits`, `history` | Setup page | Exit 2 |
| Git 2.43 | "Every command", says the CLI README | README, setup page | Only `move-commits` and `squash-scattered` look at the version. With a Git that reports 2.39.0, `move-commits` exits 2 and names both versions, while `init`, `check` and `reword` go on without a word (run). `squash-scattered` uses the same function (read) |
| `knowledge-architect.toml` with `[project]` and `[walk]` | All but `init`, `mutate` and `history` | `init` writes it. Setup shows no minimal file | Exit 2, `missing field walk` |
| A matching `checker-version` | All but `init`, `mutate` and `--version` | Message, setup page | Exit 2, with the steps to move the pin |
| `target/` ignored | `worktree`, the gate `clean`, clean-tree rewrites | Setup page, as "for a Cargo build directory". `init` adds the rule only with the Rust scaffold | `worktree feature` exits 2 and names the rule to add. `clean` fails on its own logs and names it too |
| `/.knowledge-architect/worktrees/` ignored | `worktree`, `check` | `init` and `setup` write it at the project root | For a project in a subdirectory the pool is at the top of the repository, so that needs its own rule. Only the CLI README says so |
| A base branch | `history`, `commits` with `refuse-branch-shas`, the gates `rebased` and `commits`, the handbook | See section 3 | See section 3 |
| A branch called `main` | AGENTS.md (`--at main`), Contribute, the generated gates, the sample CI | Setup says to adapt the gates | In a repository on `master` the command printed in AGENTS.md exits 2 (run) |
| Cargo, and a maintenance crate | `cargo x`, `changelog`, the alias `cargo klarch` | Setup page | `--docs-only` has no gates |
| Unix | Nothing refuses to run on Windows. The refusal of a pipe is Unix only (read) | Nowhere. An adopter finds no list of supported systems | I ran only Linux |

`docs-only` needs `target/` ignored even in a project without Cargo.

## 3. The base of the branches

`[project] base` is read by the four rewriting and listing commands of `history` (`--base` wins), by
`commits` for `refuse-branch-shas` (`--base` wins), and by the handbook generator, which prints it in
one sentence of review.md and falls back to `main`.

The same fact is written again, by hand, in these places.

| Place | Value |
| --- | --- |
| `xtask/src/main.rs` of a new project | `main` |
| Our `tools/xtask/src/gates.rs` | `origin/main` |
| AGENTS.md, "Before editing" | `--at main`, whatever the key says (run) |
| The shared Contribute page | `git merge-base --is-ancestor main HEAD` and "local main" |
| The sample CI workflow | `git branch main origin/main` |

- `init` writes no `base`. So in a new project every `history` command that needs a range exits 2
  until someone passes `--base` or adds the key. The message says how.
- The setup page never names the key. It says "adapt the gates base if it differs from main".
  The key appears in the CLI README, the changelog, the handbook author's page ("the manifest") and
  error messages.
- No test covers the base in three places. I replaced `"main"` by `"trunk"` in the generated gates,
  and `manifest.base()` by `None` in `create/setup/adopt.rs` and in `check/handbook.rs`. The tests of
  `cli` and `testing` (and `check` for the last) passed each time. Our own `check` gate would notice the
  last, since our manifest has a base.

## 4. Which project does a command act on?

Four rules are in use. Nothing tells a user which one applies.

| Rule | Commands |
| --- | --- |
| Nearest manifest above, whatever repository it is in | `check`, `generate`, `commits`, `setup`, `new-component`, `show` and the other readers, `cargo x` |
| Nearest manifest, refused if the current directory is in another repository | `worktree` |
| Top of the current Git worktree, with the manifest used only if it lies inside | `history` |
| Top of the current Git worktree, no manifest | `klarch mutate` |

For a project in a subdirectory, `cargo x mutate --file a.txt` starts at the project (read) and
`klarch mutate --file` at the top of the repository (run), so the same argument names two files. The help
of `klarch mutate run` says "relative to the project's root", its parent's help says "the Git
worktree root". The second is right.

## 5. How paths are printed and read

Run from the root and from docs/design, the output of `check`, `show`, `anchors`, `generate`,
`partition` and `issues` was the same. **Paths printed about the project are relative to the
project root, wherever the command runs.** Nothing tells the reader, who can paste
`docs/design/solver.md` in a subdirectory and find nothing. No design subject gives a reason.

| Output | Relative to |
| --- | --- |
| `check`, `show`, `generate`, gates' log paths | Project root |
| `history list-large-paths`, the gate `clean` | Top of the repository. In a subdirectory project it prints `sub/big.bin` where `check` says `big.bin` |
| `worktree`, `init` | Absolute |
| "checker source" of `check` | Relative inside the project, absolute outside. With an installed `klarch` it is a long line of source directories of the machine that built it, on every run |

| Path given by the user | Read from |
| --- | --- |
| `--message-file`, `--message-for`, `new-component DIR`, `init PATH` | Current directory (run) |
| `mutate --file` | Root, as above |
| `init --component` | PATH |

`worktree list` ends its first line with `under <repo>/.git/klarch`. That is where leases are, not slots.

## 6. What each command writes, and what an interruption leaves

| Command | Writes | Can it overwrite someone's work? | Interrupted |
| --- | --- | --- | --- |
| `check`, `show`, `id`, `issues`, `tripwires`, `model`, `anchors`, `partition`, `commits`, `migration`, `changelog`, `transcript`, `history list-large-paths` | Nothing | No | Nothing |
| `generate`, `check --fix` | AGENTS.md, the handbook, both agent directories, principles, assumptions, the assembled changelog, extension outputs | Yes. A hand edit there is replaced and any file added to the owned directories is deleted, untracked ones included (run). `check` warns first for the handbook. For docs/principles.md it says only "run generate". `generate` itself does not warn | Handbook pages are replaced one at a time. The others are written in place (read). In 40 kills no partial file and no leftover. Run it again |
| `generate --staged` | The index | Only generated entries | One locked write (read) |
| `init` | About 60 files, a repository | Keeps existing documents. Takes over AGENTS.md and moves its prose to introduction.md (run) | Defect 5 |
| `setup --apply` | .gitignore, handbook, manifest key, AGENTS.md | Compares with what it planned before each write | Not tried. The code writes one file at a time |
| `new-component` | Manifest line, documents, then `generate` | Keeps existing documents (read) | Repeating it is refused, since the manifest already names it |
| `worktree` | Slots, scratch, leases, a branch | `take` resets free slots. `prune --unused-for 0` deleted two slots and a scratch directory at once, with no preview (run) | A failed `feature` removes what it made (run with a closed stdout) |
| `history ... --apply` | Commits, branch, backup, files | Keeps a backup and prints the undo (run) | `issue@history@a-rewrite-killed-before-its-files-are-updated-says-nothing` |
| `mutate run` | One file, a record in .git | Refuses a second run, restores only over its own mutant | Defect 4 |
| `cargo x gates` | `target/gates/*.log`, builds | No | Old logs stay beside new ones |

## 7. Exit codes

`design@cli@exit-code-ladder` says it "binds every command". In practice:

| Situation | Code |
| --- | --- |
| Findings, a taken id, an entry that does not exist | 1 |
| `issues`, `tripwires`, `transcript list`, `transcript search` with nothing to list | 1 |
| `history backups`, `worktree list`, `show register@...`, `show principles` with nothing to list | 0 |
| `partition` with nothing to partition | 2 |
| `list-large-paths` finds no large file, which is the good result | 1 |
| `mutate run` ends with SURVIVED, or with caught | 0 for both. The mutate README explains it. The table of the CLI README does not mention it |
| A gate cannot start | 1 |
| `worktree release` of a slot already free | 1 |
| A write fails after another succeeded (`generate`) | 1. The same failure on the first write is 2 |
| Stdout closed, after the work is done (`generate`, `init`, `release`) | 2 |

A script can rely on this: `check`, `commits` and `cargo x gates` return 0 only on success. It cannot
rely on 2 meaning that nothing was written, because of the closed stdout. The README's table says so
in two words ("or failed output"). For any other command it has to read the output.

## 8. Harnesses

- `[agents] harness` accepts `claude` and `codex`, singly, together or empty. Without the table it is
  Claude alone. Another value, or `Claude`, is a finding and `generate` exits 2. Dropping one removes its
  definitions and leaves empty directories. (Run.)
- The table decides agent definitions only. AGENTS.md and access to transcripts are the same.
- What differs: Codex cuts AGENTS.md at 32 KiB, needs the project trusted and needs
  `fork_turns: "none"` for a fresh reader. Claude Code skips AGENTS.md when a CLAUDE.md exists. The
  setup page says all of it, and no command checks any of it. I did not try either harness.

## 9. Following the setup page as a new project

What worked (run): `init`, `check` (68 seconds the first time, with the build), the first commit,
`worktree feature`, adoption beside an existing Cargo.toml, and the refusal of an ignored `.claude/` with
the exact rule to write.

What it does not say:

1. That the first gates run fails (defect 1).
2. That `[project] base` exists, or that the gates do not read it.
3. That AGENTS.md and Contribute name `main` whatever the project's branch is called. It says to
   "replace the relevant instructions" without saying which.
4. What a CI workflow looks like. It says that "a CI checkout must have the selected base available".
   A sample is kept in `crates/cli/src/create/scaffold/ci.yml`, and no command writes it and no page
   shows it.
5. Which systems we support.
6. That a project below the top of its repository needs a second ignore rule there.
7. That the default scratch directory lies inside the project, so that `klarch init` there needs
   `--docs-only`. The CLI README says so.

## 10. Code, text and tests nobody needs

- **`scaffold/ci.yml` reaches no user.** Two tests guard it.
  `the_ci_workflow_a_project_is_shown_runs_on_every_pull_request_on_linux` compares the file with a copy
  of itself, so it can only notice that one of the two was edited.
  `the_ci_workflow_runs_flags_the_gates_library_declares` would be useful if the file were delivered.
  `issue@methodology@explain-ci-setup-and-tradeoffs` wants to use it. Deliver it there, or drop all three.
- **The findings about CLAUDE.local.md** (`LocalFileNotIgnored`, `LocalFileCommitted`) are reached only by
  a project that has not adopted the handbook and has the old suite (read, `check/agents.rs`).
- **Help printed to consumers cites our own record**, for example `design@gates@merge-checks-behind-one-flag`
  and ``[`CI_VAR`]`` in `cargo x gates --help`. A consumer cannot open these.
- **Behaviour that matters without a test**: a new project passes its own gates, and the three uses of
  the base in section 3. Two other mutations were caught: the exit code of `new-component` after a
  write, and the refusal of `worktree` in an enclosed repository.

Mentions in the shell calls and results of this machine's transcripts, which count neither runs nor
people: `show` 3,918, `check` about 1,950, `cargo x gates` about 1,500, `cargo x mutate` about 1,370,
`commits` 769, `id` 720, `worktree take` 444. Low: `partition` 82, `model` 46, `klarch mutate` about 50,
`history backups` 25, `list-large-paths` 21, `worktree prune` 14, `setup` 25, `generate --staged` 4.

## 11. The root issues

Paths are docs/open-issues/. "Still true" without "run" means that I read the current text or code.

| Issue | Today |
| --- | --- |
| a-cargo-run-rebuilds-or-replaces-a-binary-by-the-system | Not checked, needs Windows and macOS. Nobody has met it. Keep only if someone will try |
| a-directory-a-test-holds-may-stay-on-windows | Not checked, needs Windows. One listing after a CI run would settle it |
| a-minor-change-under-zero-x-may-take-the-patch-number | Still true, per the table in `design@check@changelog-bump-check`. A question for the owner. Keep |
| a-test-left-out-on-a-system-is-held-by-review-alone | Still true. 36 system conditions in tests, no check lists them. One incident. Weak |
| a-typed-command-prints-and-exits-rather-than-returning-data | Still true: `query` 48, `transcript` 15, `worktree-pool` 5, `history` 35 printing lines. No caller needs the value. Keep only with `design@knowledge-architect@a-typed-command-returns-its-outcome`, whose own need should be questioned |
| a-typed-command-trusts-its-caller-to-have-configured-the-manifest | Not run again. `configure` is still called by the dispatch and not by the typed commands. Every binary goes through the dispatch. Low |
| component-heads-may-argue-a-criterion-by-a-second-reason-to-change | The phrase is left in three heads, not seven. The rewriting of components.md will settle it. Close with it |
| distribution-without-rust-extensions | Open question, still matters. Defects 2 and 3 and the 68 seconds of the first build are arguments for it |
| four-leads-for-new-decisions-from-the-principle-judges | Its standard is gone. Close, as roots.md section 7 says |
| heads-stand-on-heads-they-do-not-cite | The migration removes every `relies-on` and rejudges it. Close with it |
| migration-cost-at-stability | The owner's reserved question. Keep |
| no-command-finds-a-recorded-mutation-whose-code-left-the-source | The convention is retired. Close |
| no-command-renames-or-moves-an-entry-or-a-component | Still true, `klarch --help` has none. Well supported by incidents. Keep, shortened |
| no-release-procedure-is-shipped-to-a-consuming-project | Still true. Keep, and take in the release half of the-workflow-has-no-skill |
| nothing-compares-the-pins-of-the-checker-and-its-two-libraries | **Settled: the drift is silent** (defect 3). Turn it into a defect |
| retired-crates-remain-on-crates-io | Not asked of crates.io. The local index cache has all seven, and `knowledge-architect-work` at 0.0.0, not yanked. That answers "may exist too", as of whenever Cargo cached it |
| sharing-tentative-observations | A question with one experience behind it. Move to Knowledge |
| the-documents-do-not-render-as-a-site | Still true, tied to a goal. Keep |
| the-exit-code-after-a-partial-write-has-its-home-in-one-component | Half answered. `worklist` is gone. `design@cli@exit-code-ladder` now binds every command, but gives no rule for a failure between two writes. Settle it there and close |
| the-head-on-a-refused-argument-combination-names-no-nearest-rival | It asks for a rival because the old rules did. Close |
| the-platforms-run-starts-only-once-the-review-is-done | Contribute now says that a branch touching paths, processes or line endings can open its pull request early. Close |
| the-skill-bundling-passes-are-tied-to-this-project-s-skills | The passes are gone, no consumer. Close |
| the-target-ask-has-its-home-in-one-of-the-three-components-that-rely-on-it | Still true. The refusals themselves name the rule to add, so a user does not need the subject. Decide with the root |
| the-target-project-and-its-asks-are-stated-to-no-adopter | Its five conditions exist nowhere now. Close. What is left is section 2 above |
| the-tools-facade-head-names-neither-gates-nor-mutate | Still true: neither has `unreachable_pub`, and `gates` has `pub mod process`. Our xtask uses that module. Low |
| the-windows-ci-job-is-spent-in-two-test-binaries-that-start-processes | Not measured again. Measurements are of early December. Keep if the job still slows anyone |
| the-workflow-has-no-skill-for-branch-work-or-releasing | Branch work: the shared Contribute page has a procedure, and the rewriting commands are explained in the CLI README. Release: covered by the other issue. Close |
| this-repository-s-own-tools-are-not-checked-for-a-generic-part | The skills it lists are gone. Close, or ask it once of guide.md |
| when-should-a-refactor-share-one-branch | A methodology question with evidence. Move there |
| which-historical-checks-justify-their-cost | Still open. The gate `commits` runs for every new project and we removed it from ours. Keep |
| which-relations-should-guide-knowledge-selection | Still open. Move to Knowledge |

`.knowledge-architect/open-issues` is empty.

## 12. The current subjects

Opened last. In docs/design/tools-and-workflow/ and agent-configuration.md.

**False today**

- `the-branch-base-is-one-project-key`: "which every tool that needs it reads". The gates do not, and
  most of the handbook does not. The handbook generator, which does, is not in its list.
- `a-tool-s-writes-lose-nothing-the-project-wrote`: "only the owner can authorise pruning". The plan
  already says that nobody asked for this.
- `declared-project-inputs` is a principle we break ourselves with `main`.

**Describes something that does not exist**

- `ask-read-at-adoption-and-at-its-pin-move`: its rival is a "standing audit axis" of the retired suite.
  "Setup reads the configuration and consumer record" fits a skill that is gone. `klarch setup`
  checks ignore rules and the files it writes, and nothing else.
- `committed-findings-analysis`: "Exclude only the frozen directory from citation checking". The
  directory holds a README and no report.
- `no-history-beyond-the-branch` spends most of its text on a check nobody built.
- `a-printed-path-is-spelled-where-it-is-printed` lists which crate spells which path. It argues for `/`
  and does not say what the path is relative to.

**Questions they leave open**

- From which directory do printed and given paths count? (Section 5.)
- Which project does a command act on inside a nested repository? (Section 4.)
- What does each exit code promise after a write, and is an empty list a success? (Section 7.)
- What must a project arrange, in one list? `ask-by-reliance`,
  `shipped-tool-operating-condition-is-an-ask`, `no-root-operating-condition` and
  `ask-checked-where-cheaper` say how to state conditions. None states one.
- Which systems and which Git do we support, for an adopter?
- What does an interrupted command leave, and who tells the next session?

`supported-clients` agreed with what I saw of the generated files.

## 13. What I could not establish

- Windows and macOS: read only. Real harness sessions: not started.
- Git below 2.43: tried with a program that lies about its version, not with an old Git.
- `setup --apply` and `new-component` killed half way: read only.
- crates.io and GitHub: not contacted, since nothing was to leave this machine.
- The history of the area belongs to the other investigator.
