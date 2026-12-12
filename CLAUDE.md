@.claude/knowledge-architect/PRIMER.md

# knowledge-architect

A documentation checker and an agent workflow, shipped as Rust crates. The checker verifies that a project's documents meet the rules it holds and those the project declares, through declared registers and checked references. The workflow is a set of agent skills that the checker embeds and writes
into a project on request.
The goals are the project's, stated in the root's goals home, `register@goal`: a Component states none.

The repository is a virtual workspace with Components:

| Component | directory | what it is |
| --- | --- | --- |
| `knowledge-architect` | the root | the project itself |
| `cli` | crates/cli | package `knowledge-architect`: the binary `klarch`, the parsing of its commands, and the library a binary that registers an extension is written against |
| `check` | crates/check | package `knowledge-architect-check`: the checker library, and the logic of the commands that run it or install the workflow behind a typed API |
| `git` | crates/git | package `knowledge-architect-git`: the library that wraps git for the tools of knowledge-architect, the checker among them |
| `cargo-reader` | crates/cargo-reader | package `knowledge-architect-cargo-reader`: the library that reads what the tools of knowledge-architect need of Cargo: the facts of a `Cargo.toml`, and the run and the output of `cargo metadata` |
| `model` | crates/model | package `knowledge-architect-model`: the library of what knowledge-architect reads of a project: the manifest, the walk, the parse, the entity table, phases 1 to 3 and the resolver |
| `query` | crates/query | package `knowledge-architect-query`: the library of the commands that read a project's record, or the changelogs of its dependencies, and run no check, behind a typed API |
| `transcript` | crates/transcript | package `knowledge-architect-transcript`: the library that reads an agent harness's session transcripts, behind a typed API |
| `worktree-pool` | crates/worktree-pool | package `knowledge-architect-worktree-pool`: the library that keeps the worktrees a clone holds under git's common directory, a pool of permanent detached slots, one leased to each agent of a batch, and the feature worktrees of sessions, behind a typed API |
| `history` | crates/history | package `knowledge-architect-history`: the library of the commands that rewrite a branch's history and answer queries over it, behind a typed API |
| `create` | crates/create | package `knowledge-architect-create`: the library that creates a project and adds a Component to one, behind a typed API |
| `agent-skills` | crates/agent-skills | package `knowledge-architect-agent-skills`: the text the checker installs into a project |
| `testing` | crates/testing | package `knowledge-architect-testing`: what an extension's tests need to run the checks over a mock project, and this repository's mock projects with the tests over them |
| `gates` | crates/gates | package `knowledge-architect-gates`: the library that runs a project's merge gates |
| `mutate` | crates/mutate | package `knowledge-architect-mutate`: the library of the hand mutation, `cargo x mutate` |
| `xtask` | tools/xtask | the maintenance tool, `cargo x gates`, `cargo x skill`, `cargo x mutate` and `cargo x transcript-kinds`; never published |

## Language, tone and style `##language-and-style`

Here `primer@working-prose` binds every text a session writes, text end users read included.

### When presenting content to the user

Answer with precise content, not vague or ambiguous descriptions.

- For prose, a verbatim is better than a reformulation.
- For code, an example or a snippet is better than a description of the effect.

State the consequences of a request explicitly. Never assume the user has considered all of them.

### When writing into durable files in the project

- Prefer lists and tables over long prose paragraphs when listing different items.
- **Current reality only**: no history of changes outside a crate's CHANGELOG.md, no "formerly
  known as".

## Mechanical validation of documents `##mechanical-validation`

The manifest's pin, `checker-version`, is `"self"`, which the checker accepts only in the tree it
is built from, per `design@check@checked-sentinel-values`, so no version is pinned here.

## Where knowledge goes `##where-knowledge-goes`

This repository's own rows, each refining or adding to the primer's, per
`design@agent-skills@knowledge-table-home`:

| the statement is about | home | it leaves when |
| --- | --- | --- |
| a decision about the published workflow: what the installed text tells every adopting project | the agent-skills design home, `register@agent-skills@design`; this repository follows the published workflow, with the departures this file states | the decision changes |
| what is outstanding about the agent configuration itself | the agent-config location's issue directory, `register@agent-config@issue` | the issue closes |
| how a user can use a published crate, beyond the primer's README row | its `path@*@README.md`; its crates.io page is a short `CRATES-IO.md` in the crate, named by `readme` in its Cargo.toml, which points to the README and to docs.rs, per `design@knowledge-architect@crates-io-page-file` | the contract changes |
| the description of a crate's library API | the crate-level documentation of its lib.rs, which docs.rs renders | its contract changes |
| what a consumer must change, can start using, or will see agents do differently, per release | the CHANGELOG.md of each crate whose interface a consumer meets the change through, per `design@knowledge-architect@entry-owning-component`, for a change of the consumer interface that `design@knowledge-architect@this-repository-s-consumer-interface` lists: one section per version with an entry in that crate, and the `Next release` section; the CHANGELOG.md at the root is generated from them | a released section's content never changes; its structure may, and the `Next release` section may change at any time, per `design@knowledge-architect@changelog-section-fixed-at-release` |
| a finding read outside this project, in another project's source or documentation or in a specification, that a decision here leans on; a figure measured in another project goes to what it serves, per `primer@where-knowledge-goes` | `docs/grounding/<subject>.md` in the Component the decision belongs to | the source is superseded, or a better one lands |
| a Component that maintains the repository rather than shipping in it | `tools/<name>/`, one directory per tool | the tool is retired |
| the analysis of a workflow file or an audit file this repository receives, or of its own retrospective project file, the outcome of each finding, and the owner's ruling on each one the owner holds, refining the primer's row for a project's retrospective file | one file per received file in `path@knowledge-architect@docs/retrospective-reports/`, per `design@knowledge-architect@committed-findings-analysis`, written under `skill@knowledge-architect-retrospective-intake` with what `skill@klarch-retrospective-intake` adds | the commit that carries out its last outcome, or a later commit of the same branch, deletes it |

**The primer's last row, ask the owner, is for a statement with no home, not for a choice between
two**, per `skill@knowledge-architect-agent-configuration@project-knowledge-rows`, read whole before
adding a row.

**Never record a number that will go stale, unless staleness is the point.** A figure carries the
claim it supports, the command that re-takes it, and the direction that would reopen the argument.
It does not carry the magnitude, which goes in the commit and cannot go stale there. A threshold, a
count over a frozen corpus, which names the corpus and the state it was counted in, and a zero keep
their digits, because in those the value _is_ the claim.
An issue entry keeps its magnitudes, per the cold-reader standard of
`skill@knowledge-architect-issue-tracking`.

## Verify before relying on anything `##verify-before-relying`

`primer@verify-before-relying` holds the rules. This repository adds three:

- **Before touching the code of a Component, ground first, per
  `skill@knowledge-architect-development@ground-before-editing` and
  `skill@klarch-development@ground-in-this-repository`.**
- **No run is built to observe how an agent follows the workflow's instructions**, whether to
  originate an edit, choose a shape, accept a piece of work or check that a text runs as written;
  the harness's mechanics, such as one dispatch of a new agent to see that its tools are granted,
  and the checker's and the installer's behaviour tested over mock projects are admitted, per
  `design@agent-skills@synthetic-evidence-not-built`.
- Before diagnosing anything as a problem, run also:

```sh
ls docs/retrospective-reports/    # the retrospective analyses whose outcomes are not all carried out
ls docs/audit-reports/            # the audit report files whose outcomes are not all carried out
ls docs/goal-reviews/             # the records of goal-setting batches whose goals are not all ruled
```

## Verify mechanically `##verify-mechanically`

The gates are how a session checks that it broke nothing project-wide. **One command runs every
gate, and its exit code is trustworthy:**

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

**Do not filter the tool's output through pipes.** A hand-built filter pipeline hides lines,
and loses the exit code in a shell without `pipefail`. `cargo x gates` refuses a pipe on stdout for that reason, outside GitHub
Actions, per `design@gates@gates-refuse-a-pipe`. When the text is wanted, redirect it to a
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
Windows, the documentation build and the test suite. Every commit owes `commits`: its message and its tree. **Its range, after each commit, is the
whole branch, `cargo klarch commits origin/main..HEAD`.** The range is the whole branch because this repository refuses citations of its branch's own
commits by SHA, and `commits` sees a citation only of a commit in the range it judges, per
`design@check@branch-shas-are-refused`; the checker-side fix is
`issue@check@branch-sha-citations-are-judged-within-the-range-only`. A commit whose message fails
`commits` is repaired by a reword, per `## Git` point 2. A branch about to merge owes all of them: one
`cargo --locked x gates --merge-ready`.

## Skills `##repository-skills`

**A skill is one activity**: the scope over which a complete set of procedures makes sense, per
`skill@knowledge-architect-agent-configuration@where-text-goes`. Read the matching skill before
doing that kind of work.

**This repository installs its own skills**, with `cargo klarch install-agent-skills`, and
commits them under .claude. The harness lists each installed skill with its description, so a
session finds which applies there. An axis of a review named by an agent, installed or the
project's own, is dispatched as that agent, and any other axis as a fresh general-purpose
subagent, per
`skill@knowledge-architect-review`, but for the agent the next paragraph names.

**A session whose branch changes or adds a skill or an agent under .claude, which
`git diff --name-only origin/main...HEAD -- .claude/` lists, follows the branch's copy, not the one the
harness loaded.** The harness loads the skills and the agents from the directory a session starts
in, the main checkout, and keeps them after a `cd`, so the Skill tool, under a skill's own
name, and a dispatch by agent type give the main branch's copy, per
`design@agent-skills@no-remedy-for-the-main-branch-copies`. Such a skill is read whole
from the feature worktree's file with Read, in place of the Skill tool. Such an agent, dispatched at
any step, goes out as a general-purpose agent whose brief opens with the feature worktree's agent
file, body included, in place of the dispatch as that agent that the paragraph above and
`skill@knowledge-architect-review` give: this repository's branches often rewrite the installed
reviewers, and a branch that rewrites one would otherwise be judged by the copy it replaces. The
session ranked that judgement above the reads this costs a session, over no mitigation, which no
goal ranks; it reopens on a review that passed a branch which the branch's own new reviewer, run
afterwards, would have failed.

**A finding of the level `entries` of `[walk.citation-free]` names an installed copy under .claude,
which is never edited: its repair is in the copy's source under `path@agent-skills@content/`,
then `cargo klarch install-agent-skills`**, per `design@agent-skills@shipped-text-cites-no-entry`.
The finding's message names the copy alone, per
`design@check@installed-copies-read-at-the-level-entries`.

**Grounding in what a shipped skill, agent, saved workflow or the primer says, and why, goes
through `cargo x skill <name>`**, whose usage is `path@xtask@README.md`: the installed copy of a
skill, an agent or the primer holds none of the `%%` comments, which carry the reasons and the
citations of the record, per `design@agent-skills@shipped-text-line-comments`, and the source file
alone names each fragment by a placeholder. A check of the text as it ships still reads the
installed copy.

**This repository's own skills and agents take the prefix `klarch-`, the binary's name**, not the
project's name that `design@agent-skills@project-name-prefix` gives: a name beginning with
`knowledge-architect-` is the installer's namespace, so the checker reports such a skill as
unshipped, per `design@check@owned-namespace-check`, and the install deletes it.

**The findings of both files of `skill@knowledge-architect-retrospective`, and those of the
agentic-workflow axis of `skill@knowledge-architect-project-audit` on the installed text, are handled
here as `design@knowledge-architect@workflow-findings-stay-here` says, read whole.** **So is an
item met outside the task whose fix lies in the installed text or in the checker**: here both are
this project's own, so it takes the rows of `primer@met-outside-the-task`, never the workflow's
file, per that head. **The retrospective's rule that an item already recorded or fixed is no finding
of the project's file, in `skill@knowledge-architect-retrospective@what-it-examines`, holds here
for the workflow's file too**, per that head, since an issue entry or a fix here is the workflow's
own; here it prevails over a standing question that makes such an item also a finding on the
checker. Each repair of
an audit's finding on the installed text, its proposal and its check included, is written as
`path@agent-skills@CLAUDE.md`, "Editing an installed skill or agent", says, read whole, per that
head. The
audit's checker-rules auditors, L7, also read the checker's design home, `register@check@design`,
and the principles of the root's principles home, `register@principle`, whose `**Constrains:**`
list names `check`, beside its README: the installed lens names the README alone, since an
adopting project holds no design home of the checker, and here the checker's rules are decided in
those two homes.

## Git `##git-workflow`

Linear history, no merge commits, and no direct push to main, per `goal@serves-one-kind-of-project`,
`design@knowledge-architect@main-is-guarded-by-a-ruleset` and
`design@knowledge-architect@rebase-merge-alone`. Where a point or one of its bullets names a home,
it restates that home; the review before a merge is the installed workflow's,
`skill@knowledge-architect-review`; the rest, and the commands and procedures that carry those rules
out, are this file's own. **A scratch worktree made
only for temporary testing is outside every rule of this section**, such as the one an
adversarial reviewer runs mutations in, or a slot of `cargo klarch worktree` from its `take` to its
`release`, per `design@knowledge-architect@scratch-worktree-outside-git-rules`.

1. **All work happens on a branch.**

- No exception by size or kind.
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
- A repair folded into an earlier commit, per `primer@branch-commits`, uses the procedure of
  point 2.
- **The branch writes its changelog entries**, in the `Next release` section of the CHANGELOG.md
  of each crate under crates/ whose interface a consumer meets the change through, per
  `design@knowledge-architect@the-branch-writes-its-changelog-entries`; `cargo klarch check` judges
  each file's shape. The CHANGELOG.md at the root is assembled from them: after editing an entry,
  run `cargo klarch index`, or `cargo klarch check --fix`, which writes it. Which change gets an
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
  `cargo klarch history reword --base origin/main --message-for <commit> <file>`, the option
  repeated for each commit, which prints its plan and writes nothing, then the same command with
  `--apply`. It replaces only the messages it names, keeps every tree, checks that the tree at HEAD
  is unchanged, and keeps the old head in a backup ref, which it prints with the command that undoes
  the move. It leaves the index and the working tree untouched, so it runs while uncommitted changes
  exist, per `design@knowledge-architect@history-edited-only-with-a-clean-tree`.
- **To fold a repair into an earlier commit**, as `primer@branch-commits` says, give each run
  `--base origin/main`: the manifest declares no `[history] base`.
- **main's history is never rewritten**: the ruleset of
  `design@knowledge-architect@main-is-guarded-by-a-ruleset` blocks force pushes to main. It is the
  shared trunk. A pushed branch of your own may
  be rewritten and force-pushed, since origin holds the old head until then. A branch checked out in a
  worktree other than the one that rewrites it is rewritten only after that worktree is removed.
- To test a previous state of the project, take a slot of the pool at its commit,
  `cargo klarch worktree take --at <commit> --agent <name>`, and run
  `cargo klarch worktree release <take id>` once done. The session enters the slot by no `cd` and
  by no edit there, per `skill@knowledge-architect-review@review-invariants`: it briefs an agent with
  the slot, or names the slot's path in each command it runs.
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

**The rebase is `cargo klarch history move-commits --onto origin/main --base origin/main`**, its
plan run, then the same command with `--apply` where the plan run exits 0, per
`design@history@fold-and-rebase-are-modes`. It regenerates a
generated file in conflict that the commit's own regeneration writes. Where it refuses, exit 1,
moving nothing, as it does on any other conflict, the rebase is a hand rebase, `git rebase origin/main`.

A hand rebase that stops on a conflict in a generated file, an `index.md` or the CHANGELOG.md at the
root, is resolved by regenerating it: `cargo klarch index`, then `git add` on the file. Its content is computed, so no hand merge is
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

- **Once the branch's work is done and nothing waits on the owner's word, run the review, then
  the steps of point 5 through the merge, without asking the owner first.** This bullet is this
  file's own: the owner's standing instruction for every branch. A merge is no action that cannot
  be undone, per `design@agent-skills@questions-go-to-their-authority`, so
  `goal@the-owner-decides` leaves it to the project; without this instruction the harness asks
  before a merge to main. Something waits on the owner's word while a question, a default or a
  review item put to the owner, per `primer@question-authority`, has no answer, or the owner asked
  to see the work first.
- Use `skill@knowledge-architect-review` before the merge.
- The axes are those `skill@knowledge-architect-review@review-axes` says the review before a
  merge owes.
- A repair, a repaired commit message and the record of the review land as
  `skill@knowledge-architect-review@what-review-leaves` says, read whole, by the procedures of
  point 2. The decision is `design@agent-skills@review-repair-appended-or-folded`.
- Every finding gets one of the outcomes of `skill@knowledge-architect-review@what-review-leaves`: repaired, opened as an
  issue entry per `skill@knowledge-architect-issue-tracking`, or judged to need nothing, with the
  reason.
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
                                                 # per `skill@knowledge-architect-review@what-review-leaves`
gh pr view <branch> --json headRefOid             # equal to `git rev-parse HEAD`
gh pr view <branch> --json statusCheckRollup -q '.statusCheckRollup[] | select(.workflowName == "ci" and .name == "check") | .conclusion'
                                                 # SUCCESS: the check `check` of the latest run of
                                                 # ci.yml on that head
gh pr merge <branch> --rebase                    # no `--delete-branch`: the exit deletes the local
                                                 # branch, and what `gh` does in a feature worktree
                                                 # while the main checkout holds main is unmeasured
```

Then the exit of `primer@feature-worktrees`, and the remote branch deleted:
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
  `skill@klarch-release@new-crate-placeholder` says: tell the owner once the merge has landed.

## Release status `##release-status`

**The crates are published on crates.io, and at least one consumer is known.**

- **The project stays at 0.x, and breaking changes stay allowed**, until the owner's word, per
  `design@knowledge-architect@stays-at-zero-x`. How each kind of change is versioned is
  `design@knowledge-architect@versioning-policy`.
- **A change's cost is first what a consumer could no longer do, and a migration is the lowest
  cost.** This is a restatement; its home is
  `design@knowledge-architect@capability-cost-before-migration`.
- **Do not argue a decision on the grounds that changing it later would be breaking.** This is a
  restatement; its home is `principle@no-future-breaking-cost-argument`.
