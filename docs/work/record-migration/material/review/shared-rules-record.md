# Review of 904585cd4 at c768346f1 (record)

I started without the producing conversation. My context held copied messages of the owner and nothing else from it.

Kinds: DEFECT = shown by a trial or by the text itself. RISK = reasoned. MINOR = small wording or count.

## Findings, most serious first

### 1. DEFECT. The changelog recipe silently weakens the gates of a 0.12 project
CHANGELOG.md:440-447 and crates/cli/CHANGELOG.md (New features, `init` writes `base`).
- It says the gates "compared with `main` whatever the manifest said". The last release compared with
  `origin/main`: `git show v0.12.0:crates/agent-skills/snippets/xtask-main.rs`, `rust_project(checker, "origin/main")`.
  `main` came with 3f8e66cf7 on 21 December and was never released.
- The recipe falls back to `main`, and nothing tells the reader to add `base = "origin/main"` first. 0.12 had no
  `[project] base`, only an optional `[history] base`.
- Tried: project from `init`, the 0.12 main.rs moved to `Embedding::dispatch`, `base` removed from the manifest,
  origin/main one commit ahead of local main.
  - 0.12 program: `rebased FAILED ... HEAD does not contain origin/main`
  - with the recipe: `rebased ok`
- Consequence: an adopter who follows the changelog loses the check that the branch contains the remote's main, and sees green.
  The gate `commits` takes the same base (read, not tried).
- The recipe itself compiles and does read the key: with `base = "origin/dev"`, absent, `rebased` fails and names it.
- Repair to consider: say the release used `origin/main`, and make "set `base` to what your gates compare with today" step one.

### 2. DEFECT. The setup page contradicts itself on the base
.knowledge-architect/handbook/references/setup.md:86-88 (source bundle/setup.md) still says "The generated gates use local main as
the base for checking contributions, even if you later add a remote." Lines 114-117 and the new table say `base` decides, and the
trial above confirms them. A reader starting a new workspace meets the false sentence first.

### 3. DEFECT. With the base `origin/main`, the shared Contribute page mixes two procedures
The table offers "`main` or `origin/main`" as equal. I generated the page with `origin/main`. It says "Local main is the integration
point", "Main is the branch that `base` names", check `--is-ancestor origin/main HEAD`, "Exit 1 means you need to rebase your
feature branch onto local main", then fast-forward local main. Rebasing onto a stale local main does not make the check pass, and
no step fetches. The handbook author's page says a project that integrates through a host must replace this procedure. The table row and
setup.md:114-117 do not say so.

### 4. DEFECT. `mutate --file` is described wrongly, against the same page
docs/design/tools-and-workflow/what-our-tools-share.md:135-136: it starts "at the top of the repository under `klarch`". The table at line 98 says the
nearest project inside the work tree, or else the work tree. Code (`mutation_root` in crates/cli/src/cli/project.rs), the changelog
and a trial agree with the table. In a project below the top of its repository `klarch mutate run --file a.txt` printed "--file
starts at /mnt/sub/repo/proj. /mnt/sub/repo/a.txt is another file". The sentence comes from workflow-today.md, which predates the change.

### 5. DEFECT. A condition of the owner is dropped
project-scope-and-adoption.md:7: "Anyone may use it for theirs." The owner, 1 November (`git show 722eb9ed6:docs/goal-reviews/2026-11-01-narrowed-scope.md`):
"Anyone stays free to employ it for their own projects, but if they do not follow the above conditions, the checker and/or the workflow
are not guaranteed to function properly." The closed issue `the-target-project-and-its-asks-are-stated-to-no-adopter`
was about telling adopters that limit. A search for "guarantee" in the READMEs, goals, setup page and these two design pages finds it nowhere now.

### 6. DEFECT. The protection rule credits the owner with more than they agreed to
what-our-tools-share.md:170-193: "In December the owner agreed to a narrower rule, which follows." Q1493 (c751a0e2 L6262, answer L6282) asked which rule
should replace the old one "for these tools", in a report on the Git tools. It had four points. The text applies it to every
tool, `init` and `generate` included, and adds the table of disposable things (generated files, a run's own output), the refusal before
the first write and the last paragraph. "After a rewrite, always give a one-command way back" became "After a change that is hard to undo by hand, give a
quick way back". The extension may be right. It should be ours, not theirs.

### 7. RISK. Closed issues: what is still worth a line
| Closed issue | Left |
| --- | --- |
| a-test-left-out-on-a-system | The test is repaired. That one escaped every gate and a review is recorded nowhere, and `platform-skips` still reads as if the rule held itself. One sentence there is enough. |
| the-target-project-and-its-asks | The missing guarantee, finding 5. |
| this-repository-s-own-tools | The investigator advised closing "after one look at `xtask`". Neither the commit nor the plan says whether that look happened. |
| the other seven | Nothing unsolved. The Cargo facts are in grounding, the Windows cases in `ci-trigger-shape`, the false pass in the merged issue, the release half in its own issue. The owner's wishes on recorded mutations and on methods for other activities are in `mutate` and `methodology` issues. |

Shortening `no-release-procedure-is-shipped` also dropped the owner's expectation, on 26 November, that projects needing it would come "in the
following weeks to months". That is a reason for priority.

### 8. MINOR
- "For most commands, run it again" (what-our-tools-share.md:209) names `mutate` and `history` as exceptions only. Setup says a broken-off `init` needs its
  files removed first. A repeated `new-component` is refused because the manifest already names it (tried).
- "Most commands ... refuse if it belongs to another Git work tree" leaves out `cargo x gates`, which ran on the enclosing project
  from a repository inside it (tried).
- The commit message counts 26 root issues and 9 moved. The parent has 25, the README apart. 10 closed, 8 moved, 7 stayed.
- The setup row on `base` omits `commits` with `refuse-branch-shas`, which the design table lists.
- The commit also removes a changelog entry on the setup reference. Its first half (a route without Rust) was false since 70ffd4055. Its second half, on the
  checkout variable and the project map, still holds and is no longer announced.

## Citations of what changed or went
No live citation of a removed identifier remains outside docs/plans material. I read the redirected or untouched places: check
agent-configuration and commit-messages, build-and-tests (symlink helper), `finding.rs`, git's `history.rs` and `worktree.rs`, model changelogs and
`refusal.rs`, `replay.rs`, the undo issue, `targeted-mutation`, `version-lockstep` through its issue, xtask general, the performance issue. Their arguments
hold. The rule on ignored files, which two of them need, is kept ("A file that Git ignores counts too"). The order for recovering a resource, from the
removed `resource-handoff`, survives in the review method, which asks about the agent first and then about commands.

## What withstood the attempt
- Quotations: I opened the owner's lines behind the scope, tools, linear history, Git, recurring work, harness, Pi, asks, operating conditions, base, history, `/`,
  frozen reports, historical checks and tentative observations. Wording is exact apart from findings 5 and 6.
- Q1512: proposed at c751a0e2 L11521, answered "Yes to all" at L11587. The pool text states it with its condition.
- Enclosed repository: `check`, `generate`, `show`, `setup`, `commits`, `worktree`, `transcript` and `anchors` refuse. `history` uses the inner repository.
- Setup table: no first commit (`worktree`, `commits`, gates fail), no manifest (refusals), subdirectory project (`worktree` names the rule at the top, and works once
  it is added), missing `base` (`history` asks for `--base`, AGENTS.md prints `main`). An adopter can follow it, findings 2 and 3 aside.
- This repository's xtask does not build the manifest reader, as the base subject says.
- `cargo klarch check`: the 12 expected findings only.

## Not examined
Windows and macOS, an old Git, older library pins, a rewrite over merge commits, crates.io, a real harness session. I did not run the test suite, nor
re-measure numbers in the issues beyond comparing them with the old text.

## Trials
In t/app here, seen at /mnt by bwrap (box.sh). main-012.rs, main-012-dispatch.rs and main-recipe.rs are the three programs compared.
To make one trial I moved the scratch Cargo.toml aside and put it back. Nothing was written elsewhere than here and in the slot's target/.
No process is left running.
