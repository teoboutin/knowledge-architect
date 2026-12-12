# The gates' merge mode: `--merge-ready` replaces `--require-rebased`, and a clean-tree gate the library answers through git

## Status and audience

This spec is the plan of the work that gives the gates library one flag for the run before a
merge, `--merge-ready`, under a fixed name a procedure can ask for exactly, with a gate `clean`
that the library answers through the git library. It leaves the repository when its work lands, as
`skill@knowledge-architect-plan-execution@plan-document-leaves` says.

- It is written for a session that did not witness the design discussion that produced it.
- Where it and a design home disagree on a point its section "What is already decided" does not
  list as reversed or rewritten, the design home wins, and the disagreement is a defect of this
  spec.
- Every name it uses is defined under Names or New names, or exists in the tree.
- Where the owner's word is awaited, `skill@knowledge-architect-plan-execution@working-a-slice` says
  what waits.
- The discussion spans one session, which begins at the owner's message opening with "I'd like to
  handle crates/gates/docs/open-issues/the-library-has-no-merge-verdict.md". Its transcript is in
  [transcripts/1.txt](transcripts/1.txt), the generated lines of its two record searches in
  [search/discussion-1.txt](search/discussion-1.txt), and its threads and arguments in
  [deliberation](deliberation.md).
- The discussion began on the bounded path, and its work was built on the branch
  `gates-merge-ready` before the review before its merge found that the work fails the test of
  bounded work, per `thread@gates-merge-mode@full-path`. That branch keeps its code; this spec is
  merged alone, before it, per `skill@knowledge-architect-planning@plan-reviews`, and the branch is
  then moved onto the main branch and finished against this spec, with no separate design audit,
  since its work continues in the session that wrote it.

## How the work is done

By `skill@knowledge-architect-plan-execution`.

## Names

- **the gates library**: the package `knowledge-architect-gates`, crates/gates, Component `gates`.
- **the git library**: the package `knowledge-architect-git`, crates/git, Component `git`.
- **the recommended list**: what `rust_project` in `path@gates@src/gates.rs` returns.
- **the merge invocation**: `cargo --locked x gates --merge-ready`, the outer `--locked` cargo's own.
- **a command gate**: a gate whose check runs a program and passes on its exit status.
- **the clean tree**: the working tree holding only what HEAD holds, as `thread@gates-merge-mode@clean-gate`
  defines it.
- **the work branch**: the branch `gates-merge-ready`, which holds the work's first build.
- **thaum, rootpoint, ventus**: three projects that adopt knowledge-architect, read at
  `path@elsewhere@thaum/`, `path@elsewhere@rootpoint/` and `path@elsewhere@ventus/` beside this
  repository on the owner's machine.

## What the work is

What exists on the main branch:

- `GatesArgs` in `path@gates@src/gates.rs` holds the flags `--fail-fast`, `--full`, `--locked`,
  `--require-rebased` and `--ci`. `--require-rebased` runs the gates whose field `rebased_only` is
  true; the recommended list marks one, `rebased`, `git merge-base --is-ancestor <base> HEAD`.
- `Gate` holds `name`, `program`, `args`, `envs`, `resolves`, `rebased_only` and `distiller`. Every
  gate runs a program through the spawn helper of `path@gates@src/process.rs`, which reads the
  child's stdout and stderr into one buffer.
- No gate checks that the tree is clean. The gates library depends on `clap` alone.
- The git library holds `worktree_clean` in `path@git@src/repository.rs`: the paths of
  `git status --porcelain -z --untracked-files=all --ignore-submodules=untracked`, refused while
  `GIT_INDEX_FILE` is set. Nothing lists the index entries a mark hides from `git status`.
- This repository's CI blocks a merge on `cargo --locked x gates --locked --fail-fast --require-rebased --full --ci`
  in `path@knowledge-architect@.github/workflows/ci.yml`; the setup skill's CI snippet,
  `path@agent-skills@snippets/ci.yml`, passes the same flags.
- ventus passes `--require-rebased` in its CI workflow, its root `CLAUDE.md` and its xtask design
  home; rootpoint builds two `Gate` literals with `rebased_only: false` in its maintenance crate's
  main, pinning the gates library at 0.8.0; thaum keeps its own runner with its own `--merge-ready`,
  `clean` an `sh -c` script there.

Outside the work:

- thaum's move to the library is thaum's own work, at its pin move, per
  `thread@gates-merge-mode@copy-rule-home`.
- The head that makes the installed text rely on the merge invocation, and the asks it creates, are
  `issue@agent-skills@the-branch-and-merge-procedures-are-not-yet-a-fixed-part-of-the-workflow`'s.
- A command for the whole merge predicate is `issue@xtask@the-merge-predicate-has-no-command`'s.
- A split of the distillers out of `path@gates@src/gates.rs` is `thread@gates-merge-mode@distiller-split`'s
  issue, not this work.
- The history commands' own clean-tree check, which the new git function would let it complete, is
  `issue@history@a-hidden-edit-passes-the-clean-tree-check`'s.

## What is already decided

Rested on, not argued again: `goal@generic-tools-and-procedures-are-shipped`,
`principle@ask-by-reliance`, `principle@nothing-of-a-project-is-compiled-in`,
`design@gates@distillers-are-a-closed-set`, `design@gates@a-refusal-exits-two`,
`design@git@per-user-ignore-file-pinned`, `design@git@index-file-variable-kept`,
`design@git@repository-variables-dropped`, `design@git@git-output-read-in-a-form-no-configuration-changes`,
`design@git@failed-git-is-an-error`, `rejected@model@path-spelling-in-git`,
`design@create@rust-scaffold`, `design@knowledge-architect@capability-cost-before-migration`.

Reversed or rewritten, with every text the change repairs, each judged at the harvest, step 4,
unless a step names it:

| decision | how | texts repaired |
| --- | --- | --- |
| `design@gates@rebase-checks-behind-a-flag` | reversed into `merge-checks-behind-one-flag`, its incumbent into `one-flag-per-merge-check` (new) | every mention of `--require-rebased` and of the old slug: the root `CLAUDE.md`, `skill@klarch-release`, the setup skill's source and its CI snippet, `path@testing@tests/scaffold.rs`, the four workflows under `path@knowledge-architect@.github/workflows/`, `path@xtask@README.md`, `path@xtask@tests/workflows.rs`, `path@xtask@src/gates.rs`, `path@gates@README.md`, `path@knowledge-architect@docs/principles/the-checker.md`, `path@knowledge-architect@docs/design/reaching-main.md`, `path@knowledge-architect@docs/design/versions-and-releases.md`, the history milestone's README, and the present-tense mentions in `issue@check@branch-sha-citations-are-judged-within-the-range-only`, `issue@git@a-shallow-clone-shortens-the-range-commits-judges` and `issue@knowledge-architect@nothing-compares-the-pins-of-the-checker-and-its-two-libraries` (the past-tense mentions in the mutate and transcript issues stay) |
| `design@xtask@only-the-run-a-merge-waits-for-requires-rebased` | renamed `only-the-run-a-merge-waits-for-passes-merge-ready`, its member renamed | its citations; `design@xtask@ci-differs-by-flags`, `design@xtask@gates-list-primary-home`, `design@knowledge-architect@ci-trigger-shape`, `design@knowledge-architect@other-systems-on-each-pull-request`, `design@knowledge-architect@release-platform-check` (flag name) |
| `design@gates@verdict-from-exit-codes` | rewritten: the clean tree's verdict is git's answer, read by one tested function; slug renamed `verdict-from-each-gate-s-own-result`, since the clean gate's verdict is no exit code | its citations; the design home's preface, the module doc of `path@gates@src/gates.rs`, the description in `path@gates@Cargo.toml`, `path@gates@src/lib.rs`, `path@gates@README.md`, `path@gates@CRATES-IO.md`, `path@gates@CLAUDE.md`, `path@xtask@CLAUDE.md` |
| `design@gates@one-spawn-helper`, `design@gates@gates-scrub-rustc-bootstrap` | narrowed to command gates | `path@xtask@src/gates.rs`'s mentions of every child |
| `design@gates@a-project-holds-its-gate-list`, `design@gates@the-library-owns-the-flags` | gain their exception, a project's copy, citing `design@agent-skills@upstream-tool-loop` | `design@agent-skills@documentation-lints-fail-through-the-clippy-gate` ("the one exception") |
| `design@agent-skills@upstream-tool-loop` | rewritten: the copy stays until the project's pin moves to a version that ships the improvement | the development skill's source, section "A shipped tool found insufficient", and its installed copy |
| `design@knowledge-architect@gates-crate` (the purpose head of `gates`) | its statement "it depends on no crate of the workspace" rewritten | none beyond it |
| `design@knowledge-architect@git-crate` (the purpose head of `git`) | gains `gates` as a dependent | `design@knowledge-architect@checker-asks-git-through-the-crate`, `issue@git@whom-the-git-library-serves-and-why-no-tool-wraps-git-have-no-argued-head` |
| `design@knowledge-architect@build-or-test-tools-outside-klarch` | its `cargo tree` statement rewritten | none beyond it |
| `design@knowledge-architect@version-lockstep` | its rival's premise rewritten: the gates library now depends on a crate of the workspace | `issue@knowledge-architect@nothing-compares-the-pins-of-the-checker-and-its-two-libraries` |
| `design@git@index-file-variable-kept` | gains `hidden_index_entries` among the questions that refuse the variable, where its list names them | none beyond it |

Heads the work or the harvest touches without reversing them: `design@gates@recommended-gate-list`
(a row, and the owner's word that took `clean` in), `design@gates@ci-flag-for-ci-only-requirements`
(its list of flags), `design@xtask@gates-list-primary-home`, `design@agent-skills@gates-convention`.
The list comes from `cargo klarch show` on each decision above and from a grep of the design homes
for `require-rebased`, `rebased_only`, "exit codes" and "every child".

The record searches' generated lines: [search/discussion-1.txt](search/discussion-1.txt).

## Criteria

### One merge invocation, the same in every target project `##one-invocation`

Binding, from `goal@generic-tools-and-procedures-are-shipped` and the owner's report of the plan
in `issue@agent-skills@the-branch-and-merge-procedures-are-not-yet-a-fixed-part-of-the-workflow`.
Met by `thread@gates-merge-mode@merge-ready-flag`.

### The gates run on every system a target project uses, with the same command `##every-system`

Binding, from `design@knowledge-architect@platforms-served` and `principle@no-system-a-target-project-uses-is-excluded`.
Met by `thread@gates-merge-mode@clean-gate-mechanism`, which needs no `sh`.

### The project's list holds every gate its run owes `##list-holds-every-gate`

Binding as a presumption, from `design@gates@a-project-holds-its-gate-list` and
`principle@nothing-of-a-project-is-compiled-in`. Met by `thread@gates-merge-mode@clean-gate-mechanism`.

### No ask before a text relies on it `##no-early-ask`

Binding, from `principle@ask-by-reliance`. Met: nothing in the installed text relies on
`--merge-ready`, so the work adds no ask.

## New names, in one place

```text
crates/gates/src/gates.rs   GatesArgs::merge_ready        (the flag --merge-ready)
crates/gates/src/gates.rs   Gate::check: Check
crates/gates/src/gates.rs   Gate::merge_ready_only        (rebased_only renamed)
crates/gates/src/gates.rs   pub enum Check { Command { program, args, envs, resolves }, CleanTree }
crates/gates/src/clean.rs   fn clean_tree(root) -> Completed; fn tree_verdict(..) -> Completed; type Paths
crates/gates/src/lib.rs     pub use gates::Check
crates/git/src/repository.rs  pub fn hidden_index_entries(root) -> io::Result<Vec<Vec<u8>>>
crates/git/src/lib.rs       pub use repository::hidden_index_entries
gate name                   clean, its log target/gates/clean.log
gates design                merge-checks-behind-one-flag, the-clean-gate, gate-checks-are-a-closed-set,
                            verdict-from-each-gate-s-own-result
gates rejected              one-flag-per-merge-check, clean-gate-outside-the-list
xtask design                only-the-run-a-merge-waits-for-passes-merge-ready
```

## Decided design

### `thread@gates-merge-mode@merge-ready-flag`: one flag for the run before a merge

`GatesArgs` gains `--merge-ready`: the run adds every gate marked `merge_ready_only` and passes
`--locked` to every gate that resolves dependencies, as `--locked` does. The invocation is
`cargo --locked x gates --merge-ready`, the outer `--locked` cargo's, which the alias needs before
the tool starts, per `design@xtask@ci-passes-locked-ahead-of-the-alias`. A run that forgets the
outer flag has the lock rewritten before the tool starts, which `clean` then reports as a modified
`Cargo.lock`: thaum observed it with cargo 1.98.0 over a committed `Cargo.lock` missing one package
entry, where `cargo x gates --merge-ready` rewrote the lock and its `clean` listed `M Cargo.lock`,
and `cargo --locked x gates --merge-ready` refused to start, per thaum's head on its merge-ready flag in
`path@elsewhere@thaum/tools/xtask/docs/design.md`. The run a merge waits for
passes it: the CI run of a pull request, or the local run before a fast-forward merge; a run that
can start after the merge, or judges a commit already on the main branch, passes none.

- Decision: one flag that names the moment, a merge, and not a check. Nearest rival: one flag per
  check; defeated because each check added would change the invocation a procedure names, and no
  run needs one of the checks without the others (`argument@gates-merge-mode@arg-2`).
- The implied `--locked` is decided in a pure function tested without the effects, beside the
  selection of the gates, per the code-shape review's finding.

### `thread@gates-merge-mode@require-rebased-fate`: `--require-rebased` leaves

`--require-rebased` is removed, and `Gate::rebased_only` is renamed `merge_ready_only`. Migration
instructions: replace `--require-rebased` with `--merge-ready`, run as the merge invocation; rename
`rebased_only` to `merge_ready_only`.

- Decision: one flag only. Nearest rival: both flags kept; defeated because no run passes the rebase
  check without the clean one (`argument@gates-merge-mode@arg-3`).

### `thread@gates-merge-mode@clean-gate`: what the clean tree is

The gate `clean` fails when the working tree holds what HEAD does not:

- every path `git status --porcelain --untracked-files=all --ignore-submodules=untracked` lists,
  over the whole worktree, as `worktree_clean` reads it;
- every index entry marked assume-unchanged or skip-worktree, over the whole worktree, which
  `git status` does not list: `git ls-files -v -z` run at the worktree's top, with no pathspec, so
  a caller's pathspec variable empties nothing and every path is spelled from the top; a tag in
  lower case or `S` marks it, measured with git 2.53.0 (`argument@gates-merge-mode@arg-10`);
- any failure of git, and `GIT_INDEX_FILE` set, which the git library refuses: no answer is no
  clean tree.

It passes a file that an ignore rule git reads covers: the project's ignore files and the clone's
`.git/info/exclude`; the per-user ignore file is not read, as the git library pins it, so a file only
that file ignores counts. An untracked file inside a submodule does not count. The run writes its
logs under `<root>/target/gates/` before `clean` reads the tree, so the gate requires that an ignore
rule cover `target/`, which the `/target` line `init --rust` writes does; the head and the README
state it. Its failure prints each path under the cause that lists it, and for a marked entry the
repair: clear the mark, or, under a sparse checkout, `git sparse-checkout disable`.

- Decision: the definition above. Nearest rival: `git status` alone; defeated by the measurement
  that an edit behind either mark makes it print nothing (`argument@gates-merge-mode@arg-10`).
- Decision: the whole worktree from its top. Nearest rival: the project root's subtree; defeated
  because the root may lie below the top, where an edit outside it would pass
  (`argument@gates-merge-mode@arg-14`).
- `clean` enters the recommended list on the owner's word, per `design@gates@recommended-gate-list`:
  `thread@gates-merge-mode@clean-in-the-list`.

### `thread@gates-merge-mode@clean-gate-mechanism`: a closed set of checks, the clean tree asked of git through the git library

`Gate`'s command fields move into `check: Check`, a public closed enum:
`Check::Command { program, args, envs, resolves }`, which passes on its exit status, and
`Check::CleanTree`, which the library answers itself. `rust_project` lists `clean` after
`rebased`, both `merge_ready_only`, with the distiller `Whole`. The clean tree's code is a module
of its own, `planned@gates@src/clean.rs`, per `thread@gates-merge-mode@clean-module`. It asks git
through the git library, `worktree_clean` and the new `hidden_index_entries`, so the gates library
depends on the git library, pinned at the exact version as every crate of the workspace pins
another, per `design@knowledge-architect@version-lockstep`. A project's checker and gates pins then
resolve to one version of the git library: two versions of one minor fail to resolve.

- Decision: `CleanTree` a gate of the list, a member of a closed set the library tests. Nearest
  rival: (c), the library running `clean` outside the list; defeated because it falsifies that the
  project's list holds every gate its run owes, and `principle@nothing-of-a-project-is-compiled-in`,
  while its one gain, that no project can remove the gate, matters only to a procedure that relies
  on `--merge-ready`, a reliance that makes the flag an ask, under which a project removes no gate
  the ask needs (`argument@gates-merge-mode@arg-7`, `argument@gates-merge-mode@arg-12`). (c') over
  (c) was chosen by the owner after that argument, as corrected.
- Decision: through the git library. Nearest rival: two git commands through the spawn helper;
  defeated because the helper reads stdout and stderr into one buffer, so a warning on stderr reads
  as a path, and the git library sets git's environment for every question
  (`argument@gates-merge-mode@arg-9`).
- Other rivals: (a) an `sh -c` script as a command gate, needing `sh` on every machine that runs a
  merge, Windows among them (the session assumed `sh` absent from a stock Windows PATH; it was
  measured present on GitHub's Windows runner, which says nothing of a developer's machine); (b) a
  field on `Gate` saying how it passes, which cannot express the second git question
  (`argument@gates-merge-mode@arg-5`, `argument@gates-merge-mode@arg-6`).

### `thread@gates-merge-mode@clean-in-the-list`: the owner takes `clean` into the recommended list

`clean` is a gate of the recommended list, behind `--merge-ready`, on the owner's word, which
`design@gates@recommended-gate-list` records beside the documentation build.

### `thread@gates-merge-mode@copy-rule-home`: a project's copy goes at its own pin move, ruled in one home

`design@agent-skills@upstream-tool-loop` states the moment: a project's own improvement of a shipped
tool stays until the project moves its pin to a version that ships the improvement. The development
skill's sentence, "The project's own tool stays until the improvement ships", is reworded to it.
`design@gates@a-project-holds-its-gate-list` and `design@gates@the-library-owns-the-flags` state
their exception, a project's copy of a gate behaviour its pinned version does not ship, citing it.
In this repository, which runs the library it builds, the copy goes in the merge that ships it.

- Decision: the moment, the project's own pin move. Nearest rival: the release that ships it;
  defeated because a project cannot use a behaviour before its pin holds it
  (`argument@gates-merge-mode@arg-13`).
- Decision: a copy is permitted before then. Nearest rival: no copy before the library ships the
  behaviour; defeated because the library takes a behaviour in from a project that ran it first, as
  the runner and `--merge-ready` came from thaum, per `design@knowledge-architect@gates-crate`.
- Decision: one home, the agent-skills head. Nearest rival: a head of the gates design home;
  defeated because `design@agent-skills@upstream-tool-loop` already decides when a project's own tool goes, so a second
  head would be two homes for one moment.

### `thread@gates-merge-mode@clean-module`: the clean tree's code in a module of its own

`clean_tree`, `tree_verdict`, `Paths` and their unit tests go in `planned@gates@src/clean.rs`.
Decision: a module of its own. Nearest rival: inside `path@gates@src/gates.rs`; defeated because its
code is read against `the-clean-gate` and git's answer, a reference nothing else of
that module rests on, as `path@gates@src/cross.rs` was cut out on its own ground; the dispatch in
`run` stays one `match` arm.

### `thread@gates-merge-mode@hidden-entries-home`: `hidden_index_entries` beside `worktree_clean`

The function goes in `path@git@src/repository.rs`. Decision: beside `worktree_clean`. Nearest rival:
the `snapshot` module, which reads the index; defeated because its one caller asks both questions
together, and the two answer one question, whether the worktree holds only what HEAD holds.

## Mapping tables

None: the work needs no total function over an existing domain.

## Losing alternatives

- One flag per check, under `thread@gates-merge-mode@merge-ready-flag`: `one-flag-per-merge-check`.
- Both flags kept, under `thread@gates-merge-mode@require-rebased-fate`.
- `git status` alone, and the root's subtree alone, under `thread@gates-merge-mode@clean-gate`.
- (a), (b) and (c), under `thread@gates-merge-mode@clean-gate-mechanism`: (c) is
  `clean-gate-outside-the-list`; (a) and (b) lost on arguments a reader derives again.
- The spawn helper, under the same thread.
- The release, no copy before, and a gates head, under `thread@gates-merge-mode@copy-rule-home`,
  which supersedes `thread@gates-merge-mode@copy-goes-at-pin-move`.
- Inside `gates.rs`, under `thread@gates-merge-mode@clean-module`; `snapshot`, under
  `thread@gates-merge-mode@hidden-entries-home`.

## Readings

None: the work implements no external specification. git's behaviour is measured, per
`argument@gates-merge-mode@arg-10`.

## Premortem

Every cause is dropped, so the spec carries no acceptance criterion:

- CI's checkout not clean before the gates, stressing `thread@gates-merge-mode@clean-gate`: it fails
  a gate, so it is not silent (condition 1).
- A consumer needing the rebase check without the clean one, stressing
  `thread@gates-merge-mode@require-rebased-fate`: it arrives as a request (condition 1).
- A file only `.git/info/exclude` ignores passing `clean`, stressing
  `thread@gates-merge-mode@clean-gate`: another machine's run reports it (conditions 1 and 2).
- A project removing `clean` from its list, stressing `thread@gates-merge-mode@clean-gate-mechanism`:
  its evidence lies in that project's tree, and the ask that forbids it is the agent-skills issue's
  closing condition (condition 2).
- A drift of the checker's and the gates' pins within one minor, stressing the same thread: Cargo
  refuses to resolve two exact versions of the git library (condition 1); the pins issue records it.
- A project keeping its copy after its pin move, stressing `thread@gates-merge-mode@copy-rule-home`:
  its evidence lies in that project's tree (condition 2).

## Acceptance criteria

None: no cause meets conditions 1, 3 and 4.

## Implementation sequence

The work branch holds a first build of every step, reviewed on ten axes; each step below names
what it still owes. Each step's claims carry a recorded mutation run with `cargo x mutate run`.

### Step 1: the git library's hidden entries

Builds `hidden_index_entries`, run at the worktree's top with no pathspec, and its pure parse.

Claims:
- An entry tagged in lower case or `S` is hidden, `H` and `M` are not, and an entry with no tag is an
  error (a unit test of the parse; mutation: `|| *tag == b'S'` removed).
- From a directory below the worktree's top, a marked entry outside it is listed, spelled from the
  top (a test in a scratch repository; mutation: the run at the top replaced by a run at the
  directory).
- `GIT_INDEX_FILE` set refuses the question (`path@git@tests/worktree_refusal.rs`).
- Its doc comment's `# Errors` states the error of an entry with no tag as the library's own, not
  git's reason.

Fails alone on: a listing that misses an entry or spells it from another directory.

### Step 2: the gates library's merge mode and clean gate

Builds `--merge-ready`, the removal of `--require-rebased`, `Check`, `merge_ready_only`, the gate
`clean` in the recommended list, and `planned@gates@src/clean.rs`.

Claims:
- The selection runs the marked gates under the flag alone, and the flag implies `--locked`, each a
  pure function with a unit test and a recorded mutation.
- The clean tree passes on two empty lists, and fails on a listed path, on a hidden one and on a
  failure of git, its output naming each path and the repair, the sparse-checkout one for a marked
  entry (unit test of `tree_verdict`).
- The doc comments state what a caller meets: `Check::Command`'s `resolves` takes `--locked` under
  `--locked` and under `--merge-ready`; `Check::CleanTree` reads the whole worktree from its top
  whatever the root, fails while `GIT_INDEX_FILE` is set, reads no per-user ignore file, lets an
  untracked file inside a submodule pass, and needs an ignore rule covering `target/`; and no text,
  head or comment, says that the git library refuses `GIT_INDEX_FILE` for every question, since only
  `worktree_clean` and `hidden_index_entries` among the clean tree's questions refuse it (the
  code-claims review).
- End to end, through the xtask binary over a fake project: an untracked file, a modified tracked
  file (a file the fixture's ignore rules do not hold) and an edit behind a mark each fail `clean`,
  the gates after it still run; a fresh history passes `clean`; without the flag no merge check runs
  (its recorded mutation: the selection made `true`); under `--full` a failing `clean` prints its
  output twice, live and in the extract.

Fails alone on: a merge check run without the flag, or a clean tree passing what HEAD does not hold.

### Step 3: the callers

Builds the move of `path@xtask@src/gates.rs`, the workflows, the setup skill's source and CI
snippet, the development skill's sentence of `thread@gates-merge-mode@copy-rule-home`,
`path@testing@tests/scaffold.rs`, the root `CLAUDE.md` and `skill@klarch-release` to the new flag,
then `cargo klarch install-agent-skills`.

Claims: the workflows' commands differ by `--merge-ready` alone (`path@xtask@tests/workflows.rs`);
the scaffold's CI snippet parses (`path@testing@tests/scaffold.rs`).

Fails alone on: a caller that still passes `--require-rebased`.

### Step 4: the harvest

Writes the heads, the `rejected` entries and the repairs of "What is already decided", closes the
issues, writes the changelog entries of the gates library and of the agent skills, and runs
`cargo --locked x gates --merge-ready` on the branch.

Fails alone on: a text that still states the reversed decisions.

## Order rationale

- Step 1 before step 2: the clean gate calls the git library's function.
- Step 2 before step 3: the callers pass a flag the library holds.
- Step 3 before step 4: the harvest records what the code holds.

## Defaults awaiting the owner

None.

## Harvest

| harvests | thread | home | mapping |
| --- | --- | --- | --- |
| the merge mode | #merge-ready-flag, #require-rebased-fate | `register@gates@design`, `register@gates@rejected`, `register@xtask@design` | #merge-ready-flag → `merge-checks-behind-one-flag`, `one-flag-per-merge-check`; #require-rebased-fate → `merge-checks-behind-one-flag`, `only-the-run-a-merge-waits-for-passes-merge-ready` |
| the clean gate | #clean-gate, #clean-in-the-list | `register@gates@design` | #clean-gate → `the-clean-gate`; #clean-in-the-list → `design@gates@recommended-gate-list` |
| the mechanism | #clean-gate-mechanism | `register@gates@design`, `register@gates@rejected`, `register@knowledge-architect@design` | #clean-gate-mechanism → `gate-checks-are-a-closed-set`, `clean-gate-outside-the-list`, `verdict-from-each-gate-s-own-result`, `design@knowledge-architect@gates-crate`, `design@knowledge-architect@git-crate` |
| the copy rule | #copy-rule-home | `register@agent-skills@design` | #copy-rule-home → `design@agent-skills@upstream-tool-loop` |
| the modules | #clean-module, #hidden-entries-home | comments at the code | — |
| the split signal | #distiller-split | `register@gates@issue` | a `design` issue on the distillers' split, re-entering at the next work that changes them |

The commit that adds this spec closes `the-library-has-no-merge-verdict`, whose work it
schedules, and `no-head-argues-when-a-project-s-copy-of-a-gate-behaviour-goes`, which
`thread@gates-merge-mode@copy-rule-home` answers; their surviving content is in the leads of the
agent-skills issue and in this spec. The harvest also: narrows the re-entry point of
`issue@knowledge-architect@the-platforms-run-starts-only-once-the-review-is-done` to a change that
decides when a pull request opens or what the platforms run blocks; rewrites the account of the
dependents in `issue@git@whom-the-git-library-serves-and-why-no-tool-wraps-git-have-no-argued-head`;
narrows `issue@history@a-hidden-edit-passes-the-clean-tree-check` to the new function; rewrites the
agent-skills issue with the owner's leads; and opens an issue on the absence of an end-to-end test of
`--full` for command gates. It also repairs, each as the review of the work branch or the record
searches found it:

- `design@knowledge-architect@a-printed-path-is-spelled-where-it-is-printed` gains `gates`: the paths
  the clean gate prints are git's output, spelled with `/` on every system, as `history`'s are, so
  `gates` needs no spelling function.
- `principle@an-operation-in-git-s-terms-is-the-library-s` and
  `principle@failed-git-or-cargo-is-an-error` gain `gates` in their `**Constrains:**` lists: the
  library now asks git through the git library, and its clean gate fails on a failure of git, which
  both arguments cover.
- `path@git@README.md` names the hidden-entries question and `gates` among its users.
- `design@knowledge-architect@partial-publish-rerun` gains the publish order `git` before `gates`.
- `issue@knowledge-architect@nothing-compares-the-pins-of-the-checker-and-its-two-libraries` has its
  claim on the scaffold's CI command read again from the code of the version that ships the merge
  mode, and states that the gates library now pins the git library exactly, so a checker and a
  gates library of one minor whose patch versions differ fail to resolve.
- `issue@xtask@whether-the-tool-s-locked-adds-to-cargo-s-own` states that `--merge-ready` implies the
  tool's `--locked`, so its question now bears on the merge mode too; it stays open.
- `issue@knowledge-architect@four-leads-for-new-decisions-from-the-principle-judges`, whose re-entry
  point this discussion meets on `design@knowledge-architect@checker-asks-git-through-the-crate`,
  stays as it is: the work adds `gates` to that head's list of crates, which its argument covers,
  and decides nothing on the narrower rule its fourth lead names.

## Later consequences

- Once a head makes the installed text rely on the merge invocation, the gates library joins the
  tools that rely on an ignore rule covering `target/`, which `design@worktree-pool@clean-under-the-pin`
  and `principle@ask-by-reliance` list by name; until then no installed text relies on it, so their
  lists stay as they are.

- The head that makes the installed text rely on the merge invocation states the asks it creates:
  the gate `clean` kept in the list, and an ignore rule covering `target/`.
- thaum's runner goes at its pin move to the version that ships this work.
- The history commands can refuse a hidden edit through `hidden_index_entries`.
