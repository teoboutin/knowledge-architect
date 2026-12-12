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
- The discussion began on the bounded path, and its work was built on the work branch before the
  review before its merge found that the work fails the test of bounded work, per
  `thread@gates-merge-mode@full-path`. That branch keeps its code, as
  `skill@knowledge-architect-planning@plan-reviews` says; this spec is merged alone, before it.

**How the work branch reaches this spec.** Once this spec has merged:

1. The work runs its design audit, as `skill@knowledge-architect-plan-execution@working-a-slice`
   says for the work of a spec: commits of other branches have landed on the main branch since the
   discussion converged.
2. The work branch is moved onto the main branch with
   `cargo klarch history move-commits --onto origin/main --base origin/main`, its plan run, then
   `--apply`. Its one commit conflicts with this spec's commits on the files both change: the two
   closed gates issues, which both delete; `issue@agent-skills@the-branch-and-merge-procedures-are-not-yet-a-fixed-part-of-the-workflow`;
   `design@knowledge-architect@gates-crate` in `path@knowledge-architect@docs/design/components.md`;
   and the gates issue index. Where the move refuses, the rebase is a hand rebase, as the root
   `CLAUDE.md`, point 3 of its section on git, says, and each conflict on those files keeps the main
   branch's side, this spec's text, before any later edit: the work branch's version of each was
   written before the reviews that this spec's commits answer. A generated index is regenerated.
3. The work then owes, step by step, what each step's "Still owed" list names; the rest of each
   step's "Builds" is in the first build. The first build's one commit is kept, and the work's
   repairs land as commits after it, each recording its claims' mutations in its message, as
   `skill@knowledge-architect-review@what-review-leaves` lands a repair; a repair that would leave
   that first commit failing the per-commit gate is folded into it, per `primer@branch-commits`.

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
- **the work branch**: the branch `gates-merge-ready`, which holds the work's first build in one
  commit, "[gates, git, xtask, agent-skills] The gates' merge mode, `--merge-ready`, replaces
  `--require-rebased` and adds a clean-tree gate".
- **the review of the work branch**: the review before the merge of the work branch, on ten axes,
  whose reports the transcript relays from L1337 to L1634.
- **(a), (b), (c), (c')**: the four shapes of `thread@gates-merge-mode@clean-gate-mechanism`: (a) an
  `sh -c` script as a command gate; (b) a field on `Gate` saying how it passes; (c) the library
  running `clean` outside the list a project passes; (c') a closed set of checks on `Gate`, the
  clean tree one of them, the shape built.
- **a pathspec variable**: `GIT_LITERAL_PATHSPECS`, `GIT_GLOB_PATHSPECS`, `GIT_NOGLOB_PATHSPECS` or
  `GIT_ICASE_PATHSPECS`, each of which changes how git reads a pathspec, as
  `path@git@src/worktree.rs` handles them for the clean of a slot.
- **condition 1 to 4**: the four conditions a cause meets to become a tripwire or an acceptance
  criterion, in `skill@knowledge-architect-issue-tracking@tripwire-entry`.
- **thaum, rootpoint, ventus**: three projects that adopt knowledge-architect, read at
  `path@elsewhere@thaum/`, `path@elsewhere@rootpoint/` and `path@elsewhere@ventus/` beside this
  repository on the owner's machine.

## What the work is

What exists on the main branch:

- `GatesArgs` in `path@gates@src/gates.rs` holds the flags `--fail-fast`, `--full`, `--locked`,
  `--require-rebased` and `--ci`. `--require-rebased` runs the gates whose field `rebased_only` is
  true; the recommended list marks one, `rebased`, `git merge-base --is-ancestor <base> HEAD`.
- `Gate` holds `name`, `program`, `args`, `envs`, `resolves`, `rebased_only` and `distiller`;
  `path@gates@src/cross.rs` builds two `Gate` literals. Every gate runs a program through
  `run_captured`, the spawn helper of `path@gates@src/process.rs`, which reads the child's stdout
  and stderr into one buffer.
- No gate checks that the tree is clean. The gates library's `path@gates@Cargo.toml` lists `clap` as
  its one dependency.
- The git library holds `worktree_clean` in `path@git@src/repository.rs`: the paths of
  `git status --porcelain -z --untracked-files=all --ignore-submodules=untracked`, refused while
  `GIT_INDEX_FILE` is set. No public function lists the index entries a mark hides from
  `git status`; `path@git@src/snapshot.rs` reads the same tags privately, keeping the skip-worktree
  mark of the files it stages.
- This repository's CI blocks a merge on `cargo --locked x gates --locked --fail-fast --require-rebased --full --ci`
  in `path@knowledge-architect@.github/workflows/ci.yml`; the setup skill's CI snippet,
  `path@agent-skills@snippets/ci.yml`, passes the same flags.
- ventus passes `--require-rebased` in its CI workflow, its root `CLAUDE.md` and
  `path@elsewhere@ventus/xtask/docs/design.md`; rootpoint builds two `Gate` literals with
  `rebased_only: false` in `path@elsewhere@rootpoint/tools/xtask/src/main.rs`, pinning the gates
  library at 0.8.0; thaum keeps its own runner in `path@elsewhere@thaum/tools/xtask/src/gates.rs`,
  with its own `--merge-ready` and `clean` an `sh -c` script there.

Outside the work:

- thaum's move to the library is thaum's own work, at its pin move, per
  `thread@gates-merge-mode@copy-rule-home`.
- The head that makes the installed text rely on the merge invocation, and the asks it creates, are
  `issue@agent-skills@the-branch-and-merge-procedures-are-not-yet-a-fixed-part-of-the-workflow`'s.
- A command for the whole merge predicate is `issue@xtask@the-merge-predicate-has-no-command`'s.
- A split of the distillers out of `path@gates@src/gates.rs` is
  `issue@gates@the-distillers-are-read-against-cargo-s-output-beside-the-gate-list`'s.
- An end-to-end test of `--full` for command gates is
  `issue@gates@no-end-to-end-test-runs-a-command-gate-under-full`'s.
- The history commands' own clean-tree check, which the new git function would let it complete, is
  `issue@history@a-hidden-edit-passes-the-clean-tree-check`'s.

## What is already decided

Rested on, not argued again: `goal@generic-tools-and-procedures-are-shipped`,
`principle@nothing-of-a-project-is-compiled-in`, `design@gates@distillers-are-a-closed-set`,
`design@gates@a-refusal-exits-two`, `design@git@per-user-ignore-file-pinned`,
`design@git@repository-variables-dropped`, `design@git@git-output-read-in-a-form-no-configuration-changes`,
`design@git@failed-git-is-an-error`, `rejected@model@path-spelling-in-git`,
`design@create@rust-scaffold`, `design@knowledge-architect@capability-cost-before-migration`,
`design@agent-skills@installed-text-requires-no-ci-and-no-pull-request`.

Reversed or rewritten, with every text the change repairs, each judged at the harvest, step 5,
unless a step names it:

| decision | how | texts repaired |
| --- | --- | --- |
| `rebase-checks-behind-a-flag` | reversed into `design@gates@merge-checks-behind-one-flag`; the reversed decision, one flag per check, moves into `rejected@gates@one-flag-per-merge-check` (new) | every mention of `--require-rebased`, `rebased_only` and the old slug: the root `CLAUDE.md` (`path@knowledge-architect@CLAUDE.md`), `skill@klarch-release`, the setup skill's source and its CI snippet, `path@testing@tests/scaffold.rs`, the four workflows under `path@knowledge-architect@.github/workflows/`, `path@xtask@README.md`, `path@xtask@tests/workflows.rs`, `path@xtask@tests/gates_bin.rs`, `path@xtask@src/gates.rs`, `path@gates@src/cross.rs`, `path@gates@README.md`, `path@knowledge-architect@docs/principles/the-checker.md`, `path@knowledge-architect@docs/design/reaching-main.md`, `path@knowledge-architect@docs/design/versions-and-releases.md`, the history milestone's README, and the present-tense mentions in `issue@check@branch-sha-citations-are-judged-within-the-range-only`, `issue@git@a-shallow-clone-shortens-the-range-commits-judges`, `issue@knowledge-architect@nothing-compares-the-pins-of-the-checker-and-its-two-libraries` and `issue@agent-skills@the-branch-and-merge-procedures-are-not-yet-a-fixed-part-of-the-workflow`, whose account of the merge invocations and whose citations of this spec are rewritten (the past-tense mentions in the mutate and transcript issues stay) |
| `only-the-run-a-merge-waits-for-requires-rebased` | renamed `design@xtask@only-the-run-a-merge-waits-for-passes-merge-ready`, its member renamed | its citations; `design@xtask@ci-differs-by-flags`, `design@xtask@gates-list-primary-home`, `design@knowledge-architect@ci-trigger-shape`, `design@knowledge-architect@other-systems-on-each-pull-request`, `design@knowledge-architect@release-platform-check` (flag name) |
| `verdict-from-exit-codes` | rewritten: the clean tree's verdict is git's answer, read by one tested function; slug renamed `design@gates@verdict-from-each-gate-s-own-result`, since the clean gate's verdict is no exit code | its citations; the design home's preface, the module doc of `path@gates@src/gates.rs`, the description in `path@gates@Cargo.toml`, `path@gates@src/lib.rs`, `path@gates@README.md`, `path@gates@CRATES-IO.md`, `path@gates@CLAUDE.md`, `path@xtask@CLAUDE.md` |
| `design@gates@one-spawn-helper` | its rule "a gate with a need the helper does not meet is met by extending the helper" reversed for a check that runs no program of the project's list, the clean tree, on the ground of `argument@gates-merge-mode@arg-17`; narrowed to command gates | `path@xtask@src/gates.rs`'s mentions of "every child" |
| `design@gates@gates-scrub-rustc-bootstrap` | narrowed to command gates: the clean tree starts no child of the run, and git reads no `RUSTC_BOOTSTRAP` | its title and body |
| `design@gates@doc-gate-denial` | its pointer to the doc comment of `Gate::envs` re-pointed to `Check::Command`'s `envs` | the comment of `path@xtask@tests/gates_bin.rs` that names `Gate::envs` |
| `design@gates@distill-over-full-logs`, `design@gates@ci-flag-for-ci-only-requirements` | narrowed where they say "every gate" writes both streams or gets the CI variable in its child: the clean gate has neither | the doc comment of `GatesArgs::ci`, `path@gates@README.md` on `--ci` and on the output |
| `design@gates@a-project-holds-its-gate-list`, `design@gates@the-library-owns-the-flags` | gain their exception, a project's copy, citing `design@agent-skills@upstream-tool-loop` | `design@agent-skills@documentation-lints-fail-through-the-clippy-gate` ("the one exception") |
| `design@agent-skills@upstream-tool-loop` | rewritten: the copy stays until the project's pin moves to a version that ships the improvement | the development skill's source, section "A shipped tool found insufficient", and its installed copy |
| `design@knowledge-architect@gates-crate` (the purpose head of `gates`) | its statement "it depends on no crate of the workspace" rewritten | its citation of this spec, which becomes `design@agent-skills@upstream-tool-loop` |
| `design@knowledge-architect@git-crate` (the purpose head of `git`) | gains `gates` as a dependent | `issue@git@whom-the-git-library-serves-and-why-no-tool-wraps-git-have-no-argued-head`, its account of the dependents, and `path@git@README.md`, which says a consumer reaches the library through `knowledge-architect` alone and lists the functions that refuse `GIT_INDEX_FILE` |
| `design@knowledge-architect@build-or-test-tools-outside-klarch` | its `cargo tree` statement rewritten | none beyond it |
| `design@worktree-pool@clean-under-the-pin` | its statement that one tool relies on the ask rewritten: the take, and the gates library's clean gate, each check it where they rely on it and name the rule to add | the setup skill's list of the asks, which names the tools relying on an ignored `target/` |
| `design@knowledge-architect@other-systems-on-each-pull-request` | its argument for passing no merge flag on Windows and macOS rewritten to name both merge checks: a run that can start after the merge fails the rebase check, and the clean check adds nothing a fresh checkout does not already meet | none beyond it |
| `design@knowledge-architect@version-lockstep` | its rival's premise rewritten: the gates library now depends on a crate of the workspace | `issue@knowledge-architect@nothing-compares-the-pins-of-the-checker-and-its-two-libraries` |
| `design@git@index-file-variable-kept` | gains `hidden_index_entries` among the operations that refuse the variable | none beyond it |

Heads the work or the harvest touches without reversing them:

- `design@gates@recommended-gate-list`: a row, and the owner's word that took `clean` in;
- `design@gates@ci-flag-for-ci-only-requirements`: its list of flags; brought to the rules first, by
  step 4;
- `design@xtask@gates-list-primary-home`, brought to the rules first, by step 4;
- `design@knowledge-architect@a-printed-path-is-spelled-where-it-is-printed`: `gates` joins the
  crates that print a path: its log paths, under `target/gates/`, and the clean gate's paths, as
  git spells them; brought to the rules first, by step 4;
- `design@knowledge-architect@partial-publish-rerun`: brought to the rules by step 4, after which its
  rule, each crate before those that depend on it, covers `git` before `gates` with no edit;
- `principle@ask-by-reliance`: the clean gate joins the tools that rely on an ignore rule covering
  `target/`, a member its argument covers; brought to the rules first, by step 4;
- `principle@an-operation-in-git-s-terms-is-the-library-s`: `gates` joins its `**Constrains:**`
  list, since the library now asks git in git's terms through the git library.

The list comes from `cargo klarch show` on each decision above, and from a grep of the design homes
and the principles home for `require-rebased`, `rebased_only`, "exit codes", "every child", "every
gate", `target/` and the names of the crates that ask git through the git library.

Not touched, each by its argument:

- `design@knowledge-architect@checker-asks-git-through-the-crate` keeps its list of crates: it
  states that each listed crate's library code starts no git process of its own, and the gates
  library's command gate `rebased` still starts git through the spawn helper, an instance
  `issue@git@tools-run-git-past-the-wrapper` records.
- `principle@failed-git-or-cargo-is-an-error` keeps its `**Constrains:**` list: its rule is scoped
  to a verdict on a project's documents, and the clean gate's verdict is none; the clean gate's
  failure on a failure of git is argued by its own head.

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

### No new ask without the head that creates the reliance `##no-early-ask`

Binding, from `principle@ask-by-reliance`, which reads a reliance in the shipped text and in the
tools. Met, by `argument@gates-merge-mode@arg-18`:

- the clean gate relies on an ignore rule covering `target/`, an ask that exists, held by
  `design@worktree-pool@clean-under-the-pin`; the gates library joins the tools that rely on it, a
  member the principle's argument covers, written at the harvest;
- the setup skill's CI snippet, which step 3 moves to `--merge-ready`, is an offered shape a project
  takes or leaves whole, per `design@agent-skills@installed-text-requires-no-ci-and-no-pull-request`,
  so the flag it passes is no reliance of the installed text; no installed instruction outside it
  names the flag.

## New names, in one place

```text
crates/gates/src/gates.rs     GatesArgs::merge_ready        (the flag --merge-ready)
crates/gates/src/gates.rs     Gate::check: Check
crates/gates/src/gates.rs     Gate::merge_ready_only        (rebased_only renamed)
crates/gates/src/gates.rs     pub enum Check { Command { program, args, envs, resolves }, CleanTree }
crates/gates/src/gates.rs     fn selected(gates: &[Gate], merge_ready: bool) -> Vec<&Gate>
crates/gates/src/gates.rs     fn locked(args: &GatesArgs) -> bool     (--locked or --merge-ready)
crates/gates/src/clean.rs     type Paths = Vec<Vec<u8>>
crates/gates/src/clean.rs     fn clean_tree(root: &Path) -> Completed
crates/gates/src/clean.rs     fn tree_verdict(answer: io::Result<(Paths, Paths)>) -> Completed
                              (the first list: git status's paths; the second: the hidden entries)
crates/gates/src/lib.rs       pub use gates::Check
crates/git/src/repository.rs  pub fn hidden_index_entries(root: &Path) -> io::Result<Vec<Vec<u8>>>
crates/git/src/snapshot.rs    the private parse of `ls-files -v` tags, shared with repository.rs
crates/git/src/lib.rs         pub use repository::hidden_index_entries
gate name                     clean, its log target/gates/clean.log
gates design                  `design@gates@merge-checks-behind-one-flag`, `design@gates@the-clean-gate`, `design@gates@gate-checks-are-a-closed-set`,
                              `design@gates@verdict-from-each-gate-s-own-result`
gates rejected                `rejected@gates@one-flag-per-merge-check`, `rejected@gates@clean-gate-outside-the-list`,
                              `rejected@gates@git-status-alone-as-the-clean-tree`
xtask design                  `design@xtask@only-the-run-a-merge-waits-for-passes-merge-ready`
```

`Completed` exists in `path@gates@src/process.rs`; `selected` and `tree_verdict` exist on the work
branch under those names.

## Decided design

### `thread@gates-merge-mode@merge-ready-flag`: one flag for the run before a merge

`GatesArgs` gains `--merge-ready`: the run adds every gate marked `merge_ready_only` and passes
`--locked` to every gate that resolves dependencies, as `--locked` does. The name is the owner's
choice, on the ground that it is explicit. The invocation is `cargo --locked x gates --merge-ready`,
the outer `--locked` cargo's, which the alias needs before the tool starts, per
`design@xtask@ci-passes-locked-ahead-of-the-alias`. A run that forgets the outer flag has the lock
rewritten before the tool starts, which `clean` then reports as a modified `Cargo.lock`: thaum
observed it with cargo 1.98.0 over a committed `Cargo.lock` missing one package entry, where
`cargo x gates --merge-ready` rewrote the lock and its `clean` listed `M Cargo.lock`, and
`cargo --locked x gates --merge-ready` refused to start, per thaum's head on its merge-ready flag in
`path@elsewhere@thaum/tools/xtask/docs/design.md`. The run a merge waits for passes it: the CI run
of a pull request, or the local run before a fast-forward merge; a run that can start after the
merge, or judges a commit already on the main branch, passes none.

- Decision: one flag that names the moment, a merge, and not a check. Nearest rival: one flag per
  check; defeated because each check added would change the invocation a procedure names
  (`argument@gates-merge-mode@arg-2`), and no run needs one of the checks without the others
  (`argument@gates-merge-mode@arg-3`).
- Decision: the flag implies the tool's `--locked`. Nearest rival: the invocation passes
  `--locked` beside it; defeated because a lock that drifts during the run is a check the merge
  owes like the others, and a check the invocation must add by hand is one a procedure can leave
  out (`argument@gates-merge-mode@arg-16`). Whether the tool's `--locked` adds anything to cargo's
  own is `issue@xtask@whether-the-tool-s-locked-adds-to-cargo-s-own`'s, which the harvest tells of
  the merge mode.
- The selection, `selected`, and the implied flag, `locked`, are pure functions, each tested without
  the effects.
- `ci.yml` keeps the tool's `--locked` beside `--merge-ready`, which implies it, so its command and
  `gates.yml`'s differ by one flag, as `design@xtask@gates-list-primary-home` holds.

### `thread@gates-merge-mode@require-rebased-fate`: `--require-rebased` leaves

`--require-rebased` is removed, and `Gate::rebased_only` is renamed `merge_ready_only`. Migration
instructions, which the gates library's changelog carries:

- replace `--require-rebased` with `--merge-ready`, run as the merge invocation;
- rename the field `rebased_only` of a `Gate` literal to `merge_ready_only`;
- move a `Gate` literal's `program`, `args`, `envs` and `resolves` into
  `check: Check::Command { program, args, envs, resolves }`.

- Decision: one flag only. Nearest rival: both flags kept; defeated because no run passes the rebase
  check without the clean one (`argument@gates-merge-mode@arg-3`).

### `thread@gates-merge-mode@clean-gate`: what the clean tree is

The clean tree is the merge's own premise: the other gates read the files on disk, so their verdict
is the commit's only when the tree holds what HEAD holds; a test that reads a fixture never added
passes locally and fails on every fresh clone, as thaum's head on its merge-ready flag in
`path@elsewhere@thaum/tools/xtask/docs/design.md` argues. A tree holding work not yet committed is
normal while a branch is worked on, so the check sits behind the flag, as the rebase check does.

The gate `clean` fails when the working tree holds what HEAD does not:

- every path `git status --porcelain --untracked-files=all --ignore-submodules=untracked` lists,
  over the whole worktree, as `worktree_clean` reads it;
- every index entry marked assume-unchanged or skip-worktree, over the whole worktree, which
  `git status` does not list: `git ls-files -v -z` run at the worktree's top, found with the git
  library's `top_level`, with no pathspec, so no pathspec variable empties the listing and every path
  is spelled from the top; a tag in lower case or `S` marks it, measured with git 2.53.0
  (`argument@gates-merge-mode@arg-10`), and under a split index, where `git ls-files -v` printed
  `h`, `S` and `H` as it does over a plain index, measured with git 2.53.0 after
  `git update-index --split-index`. The fsmonitor mark changes the case of a tag only under
  `ls-files -f`, per git's manual of `git ls-files`, and the gate does not pass `-f`. Under `core.ignoreStat=true`, git marks every entry it adds
  assume-unchanged, so the gate lists every tracked file: `git status` then sees no edit of them, so
  the tree's cleanness cannot be read, and the gate fails;
- any failure of git, and `GIT_INDEX_FILE` set, which the git library refuses: no answer is no
  clean tree.

It passes a file that an ignore rule git reads covers: the project's ignore files and the clone's
`.git/info/exclude`; the per-user ignore file is not read, as the git library pins it, so a file only
that file ignores counts. An untracked file inside a submodule does not count. The run writes its
logs under `<root>/target/gates/` before `clean` reads the tree, so the gate relies on an ignore rule
covering `target/`, the ask of `design@worktree-pool@clean-under-the-pin`, which the `/target` line
`init --rust` writes meets; the head and the README state it.

Its output, on failure, is these lines, each section present only where its list is not empty, and
the line on `/target/` present only where a listed path lies under the project's `target/`, so the
gate names the rule to add, as `design@worktree-pool@clean-under-the-pin` argues a tool relying on
that ask does:

```text
the working tree holds what HEAD does not: commit each path below, or remove it
  <each path, as git status prints it>
add the rule `/target/` to the project's `.gitignore`, or to `.git/info/exclude`, so the run's own output is ignored
these index entries are marked assume-unchanged or skip-worktree, so git status shows no edit of them:
  <each path>
clear each mark with `git update-index --no-assume-unchanged <path>` and `git update-index --no-skip-worktree <path>`, or, under a sparse checkout, run `git sparse-checkout disable`
git could not say whether the tree is clean: <git's reason or the library's>
```

- Decision: the definition above. Nearest rival: `git status` alone; defeated by the measurement
  that an edit behind either mark makes it print nothing (`argument@gates-merge-mode@arg-10`),
  recorded as `rejected@gates@git-status-alone-as-the-clean-tree`.
- Decision: the whole worktree from its top. Nearest rival: the project root's subtree; defeated
  because the root may lie below the top, where `ls-files` lists only the root's subtree and a
  hidden edit outside it passes (`argument@gates-merge-mode@arg-14`).
- Decision: asked through the git library, `worktree_clean` and `hidden_index_entries`, so the
  gates library depends on the git library, a dependency between two Components, which the root's
  design home holds, per `design@agent-skills@dependency-decision-home`. Nearest rival: two git commands through the spawn helper; defeated because the git library sets git's
  environment for every question it asks, the repository variables dropped and the per-user
  ignore file pinned, which a child of the spawn helper would not get; the helper's merge of stdout
  and stderr into one buffer alone would be answered by extending the helper, as
  `design@gates@one-spawn-helper` rules (`argument@gates-merge-mode@arg-9`,
  `argument@gates-merge-mode@arg-17`).
- `clean` enters the recommended list on the owner's word, per `design@gates@recommended-gate-list`:
  `thread@gates-merge-mode@clean-in-the-list`.

### `thread@gates-merge-mode@clean-gate-mechanism`: a closed set of checks on `Gate`, the clean tree one of them

`Gate`'s command fields move into `check: Check`, a public closed enum:
`Check::Command { program, args, envs, resolves }`, which passes on its exit status, and
`Check::CleanTree`, which the library answers itself. `rust_project` lists `clean` after
`rebased`, both `merge_ready_only`, with the distiller `Whole`. The clean tree's code is a module
of its own, `path@gates@src/clean.rs`, per `thread@gates-merge-mode@clean-module`. The gates
library depends on the git library, pinned at the exact version as every crate of the workspace pins
another, per `design@knowledge-architect@version-lockstep`. A project's checker and gates pins of one
version then resolve to one version of the git library, and pins of one minor whose patch versions
differ fail to resolve.

Under `--full`, the clean gate, which streams nothing, prints its output once it completes, then
its extract on failure; under `--ci`, it has no child to give the CI variable; under GitHub Actions,
its output is grouped as a command gate's is.

- Decision: `CleanTree` a gate of the list, a member of a closed set the library tests. Nearest
  rival: (c); defeated because it falsifies that the project's list holds every gate its run owes,
  and `principle@nothing-of-a-project-is-compiled-in`, while its one gain, that no project can
  remove the gate, matters only to a procedure that relies on `--merge-ready`, a reliance that
  makes the flag an ask, under which a project removes no gate the ask needs
  (`argument@gates-merge-mode@arg-7`, `argument@gates-merge-mode@arg-12`). The owner chose (c')
  over (c) after that argument, and kept (c') once its premise was corrected.
- Other rivals: (a), needing `sh` on every machine that runs a merge, Windows among them (the
  session assumed `sh` absent from a stock Windows PATH; it was measured present on GitHub's
  Windows runner, which says nothing of a developer's machine); (b), which cannot express the
  second git question (`argument@gates-merge-mode@arg-5`, `argument@gates-merge-mode@arg-6`).

### `thread@gates-merge-mode@clean-in-the-list`: the owner takes `clean` into the recommended list

`clean` is a gate of the recommended list, behind `--merge-ready`, on the owner's word, which
`design@gates@recommended-gate-list` records beside the documentation build.

### `thread@gates-merge-mode@copy-rule-home`: a project's copy goes at its own pin move, ruled in one home

`design@agent-skills@upstream-tool-loop` states the moment: a project's own improvement of a shipped
tool stays until the project moves its pin to a version that ships the improvement. The development
skill's sentence, "The project's own tool stays until the improvement ships", is reworded to it.
`design@gates@a-project-holds-its-gate-list` and `design@gates@the-library-owns-the-flags` state
their exception, a project's copy of a gate behaviour its pinned version does not ship, citing it.
In this repository, whose manifest pins the checker it builds, `"self"`, the pin move is the merge
that ships the improvement, so the copy goes in that merge; this follows from the rule, and takes no
text of its own.

- Decision: the moment, the project's own pin move. Nearest rival: the release that ships it;
  defeated because a project cannot use a behaviour before its pin holds it
  (`argument@gates-merge-mode@arg-13`).
- Decision: a copy is permitted before then. Nearest rival: no copy before the library ships the
  behaviour; defeated because the library takes a behaviour in from a project that ran it first: the
  runner came from thaum, per `design@knowledge-architect@gates-crate`, and the merge-ready flag, per
  thaum's head on it in `path@elsewhere@thaum/tools/xtask/docs/design.md`.
- Decision: one home, the agent-skills head. Nearest rival: a head of the gates design home;
  defeated because `design@agent-skills@upstream-tool-loop` already decides when a project's own
  tool goes, so a second head would be two homes for one moment.

### `thread@gates-merge-mode@clean-module`: the clean tree's code in a module of its own

`clean_tree`, `tree_verdict`, `Paths` and their unit tests go in `path@gates@src/clean.rs`.
Decision: a module of its own. Nearest rival: inside `path@gates@src/gates.rs`; defeated because its
code is read against the clean gate's head and git's answer, a reference nothing else of that
module rests on, as `path@gates@src/cross.rs` was cut out on its own ground; the dispatch in `run`
stays one `match` arm.

### `thread@gates-merge-mode@hidden-entries-home`: `hidden_index_entries` beside `worktree_clean`

The function goes in `path@git@src/repository.rs`. Decision: beside `worktree_clean`. Nearest rival:
the `snapshot` module, which reads the index; defeated because its one caller asks both questions
together. Each answers one part of whether the worktree holds only what HEAD holds, the paths
`git status` lists and the entries a mark hides, and each is one operation in git's terms, the
library's per `principle@an-operation-in-git-s-terms-is-the-library-s`; how the parts compose into
a verdict is the caller's rule, as the clean gate's head states it for the merge. The parse
of the `ls-files -v` tags is one private function of the crate, which `snapshot` and
`hidden_index_entries` both call: two parses of one output in one crate would drift.

## Mapping tables

None: the work needs no total function over an existing domain.

## Losing alternatives

The recording tests of `skill@knowledge-architect-decision-recording@losing-alternatives` decide
which takes an entry. Test 1 is read narrowly, as the open question of
`issue@agent-skills@the-first-test-for-a-losing-alternative-admits-every-rival-of-an-interface-head`
allows: a rival takes an entry by it where it is a recorded decision this work reverses, or a shape
the owner chose before this discussion reversed it.

- One flag per check, under `thread@gates-merge-mode@merge-ready-flag`: `rejected@gates@one-flag-per-merge-check`,
  test 1, the reversed decision, whose flag consumers pass today.
- The invocation passing `--locked` itself, under the same thread: no entry; its defeat is derived
  again from the merge's owing every check.
- Both flags kept, under `thread@gates-merge-mode@require-rebased-fate`: no entry; its defeat is
  derived again from `argument@gates-merge-mode@arg-3`.
- `git status` alone, under `thread@gates-merge-mode@clean-gate`: `rejected@gates@git-status-alone-as-the-clean-tree`,
  test 3, refuted by a measurement.
- The root's subtree, under the same thread: no entry; its defeat follows from git's documented
  behaviour of `ls-files` below the top, which a reader derives again.
- Two git commands through the spawn helper, under the same thread: no entry; its defeat is the
  environment the git library sets, derived again from `design@git@repository-variables-dropped`.
- (c), under `thread@gates-merge-mode@clean-gate-mechanism`: `rejected@gates@clean-gate-outside-the-list`, test 1,
  the owner's choice before this discussion reversed it; (a) and (b) lost on arguments a reader
  derives again.
- The release, no copy before, and a gates head, under `thread@gates-merge-mode@copy-rule-home`,
  which supersedes `thread@gates-merge-mode@copy-goes-at-pin-move`: the superseded thread carried its
  rule in a gates head, which `argument@gates-merge-mode@arg-13` defeats as two homes for one moment.
- Inside `path@gates@src/gates.rs`, under `thread@gates-merge-mode@clean-module`; `snapshot`, under
  `thread@gates-merge-mode@hidden-entries-home`.

## Readings

None: the work implements no external specification. git's behaviour is measured, per
`argument@gates-merge-mode@arg-10`.

## Premortem

Each cause is named for the harvest to judge, as `skill@knowledge-architect-decision-recording@ruled-tripwires`
says, on its wording then; the condition that excludes it as worded now follows it. None meets
conditions 1, 3 and 4, so the spec carries no acceptance criterion.

- CI's checkout not clean before the gates, stressing `thread@gates-merge-mode@clean-gate`: it fails
  a gate, so it is not silent (condition 1).
- A consumer needing the rebase check without the clean one, stressing
  `thread@gates-merge-mode@require-rebased-fate`: it arrives as a request (condition 1).
- A file only `.git/info/exclude` ignores passing `clean`, stressing
  `thread@gates-merge-mode@clean-gate`: the decision admits it (condition 3).
- A project removing `clean` from its list, stressing `thread@gates-merge-mode@clean-gate-mechanism`:
  the decision lets a project do it until an ask needs the gate, per `argument@gates-merge-mode@arg-12` (condition 3).
- A drift of the checker's and the gates' pins within one minor, stressing the same thread: Cargo
  refuses to resolve two exact versions of the git library (condition 1), which the harvest records
  in the pins issue.
- A project keeping its copy after its pin move, stressing `thread@gates-merge-mode@copy-rule-home`:
  a failure to follow the rule, which no tripwire watches, per the slip rule of the same section.

## Acceptance criteria

None: no cause meets conditions 1, 3 and 4.

## Implementation sequence

The work branch holds a first build of every step. Each step's claims carry a recorded mutation run
with `cargo x mutate run`.

### Step 1: the git library's hidden entries

Builds `hidden_index_entries`, run at the worktree's top with no pathspec, and its pure parse.

Claims:
- An entry tagged in lower case or `S` is hidden, `H` and `M` are not, and an entry with no tag is an
  error (a unit test of the parse; mutation: `|| *tag == b'S'` removed).
- From a directory below the worktree's top, a marked entry outside it is listed, spelled from the
  top (a test in a scratch repository; mutation: the run at the top replaced by a run at the
  directory).
- `GIT_INDEX_FILE` set refuses the question (`path@git@tests/worktree_refusal.rs`).
- An entry carrying both marks is tagged `s` and listed (the test of a scratch repository).
- Every new test over a scratch repository or a fake project sets, in the repository's own
  configuration, each setting of the machine's that would reach it, `core.ignoreStat` among them,
  as `issue@check@the-tests-read-the-machine-s-git-configuration` asks of a test that builds a
  repository.
- Its doc comment's `# Errors` states the error of an entry with no tag as the library's own, not
  git's reason, and its account of the tags says `s` for an entry carrying both marks.

Still owed beyond the first build: the run at the top and its test; the shared parse with
`snapshot`; the both-marks case; the doc comment.

Fails alone on: a listing that misses an entry or spells it from another directory.

### Step 2: the gates library's merge mode and clean gate

Builds `--merge-ready`, the removal of `--require-rebased`, `Check`, `merge_ready_only` in
`path@gates@src/gates.rs` and `path@gates@src/cross.rs`, the gate `clean` in the recommended list,
`path@gates@src/clean.rs`, and the tests of `path@xtask@tests/gates_bin.rs`.

Claims:
- `selected` runs the marked gates under the flag alone, and `locked` is true under `--locked` or
  `--merge-ready`, each a unit test with a recorded mutation.
- The clean tree passes on two empty lists, and fails on a listed path, on a hidden one and on a
  failure of git, its output the lines of the decided design (unit test of `tree_verdict`).
- The doc comments state what a caller meets: `Check::Command`'s `resolves` takes `--locked` under
  `--locked` and under `--merge-ready`; `Check::CleanTree` reads the whole worktree from its top
  whatever the root, fails while `GIT_INDEX_FILE` is set, reads no per-user ignore file, lets an
  untracked file inside a submodule pass, and relies on an ignore rule covering `target/`; and no
  text, head or comment, says that the git library refuses `GIT_INDEX_FILE` for every question it
  answers.
- End to end, through the xtask binary over a fake project whose history commits its `.gitignore`
  and its manifest: an untracked file, a modified tracked file other than `.gitignore`, and an edit
  behind a mark each fail `clean`, the gates after it still run; the fake project with nothing
  uncommitted passes `clean`; without the flag no merge check runs (its recorded mutation:
  `selected` made to keep every gate); under `--full` a failing `clean` prints its output and its
  extract.

Still owed beyond the first build: `path@gates@src/clean.rs`; `locked` and its test; the
mutation of `selected`; the doc comments; the `--full` case; the modified case on a file other than
`.gitignore`; the claim of the rebased test naming its `clean ok` assertion.

Fails alone on: a merge check run without the flag, or a clean tree passing what HEAD does not hold.

### Step 3: the callers

Builds the move of `path@xtask@src/gates.rs`, the workflows, the setup skill's source and CI
snippet, the development skill's sentence of `thread@gates-merge-mode@copy-rule-home`,
`path@testing@tests/scaffold.rs`, `path@knowledge-architect@CLAUDE.md` and `skill@klarch-release`
to the new flag; the setup skill's list of the asks names the clean gate among the tools relying on
an ignored `target/`; the setup skill's account of `clean` states what the gate requires of a project:
no `GIT_INDEX_FILE` set, no file that only the per-user ignore file ignores, and an ignore rule
covering `target/`; then `cargo klarch install-agent-skills`.

Claims: the workflows' commands differ by `--merge-ready` alone (`path@xtask@tests/workflows.rs`);
the scaffold's CI snippet parses (`path@testing@tests/scaffold.rs`).

Still owed beyond the first build: the development skill's sentence; the setup skill's account of
what `clean` requires.

Fails alone on: a caller that still passes `--require-rebased`.

### Step 4: the touched heads brought to the rules

Builds, before the harvest writes into them, the edits the design audit found each head owes,
under `skill@knowledge-architect-decision-recording@head-shape`; none writes a new argument or turns
a ruling of the owner:

- `design@gates@ci-flag-for-ci-only-requirements`: its sentence "The owner chose the last over both,
  which no goal ranks" names the costs its fork's record holds: one flag over both, the owner ranking
  CI's verdict stated in the command a reader copies above a command with no flag of its own, and
  one flag for every later requirement above a flag per requirement, which no goal ranks;
- `design@xtask@gates-list-primary-home`: its restatements of the CI flags, of the run that passes
  the merge flag and of when `gates.yml` runs become references to
  `design@xtask@ci-differs-by-flags`,
  `design@xtask@only-the-run-a-merge-waits-for-passes-merge-ready`,
  `design@knowledge-architect@other-systems-on-each-pull-request` and
  `design@knowledge-architect@release-platform-check`;
- `design@knowledge-architect@a-printed-path-is-spelled-where-it-is-printed`: "Four other crates
  print a path" becomes a statement with no count, since the body names five;
- `design@knowledge-architect@partial-publish-rerun`: its publish order spelled pair by pair becomes
  the rule and a pointer to the loop of `path@knowledge-architect@.github/workflows/release.yml`,
  and `issue@knowledge-architect@the-publish-order-is-spelled-by-hand` drops the head from its sites;
- `principle@ask-by-reliance`: its past tense, "The rival also needed … left", becomes present.

Fails alone on: a touched head still failing the rule its edit names.

### Step 5: the harvest

Writes the heads, the `rejected` entries and the repairs of "What is already decided", the members
of the heads it lists as touched, the items of the Harvest section, the changelog entries of the
gates library and of the agent skills, the git library being internal per
`design@knowledge-architect@this-repository-s-consumer-interface`, so its new function owes no entry, judges each premortem cause, and runs
`cargo --locked x gates --merge-ready` on the branch.

Still owed beyond the first build: every repair the review of the work branch and the plan reviews
of this spec added to the tables above, `rejected@gates@git-status-alone-as-the-clean-tree`, and the judgement of
the causes.

Fails alone on: a text that still states the reversed decisions.

## Order rationale

- Step 1 before step 2: the clean gate calls the git library's function.
- Step 2 before step 3: the callers pass a flag the library holds.
- Step 3 before step 4: the heads are brought to the rules once the callers hold the new flag.
- Step 4 before step 5: the harvest writes into heads that already conform, per
  `skill@knowledge-architect-plan-execution@splits-and-heads`.

## Defaults awaiting the owner

None.

## Harvest

| harvests | thread | home | mapping |
| --- | --- | --- | --- |
| the merge mode | #merge-ready-flag, #require-rebased-fate | `register@gates@design`, `register@gates@rejected`, `register@xtask@design` | #merge-ready-flag → `design@gates@merge-checks-behind-one-flag`, `rejected@gates@one-flag-per-merge-check`; #require-rebased-fate → `design@gates@merge-checks-behind-one-flag`, `design@xtask@only-the-run-a-merge-waits-for-passes-merge-ready` |
| the clean gate | #clean-gate, #clean-in-the-list | `register@gates@design`, `register@gates@rejected`, `register@git@design`, `register@knowledge-architect@design`, `register@principle` | #clean-gate → `design@gates@the-clean-gate`, `rejected@gates@git-status-alone-as-the-clean-tree`, `design@knowledge-architect@gates-crate`, `design@gates@one-spawn-helper`, `design@gates@gates-scrub-rustc-bootstrap`, `design@gates@distill-over-full-logs`, `design@gates@ci-flag-for-ci-only-requirements`, `design@git@index-file-variable-kept`, `principle@ask-by-reliance`; #clean-in-the-list → `design@gates@recommended-gate-list` |
| the mechanism | #clean-gate-mechanism | `register@gates@design`, `register@gates@rejected`, `register@knowledge-architect@design`, `register@principle` | #clean-gate-mechanism → `design@gates@gate-checks-are-a-closed-set`, `rejected@gates@clean-gate-outside-the-list`, `design@gates@verdict-from-each-gate-s-own-result`, `design@knowledge-architect@gates-crate`, `design@knowledge-architect@git-crate`, `design@knowledge-architect@version-lockstep`, `design@knowledge-architect@build-or-test-tools-outside-klarch`, `design@knowledge-architect@a-printed-path-is-spelled-where-it-is-printed`, `principle@an-operation-in-git-s-terms-is-the-library-s` |
| the copy rule | #copy-rule-home | `register@agent-skills@design`, `register@gates@design` | #copy-rule-home → `design@agent-skills@upstream-tool-loop`, `design@gates@a-project-holds-its-gate-list`, `design@gates@the-library-owns-the-flags` |
| the modules | #clean-module, #hidden-entries-home | comments at the code | — |

The decisions of #clean-gate group into `design@gates@the-clean-gate`, the definition and its scope from the
worktree's top, whose rivals' defeats use premises of that head's argument, git's answer; and into
`design@knowledge-architect@gates-crate`, the asking through the git library, a dependency of
`gates` on `git` that the root's design home holds, per
`design@agent-skills@dependency-decision-home`, its argument the environment the git library sets,
which `design@gates@the-clean-gate` cites. The decisions of
#clean-gate-mechanism group into `design@gates@gate-checks-are-a-closed-set`. The implied `--locked` of
#merge-ready-flag groups into `design@gates@merge-checks-behind-one-flag`, a check the merge owes.

The commit that adds this spec closes `the-library-has-no-merge-verdict`, whose work it
schedules, and `no-head-argues-when-a-project-s-copy-of-a-gate-behaviour-goes`, which
`thread@gates-merge-mode@copy-rule-home` answers; their surviving content is in the leads of the
agent-skills issue and in this spec. The harvest also:

- rewrites the account of the dependents in
  `issue@git@whom-the-git-library-serves-and-why-no-tool-wraps-git-have-no-argued-head`, which gains
  `gates`;
- narrows `issue@history@a-hidden-edit-passes-the-clean-tree-check` to the new function;
- rewrites the claim of
  `issue@knowledge-architect@nothing-compares-the-pins-of-the-checker-and-its-two-libraries` on the
  scaffold's CI command, read again from the code of the version that ships the merge mode, and
  states that the gates library now pins the git library exactly, so a checker and a gates library
  of one minor whose patch versions differ fail to resolve;
- updates `issue@knowledge-architect@the-target-project-and-its-asks-are-stated-to-no-adopter`, whose
  account of the published READMEs that state no ask turns false for the gates README;
- adds `gates` after `git` in the comment above the publish loop of
  `path@knowledge-architect@.github/workflows/release.yml`, a site of
  `issue@knowledge-architect@the-publish-order-is-spelled-by-hand`;
- states in `issue@xtask@whether-the-tool-s-locked-adds-to-cargo-s-own` that `--merge-ready` implies
  the tool's `--locked`, so its question now bears on the merge mode too; it stays open;
- leaves `issue@knowledge-architect@four-leads-for-new-decisions-from-the-principle-judges` as it is:
  the work decides nothing on the narrower rule its fourth lead names, and leaves
  `design@knowledge-architect@checker-asks-git-through-the-crate` as it is.

## Later consequences

- The head that makes the installed text rely on the merge invocation states the ask it creates:
  the gate `clean` kept in the list.
- thaum's runner goes at its pin move to the version that ships this work.
- The history commands can refuse a hidden edit through `hidden_index_entries`.
