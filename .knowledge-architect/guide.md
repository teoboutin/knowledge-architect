# knowledge-architect

The Rust workspace checks project records and publishes the project handbook and provides tools through the CLI and MCP.
The goals are the project's, stated in the root's goals home, `register@goal`: a Component states none.

The repository is a virtual workspace with Components:

| Component | directory | what it is |
| --- | --- | --- |
| `knowledge-architect` | the root | the project itself |
| `cli` | crates/cli | package `knowledge-architect`: the binary `klarch`, the parsing of its commands, and the library a binary that registers an extension is written against |
| `check` | crates/check | package `knowledge-architect-check`: the checker library, and the logic of the commands that run it behind a typed API |
| `git` | crates/git | package `knowledge-architect-git`: the library that wraps git for the tools of knowledge-architect, the checker among them |
| `cargo-reader` | crates/cargo-reader | package `knowledge-architect-cargo-reader`: the library that reads what the tools of knowledge-architect need of Cargo: the facts of a `Cargo.toml`, and the run and the output of `cargo metadata` |
| `knowledge` | crates/knowledge | shared architecture of project and methodological knowledge, without a Rust crate |
| `model` | crates/model | package `knowledge-architect-model`: the library of what knowledge-architect reads of a project: the manifest, the walk, the parse, the entity table, phases 1 to 3 and the resolver |
| `query` | crates/query | package `knowledge-architect-query`: the library of the commands that read a project's record, or the changelogs of its dependencies, and run no check, behind a typed API |
| `transcript` | crates/transcript | package `knowledge-architect-transcript`: the library that reads an agent harness's session transcripts, behind a typed API |
| `worktree-pool` | crates/worktree-pool | package `knowledge-architect-worktree-pool`: the library that manages the clone's shared worktrees, with permanent detached slots leased to agents and feature worktrees for sessions |
| `local-state` | crates/local-state | shared clone storage and immutable files |
| `execution` | crates/execution | worker supervision and recovery |
| `journal` | crates/journal | searchable observations from a session and its workers |
| `agents` | crates/agents | package `knowledge-architect-agents` defines independent worker requests and outcomes |
| `methodology` | crates/methodology | package `knowledge-architect-methodology` assembles the handbook |
| `orchestration` | crates/orchestration | package `knowledge-architect-orchestration` coordinates project activities and evidence |
| `harnesses` | crates/harnesses | shared decisions about adapting harnesses |
| `claude` | crates/harnesses/claude | package `knowledge-architect-claude` runs local Claude Code workers |
| `codex` | crates/harnesses/codex | package `knowledge-architect-codex` runs local Codex workers |
| `history` | crates/history | package `knowledge-architect-history`: the library of the commands that rewrite a branch's history and answer queries over it, behind a typed API |
| `create` | crates/create | package `knowledge-architect-create`: the library that creates a project and adds a Component to one, behind a typed API |
| `testing` | crates/testing | package `knowledge-architect-testing`: what an extension's tests need to run the checks over a mock project, and this repository's mock projects with the tests over them |
| `gates` | crates/gates | package `knowledge-architect-gates`: the library that runs a project's merge gates |
| `mutate` | crates/mutate | package `knowledge-architect-mutate`: the library of the hand mutation, `cargo x mutate` |
| `xtask` | tools/xtask | the maintenance tool, `cargo x gates`, `cargo x mutate` and `cargo x transcript-kinds`; never published |

## Language, tone and style

### When presenting content to the user

Answer with precise content, not vague or ambiguous descriptions.

- For prose, a verbatim is better than a reformulation.
- For code, an example or a snippet is better than a description of the effect.

State the consequences of a request explicitly. Never assume the user has considered all of them.

### When writing into durable files in the project

- Prefer lists and tables over long prose paragraphs when listing different items.
- **Current reality only**: no history of changes outside a crate's CHANGELOG.md, no "formerly
  known as".

## Mechanical validation of documents

The manifest's pin, `checker-version`, is `"self"`, which the checker accepts only in the tree it
is built from, per `design@check@checked-sentinel-values`, so no version is pinned here.

## Where knowledge goes

Use these project homes alongside recording guidance.

| the statement is about | home | it leaves when |
| --- | --- | --- |
| context, review and owner rulings behind a substantial goal change | branch history, for example the commit adopting the change | keep the approved direction in the goal home |
| what project records can express and what readers can recover | `design-area@knowledge@project-knowledge` | the shared design changes |
| what makes methods discoverable, applicable and transferable | `design-area@knowledge@methodological-knowledge` | the shared design changes |
| decisions governing instructions delivered to adopting projects | `register@methodology@design` | the decision changes |
| what is outstanding about the agent configuration itself | the agent-config location's issue directory, `register@agent-config@issue` | the issue closes |
| how a user can use a published crate, beyond the general README | its `path@*@README.md`; its crates.io page is a short `CRATES-IO.md` in the crate, named by `readme` in its Cargo.toml, which points to the README and to docs.rs, per `design@knowledge-architect@crates-io-page-file` | the contract changes |
| the description of a crate's library API | the crate-level documentation of its lib.rs, which docs.rs renders | its contract changes |
| what a consumer must change, can start using, or will see agents do differently, per release | the CHANGELOG.md of each crate whose interface a consumer meets the change through, per `design@knowledge-architect@entry-owning-component`, for a change of the consumer interface that `design@knowledge-architect@this-repository-s-consumer-interface` lists: one section per version with an entry in that crate, and the `Next release` section; the CHANGELOG.md at the root is generated from them | a released section's content never changes; its structure may, and the `Next release` section may change at any time, per `design@knowledge-architect@changelog-section-fixed-at-release` |
| a finding read outside this project, in another project's source or documentation or in a specification, that a decision here leans on; a figure measured in another project is not this row's | `docs/grounding/<subject>.md` in the Component the decision belongs to | the source is superseded, or a better one lands |
| a Component that maintains the repository rather than shipping in it | `tools/<name>/`, one directory per tool | the tool is retired |
| selected retrospective reports | `path@knowledge-architect@docs/retrospective-reports/`, following `path@agent-config@intake.md` | preserve as received |

**Never record a number that will go stale, unless staleness is the point.** A figure carries the
claim it supports, the command that re-takes it, and the direction that would reopen the argument.
It does not carry the magnitude, which goes in the commit and cannot go stale there. A threshold, a
count over a frozen corpus, which names the corpus and the state it was counted in, and a zero keep
their digits, because in those the value _is_ the claim.
This rule does not bind an issue entry, whose numbers
use the cold-reader standard in issues guidance.

## Verify before relying on anything

Before editing Rust read development guidance and `path@agent-config@development.md`.
When testing agent behaviour follow `design@methodology@evidence-scope`.
Distinguish harness mechanics and observable actions from judgements about the
quality of synthetic work.
- Before diagnosing anything as a problem, run also:

```sh
ls docs/retrospective-reports/    # selected historical reports
```

## Verify mechanically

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
`cargo --locked x gates --locked --fail-fast --merge-ready --full --ci`. On Windows and macOS,
in a workflow that does not, per `design@knowledge-architect@other-systems-on-each-pull-request`,
and in a release on the three systems, per `design@knowledge-architect@release-platform-check`, it
is the same command without `--merge-ready`.
It does not stop at a
failure unless `--fail-fast` asks for it, per `design@gates@gates-run-all`. It writes each gate's
complete output under `path@knowledge-architect@target/gates/`, and prints one verdict line per
gate plus a distilled extract per failure; when the extract is not enough, the named log holds
every byte, per `design@gates@distill-over-full-logs`.

`cargo x gates` refuses a pipe on stdout outside GitHub Actions, per
`design@gates@gates-refuse-a-pipe`. When the text is wanted, redirect it to a
file under the ignored `target/` or outside the tree, as `path@xtask@README.md` shows: the gate `clean` counts
any other file no ignore rule covers, per `design@gates@the-clean-gate`.

`cargo klarch` runs the checker built from this checkout, in release mode. A single gate is still
run by hand when that is cheaper, by its command in the table "The gates, in cost order" of
`path@xtask@README.md`, read there before relying on one; `cargo klarch` stands for the
`cargo run` of its `check` and `commits` rows, the `doc` row gives the documentation build with the
variable that denies its warnings, and the `clippy-x86_64-pc-windows-gnu` row clippy for Windows with
its variables. The others:

```sh
cargo fmt --all --check
cargo klarch check
cargo klarch commits origin/main..HEAD
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --no-fail-fast
```

**Which gates you owe depends on what you touched.** Anything that writes a reference or touches a
register entry owes `cargo klarch check`. Any change to the Rust source owes fmt, clippy, clippy for
Windows, the documentation build and the test suite. A branch about to merge owes all of them: one
`cargo --locked x gates --merge-ready`.

## Working on the workflow

Use the feature checkout's Cargo alias. Reconnect MCP after changes to the binary,
branch or configuration. Read the source and its rationale, then inspect the actual
output for every affected role, including project additions and continuations.

Follow `design@knowledge-architect@workflow-findings-stay-here`. This repository owns
the methodology and checker. Route their defects as project findings even when met
outside the task. An item already fixed or recorded here needs no second copy in
either retrospective report. Use the same rule for audit findings.

## Git

Linear history, no merge commits, and no direct push to main, per `assumption@linear-development-history`,
`design@knowledge-architect@main-is-guarded-by-a-ruleset` and
`design@knowledge-architect@rebase-merge-alone`. Where a point or one of its bullets names a home,
it restates that home. Follow review guidance before merge.
**A scratch worktree made
only for temporary testing is outside every rule of this section**, such as the one an
adversarial reviewer runs mutations in, or a slot of `cargo klarch worktree` from its `take` to its
`release`, per `design@knowledge-architect@scratch-worktree-outside-git-rules`.

1. **The branch's commits and its changelog.**

- Once it holds a first commit, the branch is pushed, `git push -u origin <branch>`, and has no
  pull request until its work is ready, at point 4, per `design@knowledge-architect@ci-trigger-shape`.
  A history edit of the branch then drops no pushed commit, the loss
  `design@knowledge-architect@no-operation-loses-content` names: origin holds the last pushed head
  until the edited branch is force-pushed over it. A branch pushed only once its work is ready keeps
  every commit in one checkout until then, where a history edit or the loss of the checkout loses
  them.
- **A commit is pushed only after `cargo klarch commits` has passed on it**: in a command of its
  own, or behind `&&` on the bare check. A push after `;`, or after a check whose output went
  through a pipe in a shell without `pipefail`, runs whatever the check found. Its home is
  `design@knowledge-architect@push-after-the-commits-check`.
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
- **To reword the message of a commit of the branch**, other than by an amend of the newest commit
  with a clean tree: write each new message to a file, run
  `cargo klarch history reword --message-for <commit> <file>`, the option
  repeated for each commit, which prints its plan and writes nothing, then the same command with
  `--apply`. It replaces only the messages it names, keeps every tree, checks that the tree at HEAD
  is unchanged, and keeps the old head in a backup ref, which it prints with the command that undoes
  the move. It leaves the index and the working tree untouched, so it runs while uncommitted changes
  exist, per `design@knowledge-architect@history-edited-only-with-a-clean-tree`.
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
   tree that lands: rebased only at the merge, every line the rebase changes is read again, as a
   repair, per the merge predicate of point 5. GitHub's ruleset refuses to merge a pull request whose
   branch is behind main, per `design@knowledge-architect@main-is-guarded-by-a-ruleset`; the local
   check below finds it earlier.

```sh
git fetch origin main
git merge-base --is-ancestor origin/main HEAD    # if false, rebase
```

**The rebase is `cargo klarch history move-commits --onto origin/main`**, its
plan run, then the same command with `--apply` where the plan run exits 0, per
`design@history@fold-and-rebase-are-modes`. It regenerates a
generated file in conflict that the commit's own regeneration writes. Where it refuses, exit 1,
moving nothing, as it does on any other conflict, the rebase is a hand rebase, `git rebase origin/main`.

A hand rebase that stops on a conflict in a generated file, a handbook page or the CHANGELOG.md at the
root, is resolved by regenerating it: `cargo klarch generate`, then `git add` on the file. Its content is computed, so no hand merge is
needed and none is lost. A conflict in a crate's CHANGELOG.md, which is hand-written, is merged by
hand first: every writer of the generated files refuses, writing none, while a crate's changelog
holds a line it cannot read, a conflict marker among them, per
`design@model@assembled-file-not-overwritten`.

**A stopped commit is finished with its own message, kept verbatim**: once the tree resolves the
conflict and is staged, `git commit -q --cleanup=verbatim -C REBASE_HEAD`, then
`git rebase --continue`, per `design@knowledge-architect@a-stopped-rebase-keeps-its-message`: a
plain `--continue` deletes every line of the message opening with `#`. The range-diff's
`@@ Commit message` hunks then show no change for any commit the rebase carried.

4. **Work is reviewed before any merge to main.**

- Obtain independent scrutiny of the branch before merging. Ask independent readers
  directly or use the managed review operation. Choose coverage according to the
  consequences. A single reader checking an issue against its source can be enough.
- Verify findings against their sources. Check repairs and any new risks they introduce.
  Use point 2 to append or fold repairs so each commit passes.
- Once the branch is ready, proceed through point 5 without asking again. Wait if the
  owner asked to see the result first or if a question put to them remains open.
  This standing permission to integrate does not authorize publication.
- Once the branch is rebased and the repairs are pushed, open its pull request, not as a draft,
  with its title and body given so that no prompt waits: `gh pr create --fill`, or
  `gh pr create --title <title> --body <body>`, per `design@knowledge-architect@ci-trigger-shape`.
  That starts CI, and every later push to it re-runs it.
- **After the pull request is opened, and after each push to it, wait for CI with the watch of the
  head's run**, never of the branch's latest run, per `design@knowledge-architect@watch-the-head-run`,
  run as one background command, which re-invokes the session when it exits. It reads the run from
  the pull request's check `check` once GitHub's head of the pull request is `HEAD`; it exits 3
  while the pull request conflicts with main, on which GitHub starts no run, and runs the watch
  again while a watch ends on an error of `gh` before its run completes:

```sh
until id=$(gh pr view --json headRefOid,statusCheckRollup -q "select(.headRefOid == \"$(git rev-parse HEAD)\") | .statusCheckRollup[] | select(.workflowName == \"ci\" and .name == \"check\") | .detailsUrl | capture(\"/runs/(?<id>[0-9]+)/\").id") && [ -n "$id" ]; do [ "$(gh pr view --json mergeable -q .mergeable)" != CONFLICTING ] || { echo "the pull request conflicts with main: rebase, per point 3"; exit 3; }; sleep 10; done; until gh run watch "$id" --exit-status; do [ "$(gh run view "$id" --json status -q .status)" != completed ] || { gh run view "$id" --exit-status > /dev/null; exit; }; sleep 10; done
```

5. **When CI passed on the current head, merge the pull request through GitHub.** main accepts
   no direct push, per `design@knowledge-architect@main-is-guarded-by-a-ruleset`, and takes a rebase
   merge, per `design@knowledge-architect@rebase-merge-alone`: a ruleset requires a pull request whose branch is up to date with main and
   whose CI check passed, and a linear history. The merge predicate:

```sh
git fetch origin main
git merge-base --is-ancestor origin/main HEAD    # still true, or go back to point 3; a line the
                                                 # branch adds or removes that the rebase changed,
                                                 # as `range-diff` shows, is reviewed as a repair is,
                                                 # under review guidance
gh pr view <branch> --json headRefOid             # equal to `git rev-parse HEAD`
gh pr view <branch> --json statusCheckRollup -q '.statusCheckRollup[] | select(.workflowName == "ci" and .name == "check") | .conclusion'
                                                 # SUCCESS: the check `check` of the latest run of
                                                 # ci.yml on that head
gh pr merge <branch> --rebase                    # no `--delete-branch`: the exit deletes the local
                                                 # branch, and what `gh` does in a feature worktree
                                                 # while the main checkout holds main is unmeasured
```

After confirming the merge, check for uncommitted changes and local files worth keeping.
Return to the principal checkout. Remove the finished feature worktree with
`git worktree remove <path>` only when clean. Delete the merged remote branch with
`git push origin --delete <branch>`.

- The check `check` of the pull request's head is read, rather than `gh run list --commit`, which
  can list no run for minutes after the run exists, the exit code of `gh pr checks`, or any run of
  another workflow, per `design@knowledge-architect@the-merge-waits-for-a-successful-run-on-the-head`:
  a run of `platforms.yml` is no merge verdict.
- **After the merge, read the run of `platforms.yml` on the pull request's last head, once it has
  finished**, per `design@knowledge-architect@post-merge-platform-read`, read whole. The command,
  run as one background command, reads the checks of the merged pull request's last head itself,
  waits until `platforms.yml` reports a check and each reports `COMPLETED`, its test computed in
  the query with no pipe, then prints them:
  `until n=$(gh pr view <number> --json statusCheckRollup -q '[.statusCheckRollup[] | select(.workflowName == "platforms")] | if length == 0 then 1 else map(select(.status != "COMPLETED")) | length end') && [ "$n" = 0 ]; do sleep 30; done; gh pr view <number> --json statusCheckRollup -q '.statusCheckRollup[] | select(.workflowName == "platforms") | [.name, .status, .conclusion] | @tsv'`.
- GitHub's rebase merge gives main the branch's commits with the same trees and messages, and new
  SHAs, **except a commit that changes no file, which it drops**:
  a record carried by a message alone rides on a commit that changes a file. So **neither a commit message nor a document cites the
  SHA of a commit of its own branch**: name that commit by its subject. A SHA already on main may
  be cited. `cargo klarch commits` refuses such a citation, per
  `design@check@branch-shas-are-refused`. Its homes are
  `design@knowledge-architect@no-branch-sha-is-cited` and
  `design@knowledge-architect@a-record-rides-on-a-commit-that-changes-a-file`.
- A merge to main publishes nothing. A release is a separate procedure, per
  `design@knowledge-architect@publish-after-merge`.
- **A merge that adds a published crate, or removes one whose only version on crates.io is its
  placeholder, is followed by the owner's publish, or deletion, of that placeholder**, as
  the placeholder procedure in `path@agent-config@release.md` says: tell the owner once the merge has landed.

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
