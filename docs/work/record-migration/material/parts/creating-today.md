# What a project gets from `klarch init` and `klarch new-component` today

Question: what does a new or existing project get from the two commands, and what is it left to discover?
Checkout: slot 16 at 767ec17aa (unreleased work after 0.12.0, still numbered 0.12.0). git 2.53.0, cargo 1.98.0,
Linux. I tried everything with the debug build of that commit. The design subjects were opened last.

How to repeat: `in.sh` mounts `w/` at /mnt with bwrap, so trials are outside every repository and Cargo workspace.
`q.sh` shortens output. `patch.sh` appends path patches so the generated xtask builds against the slot.
`mutate.py` holds the mutations. The trial projects are left in `w/`. "Observed" is the default below;
what I only read in code is marked "read".

## 1. What a project gets

- `init` in an empty directory: about 0.85 s, 64 files. A manifest pinned to the binary's version, AGENTS.md
  (21.5 KB), the handbook, three editable sources, 11 Claude agent definitions, README, docs/goals.md, design and
  grounding maps, generated principles and assumptions, .gitignore, and by default a Cargo workspace with `xtask/`
  and its aliases. A repository on main with no commit. The check passes.
- `--docs-only`: the same without Cargo.toml, xtask, .cargo and the `/target` rule.
- With an existing AGENTS.md, its text is copied to handbook-src/introduction.md and opens the generated page.
  Existing README and docs/goals.md are kept.
- `new-component`: a manifest row, README, design map and grounding map, a new project map in AGENTS.md, and a check.
- After the first commit, `worktree feature` and, after `cargo fmt`, `cargo x gates --merge-ready` work in the
  default Rust project.

Who calls them: a person or agent adopting the tool, and our own published-crate reference (new-component).
A pattern search of the transcripts on this machine found 6 Bash calls that appear to run `init`, out of about 240
lines mentioning it. The pattern is rough. No CI or other command calls them.
Without `init`, a project cannot start by hand from the documented pieces: `check --fix` on a hand-written manifest
stops at "missing methodology.toml" (`w/hand`). `setup --handbook` is the other route, but needs a manifest first
and refuses without one.

## 2. Defects, most consequential first

1. **A new Rust project fails its first gates run.** `klarch init p && cd p && cargo x gates` gives `fmt FAILED` on
   xtask/src/main.rs near line 62 (`}.dispatch(command, &mut [])`). `rustfmt --edition 2021 --check
   crates/cli/src/create/scaffold/xtask-main.rs` shows it alone. Introduced by 5b6e5dc4e. The template published in
   0.12.0 is clean, so this is not released yet. The template is compiled through `include!` and the scaffold test
   runs only `klarch check`, `x --help`, `mutate` and `history`, so nothing formats it or runs the gates.
   All six gates pass after `cargo fmt`.
2. **An existing CLAUDE.md silently disables the result.** `init` in a repository with CLAUDE.md exits 0, PASSED, and
   neither `init` nor `check` mentions it (`w/py`). Claude Code then does not load AGENTS.md, per
   `grounding@harnesses@agents-file-hidden` (their probe, 2.1.354; I did not repeat it). setup.md and
   crates/cli/README.md say so, but the printed next steps do not point to either.
   The common link CLAUDE.md -> AGENTS.md does fail the check ("replace it with the file it points at"). Following that
   literally makes a second copy. The opposite link, AGENTS.md -> CLAUDE.md, is refused: "refusing redirected path".
3. **A docs-only project cannot create the worktree its AGENTS.md demands.** `klarch worktree feature f --at main` in
   an adopted Python project exits 2 because `target/` is not ignored (`w/py`). Its message gives the repair.
   setup.md mentions the rule. `init --docs-only` writes no such rule and does not say so. A project in a
   subdirectory of a repository then meets a second refusal, for the worktrees rule at the repository root.
4. **An interrupted `init` has no way forward, and can end in a false PASSED.** SIGKILL at the Nth rename (strace).
   The manifest is written first, so a second `init` refuses ("already holds"). Deleting the manifest gives "inspect
   .knowledge-architect/handbook-src and move existing material aside". Writing the missing documents by hand as the
   check asks, then `check --fix`, reaches PASSED for a default project that has no Cargo.toml, no .cargo and only
   xtask/README.md, while the manifest says `cargo klarch` (`w/k2/p30`). A `.tmpXXXX` file stays in the root.
   I found no loss: an existing AGENTS.md survived kills before and after introduction.md was written.
   The window is short, but a full disk ends the same way (injected ENOSPC, exit 1), and the error
   names no file and no way to recover.
5. **`new-component` accepts an ignored directory and `init` accepts ignored files.** See the issue table.
6. **`init` in a project of another language writes a Cargo workspace.** `klarch init` in a repository holding a.py
   adds Cargo.toml, .cargo and xtask, without comment (`w/py2`). The help says so. setup.md has no section for a
   project that is not Rust; its only `--docs-only` route is titled "Adopt in an existing workspace".
7. **The steps for an existing workspace leave things out.** I followed setup.md literally (`w/rs`). `check` passes, but
   (a) it says to merge the aliases of .cargo/config.toml and never mentions the `[env]` checkout variable in the same
   file. With one CARGO_TARGET_DIR for two checkouts, the gates then fail with "built from another checkout". With the
   default target directory I would not expect this and did not try; (b) xtask is not declared a component, so the map
   omits it; (c) the example's variable is named after the example project.
8. **An empty definition directory is refused.** `mkdir -p .claude/agents/knowledge-architect; klarch init` exits 2,
   "move existing material aside". Minor.

## 3. What I had to guess after each trial

| Trial | Result | What was left to discover |
| --- | --- | --- |
| Empty directory | passes | "Once the project is in Git" is printed although init just created the repository. Nothing says to commit, to include Cargo.lock, or to run the gates. xtask/README.md says "not written yet" about a crate we wrote |
| Rust workspace | refused, exit 2, clear | Which parts of the example to copy (defect 7) |
| Rust workspace, `--docs-only` | passes | The command is `klarch`; the pin and gates are the project's work |
| Existing AGENTS.md and CLAUDE.md | passes | Defect 2 |
| AGENTS.md with a line starting `%%` | refused, clear | - |
| README with ordinary paths and links | exit 1, all files written | "src/a.c is shaped like a path and names no anchor", with a long repair. An adopter meets our citation syntax before any introduction to it |
| docs/design/arch.md already there | exit 1 | Needs our subject format; then phase 4 shows more. The rounds come one phase at a time |
| docs/goals/ already there | exit 1, clear repair | - |
| docs/principles.md already there | refused, clear | - |
| Files, outside Git | refused, names `--vcs git` or `none` | With `none`, the printed `git init` then `check --fix` works |
| Subdirectory of a repository | passes | Defect 3 |
| Project inside a project | passes, one-line note | The outer check fails with 244 findings until `[walk] exclude` names it |
| PATH a link to a directory | works; name taken from the link | - |
| Links at README.md, docs | refused: "refusing redirected path" | Which link is meant is named, the remedy is not |
| `link/../x` | creates x beside the link | See the issue table |
| Name with a space | refused, names --name | - |
| Run twice | refused, exit 2 | Does not mention `check --fix`, `generate` or `new-component` |
| Codex | not enabled | `[agents]` in the manifest, found only in setup.md. The check then asks for `generate` |
| First goal | - | The heading needs a `##id` in backticks (foundations.md). A goal heading with another marker passes the check and `show register@goal` lists 0 entries |

Components. Accepted: `io`, `io/deep/er/est`, `src/a`, absolute paths, paths from a subdirectory, `target` in a
docs-only project, `.claude`, `.claude/agents`, `.claude/skills/x`, `.codex`, `.knowledge-architect`,
`.knowledge-architect/scratch`. Refused before writing: our definition directories, the handbook and its sources,
the pool, `.git`, the root, outside the project, `docs`, `docs/design`, `docs/plans`, and any name already used.
- Two directories with the same last segment cannot both be components (`io` and `other/io`). The refusal says "`io`
  names 2 anchors" and offers no remedy.
- An unrelated staged file makes `new-component` exit 1 after writing. The message explains how to finish, and it works.
- `[[project.components]]` tables, which the check accepts, are refused with an example of the inline form.
- Any phase 1 to 3 finding refuses it: "the model is incomplete ... `klarch check` reports them".

## 4. Issues on init

| Issue | Reproduces? | Worth keeping? |
| --- | --- | --- |
| init-accepts-a-destination-git-ignores | Yes, each case: ignored manifest (PASSED, then a clone has no project), `docs/` (exit 1, "carries no goal home" while the file is there), `.cargo/` with Cargo.toml (PASSED, never committed), ignored component with `--vcs git`, `new-component build`, legacy `.cargo/config`. The finding text for `docs/` has changed. `.claude/` ignored is now refused well | Yes, the most useful of the set. `new-component` over an ignored directory is the likeliest case |
| init-rust-into-an-existing-cargo-workspace | Yes | Yes, but the flag `--rust` no longer exists: the scaffold is the default. Add the gaps of defect 7 |
| a-new-register-home-still-says-no-entry-yet | Yes: docs/goals.md keeps "No entry yet" above the first goal | A one-line text fix. Do it and close. No test notices the text |
| a-component-in-a-harness-directory-is-accepted | Yes for `.claude`, `.claude/agents`, `.claude/skills/x`, `.codex` | Low. Nobody has a reason to do this. Whether Claude Code reads a README there as an agent was not tried: it needs a paid session. `new-component` no longer writes a CLAUDE.md, contrary to the body |
| init-folds-dotdot-after-a-symlink | Yes. cargo 1.98.0 also fails as described for 1.99.1 | Close unless someone meets it. The printed absolute path shows where the project went |
| init-and-new-component-read-a-path-by-the-machine-s-disk | Second half yes, on Linux: `new-component /link-to-project/v` says "outside the project". The first half needs a disk that ignores case; not tried | Keep the second half, which does not need macOS |
| init-bundles-three-decisions | Concerns a subject about to be rewritten | Close with the rewrite |

## 5. Tests and code

`python3 mutate.py crates/cli/src/create/command.rs` from the slot root, against `--lib --test init --test setup
--test public_paths`. Eleven mutations compiled. Eight were caught: enclosing note, GIT_INDEX_FILE, ignored PATH,
non-empty directory, both handbook refusals, occupied reading copies, exit code of finish. A twelfth, on the README
text, did not compile. Three survived:
- the whole "Next, describe..." message can be removed. It is the only guidance a new project gets;
- the text of the goals home;
- the alternative README for a heading register kept as a file (`Some(home.readme)` in `owed_documents`). Read: this is
  dead, because the README needs the directory, which the arm above already takes.

Behaviour that matters and no test covers: the generated project passing its own gates; CLAUDE.md beside AGENTS.md; a
worktree in a docs-only project; recovery after an interruption (only a closed stdout is tested).

Enforcement or code of doubtful use:
- `scaffold/ci.yml` is written by no command and I found no mention of it in the handbook. Two tests in
  crates/testing/tests/scaffold.rs protect it. One compares the whole file with a copy of itself, so it can only fail
  when someone edits the file. Either tell adopters where it is or drop it with the tests.
- GIT_INDEX_FILE refusal: matters only to someone running `init` from a Git hook. Cheap, tested, nobody seen needing it.

External behaviour seen: `cargo init` 1.98.0 in a directory holding a file, outside Git, exits 0 and creates .git; a
second run exits with an error; `link/../x` creates the linked directory and then fails.

## 6. The current subjects (creating-projects.md)

False today:
- init-runs-git-init: the table says `--vcs none` outside Git gives "the agent files, no generation". It writes the
  handbook, AGENTS.md and every document. Only docs/principles.md and docs/assumptions.md wait.
- init-command: says that by hand, one writes every file listed as `wrote`. Most are generated, and by hand one stops at
  methodology.toml.
- init-asks-no-confirmation: says a component Git ignores is refused. Not where init creates the repository, and
  `new-component` never asks.
- init-asks-no-confirmation: "two additions to existing text preserve project bytes". AGENTS.md is replaced and its text
  moves to introduction.md. I found one addition, .gitignore.
- init-keeps-existing-files and setup-ownership: refuse a definition directory "that already holds something". An empty
  one is refused too.
- rust-scaffold: "This gives a new project the gates". True once formatted (defect 1).

Describes nothing that exists: init-refuses-the-installer-s-prefix (a removed restriction), and in setup-ownership the
removed `--migrate` option. init-has-no-extension-hook records only an absence.

Questions a contributor would still have: what an interrupted run leaves and how to finish it; what happens with
CLAUDE.md; what a project in another language should get; why the target rule is Rust-only while worktrees always need
it; why the manifest is written first; why component names come from the last segment alone.

## 7. Not established

- Windows and macOS, a disk that ignores case, a real Codex or Claude session in a generated project.
- The released 0.12.0 binary. An unpatched scaffold from this checkout does not compile against the published crates
  (`cli::Embedding` missing), as expected of an unreleased build that still calls itself 0.12.0. Anyone trying the next
  release from a checkout will meet it.
- Whether `init` is used in projects whose transcripts are not on this machine.
