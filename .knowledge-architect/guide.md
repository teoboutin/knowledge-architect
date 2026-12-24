# knowledge-architect

The Rust workspace checks project records and publishes the project handbook and provides tools through the command line.
The goals are the project's, stated in the root's goals home, `register@goal`: a Component states none.

See the project map in AGENTS.md for the workspace layout. The published
crate for a component usually has the prefix `knowledge-architect-`.
The cli component publishes `knowledge-architect` itself. The knowledge
and version-control components carry shared knowledge without a crate.
The harnesses component holds what we know about Claude Code and Codex. The
maintenance tool xtask stays local.

## Language, tone and style

### When presenting content to the user

Answer with precise content, not vague or ambiguous descriptions.

- For prose, a verbatim is better than a reformulation.
- For code, an example or a snippet is better than a description of the effect.

State the consequences of a request explicitly. Never assume the user has considered all of them.

### When writing into durable files in the project

- Prefer lists and tables over long prose paragraphs when listing different items.
- Make clear what holds today. Keep release history in changelogs.
  Preserve an earlier failure, comparison or measurement with its
  circumstances when it explains a choice a reader might reconsider.

## Mechanical validation of documents

The manifest's pin, `checker-version`, is `"self"`, which the checker accepts only in the tree it
is built from, per `design@check@checked-sentinel-values`, so no version is pinned here.

## Where knowledge goes

Use these project homes alongside recording guidance.

| Question | Where to look |
| --- | --- |
| context, review and owner rulings behind a substantial goal change | branch history, for example the commit adopting the change |
| what project records can express and what readers can recover | `design-area@knowledge@project-knowledge` |
| what makes methods discoverable, applicable and transferable | `design-area@knowledge@methodological-knowledge` |
| decisions governing instructions delivered to adopting projects | `register@methodology@design` |
| what is outstanding about the agent configuration itself | the agent-config location's issue directory, `register@agent-config@issue` |
| how a user can use a published crate, beyond the general README | its `path@*@README.md`; its crates.io page is a short `CRATES-IO.md` in the crate, named by `readme` in its Cargo.toml, which points to the README and to docs.rs, per `design@knowledge-architect@crates-io-page-file` |
| the description of a crate's library API | the crate-level documentation of its lib.rs, which docs.rs renders |
| what a consumer must change, can start using, or will see agents do differently, per release | the CHANGELOG.md of each crate whose interface a consumer meets the change through, per `design@knowledge-architect@entry-owning-component`, for a change of the consumer interface that `design@knowledge-architect@this-repository-s-consumer-interface` lists: one section per version with an entry in that crate, and the `Next release` section; the CHANGELOG.md at the root is generated from them |
| a Component that maintains the repository rather than shipping in it | `tools/<name>/`, one directory per tool |
| selected retrospective reports | `path@knowledge-architect@docs/retrospective-reports/`, following `path@agent-config@intake.md` |

**Distinguish a measurement from a changing inventory.** When a past
measurement explains a choice, give its date or revision, conditions
and source. Explain how to repeat it and what would reopen the choice.
For a changing quantity such as the number of open issues, give the
command that answers the question today. Preserve the observed value
when the observation itself matters, including in an issue.

## Verify before relying on anything

When testing agent behaviour follow `design@methodology@evidence-scope`.
Distinguish harness mechanics and observable actions from judgements about the
quality of synthetic work.

Before diagnosing a problem here, check the selected retrospective reports
alongside the issue search described in the investigation method.

```sh
ls docs/retrospective-reports/    # selected historical reports
```

## Verify mechanically

When creating a temporary directory in a test, follow
`principle@test-scratch-lifetime`.

For mutations of Cargo configuration or code built into xtask, see
`path@xtask@README.md` before choosing a checkout.

The project's one gates command is:

```sh
cargo x gates
```

Which gates it runs is `design@xtask@gates-list-primary-home`, and the flags CI passes are
`design@xtask@ci-differs-by-flags`, each read whole before relying on it; `path@xtask@README.md` is
the usage, with the command of each gate.
CI runs the same tool on every push to an open pull request, per
`design@knowledge-architect@ci-trigger-shape`. On Linux, in the workflow that blocks a merge, per
`design@knowledge-architect@blocking-jobs`, the command is
`cargo --locked x gates --locked --fail-fast --merge-ready --full --ci`. On Windows,
in a workflow that does not, per `design@knowledge-architect@other-systems-on-each-pull-request`,
and on the three systems weekly on main, per `design@knowledge-architect@weekly-cache-fill-on-main`,
and in a release, per `design@knowledge-architect@release-platform-check`, it is the same command without `--merge-ready`.
It does not stop at a
failure unless `--fail-fast` asks for it, per `design@gates@gates-run-all`. It writes each gate's
complete output under `path@knowledge-architect@target/gates/`, and prints one verdict line per
gate plus a distilled extract per failure; when the extract is not enough, the named log holds
every byte, per `design@gates@distill-over-full-logs`.

On Unix, `cargo x gates` refuses a pipe on stdout outside GitHub Actions, per
`design@gates@gates-refuse-a-pipe`. When the text is wanted, redirect it to a
file under the ignored `target/` or outside the tree, as `path@xtask@README.md` shows: the gate `clean` counts
any other file no ignore rule covers, per `design@gates@the-clean-gate`.

`cargo klarch` runs the checker built from this checkout, in release mode. A single gate is still
run by hand when that is cheaper, by its command in the table "The gates, in cost order" of
`path@xtask@README.md`, read there before relying on one; `cargo klarch` stands for the
`cargo run` of its `check` row, the `doc` row gives the documentation build with the
variable that denies its warnings, and the `clippy-x86_64-pc-windows-gnu` row clippy for Windows with
its variables. The others:

```sh
cargo fmt --all --check
cargo klarch check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --no-fail-fast
```

**Which gates you owe depends on what you touched.** Anything that writes a reference or touches a
register entry owes `cargo klarch check`. Any change to the Rust source owes fmt, clippy, clippy for
Windows, the documentation build and the test suite. A branch about to merge owes all of them: one
`cargo --locked x gates --merge-ready`.

Never run the gates over this repository from a test. The test gate
would run the same suite recursively.

Check changes to CI or delivered instructions directly. Passing the Rust
suite alone cannot establish what a workflow runs or a reader receives.

Run `cargo klarch commits` after each commit, while it is still HEAD.
This checks that commit's tree and message before pushing. The gates
omit the range check because the checker itself evolves on a branch.
See `design@xtask@checking-contribution-history`.

## Working on the workflow

Use the feature checkout's Cargo alias. Read the source and its rationale, then inspect the actual
output for every affected role, including project additions and continuations.

Use comments for checked citations in every Rust directory listed as
`checker source` by `cargo klarch check`. These include libraries linked
into the checker, even when their main purpose lies elsewhere.
See `design@check@checker-source-literals-are-data` for the scope of the
exception for string literals.

Follow `design@knowledge-architect@workflow-findings-stay-here`. This repository owns
the methodology and checker. Route their defects as project findings even when met
outside the task. An item already fixed or recorded here needs no second copy in
either retrospective report. Use the same rule for audit findings.

## Git

Linear history, no merge commits, and no direct push to main, per
`design@knowledge-architect@main-is-guarded-by-a-ruleset` and
`design@knowledge-architect@rebase-merge-alone`. Where a point or one of its bullets names a home,
it restates that home. Follow review guidance before merge.
**A scratch worktree made
only for temporary testing is outside every rule of this section**, such as the one an
adversarial reviewer runs mutations in, or a slot of `cargo klarch worktree` from its `take` to its
`release`, per `design@knowledge-architect@scratch-worktree-outside-git-rules`.

1. **The branch's commits and its changelog.**

- GitHub's rebase merge gives main the branch's commits with the same trees and messages, and new
  SHAs, **except a commit that changes no file, which it drops**:
  a record carried by a message alone rides on a commit that changes a file. So **neither a commit message nor a document cites the
  SHA of a commit of its own branch**: name that commit by its subject. A SHA already on main may
  be cited. `cargo klarch commits` refuses such a citation, per
  `design@check@branch-shas-are-refused`. Its homes are
  `design@knowledge-architect@no-branch-sha-is-cited` and
  `design@knowledge-architect@a-record-rides-on-a-commit-that-changes-a-file`.
- Once it holds a first commit, the branch is pushed, `git push -u origin <branch>`, and has no
  pull request until its work is ready, as described in Contribute, per `design@knowledge-architect@ci-trigger-shape`.
  A history edit of the branch then drops no pushed commit, the loss
  `design@knowledge-architect@no-operation-loses-content` names: origin holds the last pushed head
  until the edited branch is force-pushed over it. A branch pushed only once its work is ready keeps
  every commit in one checkout until then, where a history edit or the loss of the checkout loses
  them.
- **A commit is pushed only after `cargo klarch commits` has passed on it**: in a command of its
  own, or behind `&&` on the bare check. A push after `;`, or after a check whose output went
  through a pipe in a shell without `pipefail`, runs whatever the check found. Its home is
  `design@knowledge-architect@push-after-the-commits-check`.
- **Recheck rewritten commits before pushing.** After a rebase use
  `cargo klarch commits origin/main..HEAD`. After a smaller rewrite use
  `cargo klarch commits <last-unchanged-commit>..HEAD`. Checking only HEAD
  misses earlier messages whose references broke on the new base.
  If checker changes make the range incompatible, check each affected
  span in a checkout at its last revision with that revision’s checker.
  Resolve actual findings before pushing. Keep the current tree clean
  and follow point 2 when revising history.
- **The branch writes its changelog entries**, in the `Next release` section of the CHANGELOG.md
  of each crate under crates/ whose interface a consumer meets the change through, per
  `design@knowledge-architect@the-branch-writes-its-changelog-entries`; `cargo klarch check` judges
  each file's shape. The CHANGELOG.md at the root is assembled from them: after editing an entry,
  run `cargo klarch generate`, or `cargo klarch check --fix`, which writes it. Which change gets an
  entry, under which category, in which crate, in which shape and with which class are
  `design@knowledge-architect@changelog-entries`, `design@knowledge-architect@entry-owning-component`
  and `design@knowledge-architect@versioning-policy`: read the three whole before writing an entry.

2. **No operation that can lose content, committed or not.** Read its two homes whole before any
   operation of this point: `design@knowledge-architect@no-operation-loses-content`, which says what
   content loss is, and `design@knowledge-architect@history-edited-only-with-a-clean-tree`, which
   says when the branch's history may be edited and its two exceptions.

- **Before `git reset -- <path>`, run `git diff -- <path>`**: where it shows a difference, the
  working tree does not hold the staged content, and the reset loses it unless a commit holds it.
- **While uncommitted changes exist in the tree, run no operation that touches history, restores
  files, or removes a file that holds uncommitted content.** Examples (non-exhaustive):
  `reset --hard`, `checkout -- <path>`, `restore`, `clean`, `stash`, `commit --amend`, `rebase`,
  `rm -f`. The exceptions are those the second head admits: the finish of a stopped rebase, as
  point 3 does it, and `cargo klarch history reword`, which changes no tree, as the reword bullet
  below says.
- **Before applying a mutation that will need reverting, stage the file**, so the revert does not
  depend on a restore: the revert undoes the edit, and `git diff -- <path>` showing no difference
  with the staged copy confirms it.
- **Before the old head of a history edit of the branch is dropped**, an amend, a squash or a
  rebase, check that the tree was clean when it began, and that no content was lost:
  for a rewrite that keeps the base, `git diff <old-head> HEAD` is empty. For a rebase onto a
  moved base, compare the branch's own delta instead:
  `git range-diff <old-base>..<old-head> <new-base>..HEAD` reports every commit carried over.
  These comparisons alone cannot establish that historical documents survived.
  Follow Contribute to retrieve retired plans and reports from the proposed
  history and check the pointers people received. Keep the original commits
  reachable until you have made this check. After it, dropping the backup of the
  rewrite is no loss under the rule above.
- **To reword the message of a commit of the branch**, other than by an amend of the newest commit
  with a clean tree: write each new message to a file, run
  `cargo klarch history reword --message-for <commit> <file>`, the option
  repeated for each commit, which prints its plan and writes nothing, then the same command with
  `--apply`. It replaces only the messages it names, keeps every tree, checks that the tree at HEAD
  is unchanged, and keeps the old head in a backup ref, which it prints with the command that undoes
  the move and the one that drops the backup. Drop it once you have checked the result. It leaves the index
  and the working tree untouched, so it runs while uncommitted changes exist, per `design@knowledge-architect@history-edited-only-with-a-clean-tree`.
- **main's history is never rewritten**: the ruleset of
  `design@knowledge-architect@main-is-guarded-by-a-ruleset` blocks force pushes to main. It is the
  shared trunk. A pushed branch of your own may
  be rewritten and force-pushed, since origin holds the old head until then. A branch checked out in a
  worktree other than the one that rewrites it is rewritten only after that worktree is removed.
- To test a previous state of the project, take a slot of the pool at its commit,
  `cargo klarch worktree take --at <commit> --agent <name>`, and run
  `cargo klarch worktree release <take id>` once done. An experiment may edit, stage or make
  detached commits in its slot: release relinquishes all of them, and the next take or prune
  discards them. Keep durable work on a branch in a feature worktree, and leave branches, other
  shared refs, the stash and remotes untouched from a slot.
- **Confirm that what you committed is what you wrote** before moving on. A file reverted to an
  earlier state passes every check it passed then, so only this comparison finds it.

3. **The branch is rebased on main before review and merge**, so the tree the review reads is the
   tree that lands. Rebased only at the merge, every line the rebase changes has to be checked
   again, and may deserve another reading, as a repair does under Review. GitHub's ruleset refuses to merge a pull request whose
   branch is behind main, per `design@knowledge-architect@main-is-guarded-by-a-ruleset`; the local
   check below finds it earlier.

```sh
git fetch origin main
git merge-base --is-ancestor origin/main HEAD    # if false, rebase
```

**The rebase is `cargo klarch history move-commits --onto origin/main`**, its
plan run, then the same command with `--apply` where the plan run exits 0, per
`design@history@when-a-rewrite-stops`. It regenerates a
generated file in conflict that the commit's own regeneration writes. Where it refuses, exit 1,
moving nothing, as it does on any other conflict, the rebase is a hand rebase, `git rebase origin/main`.

During a hand rebase, resolve the authored inputs first. For example,
merge a crate's changelog by hand before regenerating the root changelog.
A history replay preserves historical handbook editions. For a conflict
in AGENTS.md or the handbook, inspect the two sides with
`git show :2:AGENTS.md` and `git show :3:AGENTS.md` or the corresponding
page path. A deletion can leave only one side. Look for independent
edits and untracked pages with `git status --untracked-files=all`.
Save any work that exists only in generated output before continuing.

If the stopped revision has the intended generator and source changes,
run `cargo klarch generate`. Compare the result with both sides before
staging. If regeneration refuses or loses an intended change, resolve
the discrepancy before continuing the rebase. See `design@check@check-publishes-the-generated-files-of-a-commit`.

**A stopped commit is finished with its own message, kept verbatim**: once the tree resolves the
conflict and is staged, `git commit -q --cleanup=verbatim -C REBASE_HEAD`, then
`git rebase --continue`, per `design@knowledge-architect@a-stopped-rebase-keeps-its-message`: a
plain `--continue` deletes every line of the message opening with `#`. The range-diff's
`@@ Commit message` hunks then show no change for any commit the rebase carried.

For final review, the pull request, CI, merge and cleanup, follow
the Contribute method in the handbook.

## Release status

**The crates are published on crates.io, and at least one consumer is known.**

- **The project stays at 0.x, and breaking changes stay allowed**, until the owner's word, per
  `design@knowledge-architect@stays-at-zero-x`. How each kind of change is versioned is
  `design@knowledge-architect@versioning-policy`.
- **A change's cost is first what a consumer could no longer do, and a migration is the lowest
  cost.** This is a restatement; its home is
  `design@knowledge-architect@capability-cost-before-migration`.
- **Do not argue a decision on the grounds that changing it later would be breaking.** This is a
  restatement; its home is `design@knowledge-architect@capability-cost-before-migration`.
