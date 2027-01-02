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
- Keep release history in changelogs.

## Mechanical validation of documents

The manifest's pin, `checker-version`, is `"self"`, which the checker accepts only in the tree it
is built from, per `design@check@self-and-fixture-pins-are-confirmed-by-the-build`, so no version is pinned here.

## Where knowledge goes

Use these project homes alongside recording guidance.

| Question | Where to look |
| --- | --- |
| context, review and owner rulings behind a substantial goal change | branch history, for example the commit adopting the change |
| what project records can express and what readers can recover | `design-area@knowledge@project-knowledge` |
| what makes methods discoverable, applicable and transferable | `design-area@knowledge@methodological-knowledge` |
| decisions governing instructions delivered to adopting projects | `register@methodology@design` |
| what is outstanding about the agent configuration itself | the agent-config location's issue directory, `register@agent-config@issue` |
| how a user can use a published crate, beyond the general README | its `path@*@README.md`; its crates.io page is a short `CRATES-IO.md` in the crate, named by `readme` in its Cargo.toml, which points to the README and to docs.rs, per `design@knowledge-architect@package-include-whitelist` |
| the description of a crate's library API | the crate-level documentation of its lib.rs, which docs.rs renders |
| what a consumer must change, can start using, or will see agents do differently, per release | the CHANGELOG.md of each crate whose interface a consumer meets the change through, per `design@knowledge-architect@changelog-entries`, for a change of the consumer interface that `design@knowledge-architect@this-repository-s-consumer-interface` lists: one section per version with an entry in that crate, and the `Next release` section; the CHANGELOG.md at the root is generated from them |
| a Component that maintains the repository rather than shipping in it | `tools/<name>/`, one directory per tool |
| selected retrospective reports | `path@knowledge-architect@docs/retrospective-reports/`, following `path@agent-config@intake.md` |

**Distinguish a measurement from a changing inventory.** When a past
measurement explains a choice, give its date or revision, conditions
and source. Explain how to repeat it and what would reopen the choice.
For a changing quantity such as the number of open issues, give the
command that answers the question today. Preserve the observed value
when the observation itself matters, including in an issue.

To read what the owner said behind a design, see `grounding@methodology@exchanges-with-the-owner`.

This repository is public. Before you push a discussion that you archive, as Contribute describes, show the owner the file and wait until they allow its publication. Leave out
what concerns their other projects or their personal configuration.

## Verify before relying on anything

When testing agent behaviour follow `design@methodology@quality-of-a-method-is-judged-in-real-work`.
Distinguish harness mechanics and observable actions from judgements about the
quality of synthetic work.

Before diagnosing a problem here, check the selected retrospective reports
alongside the issue search described in the investigation method.

```sh
ls docs/retrospective-reports/    # selected historical reports
```

### See what your change may make false elsewhere

`cargo klarch search --change` lists the places to look at, uncommitted edits included. We are trying it out.

- Consider it once the first draft of a change to the code or the record stands. Open each entry that your change could concern. A row shows one sentence, and the false one is often elsewhere in the entry.
  With `--base <rev>` it starts from another branch than main.
- Run `cargo klarch generate` before it, so that it sees what the published pages lost.
- Leave it out of the assignments of reviewers. After the review, compare the false statements that they found with your lists. Add a row to `issue@query@does-a-list-of-affected-places-help` in the same
  branch, and say there why the lists lacked one.

## Verify mechanically

When creating a temporary directory in a test, follow
`principle@test-scratch-lifetime`. Keep `TMPDIR` outside every project when you run the suite. You can run it from
`git rebase -x` or a hook on Linux and macOS, per `design@knowledge-architect@tests-apart-from-the-callers-git`.

For mutations of Cargo configuration or code built into xtask, see
`path@xtask@README.md` before choosing a checkout. What `target/` holds and who may delete it is
`design@knowledge-architect@target-directory`.

The project's one gates command is:

```sh
cargo x gates
```

Which gates it runs is `design@xtask@gates-list-primary-home`. `path@xtask@README.md` has the command of each.
CI runs the same tool on every push to an open pull request. On Linux the command is
`cargo --locked x gates --locked --fail-fast --merge-ready --full`, and a merge waits for it. Windows runs
the same without `--merge-ready` and holds nothing, and macOS runs each week and before a release, per
`design@knowledge-architect@blocking-jobs`. `design@xtask@ci-differs-by-flags` explains the options.

Every gate runs, even after a failure, unless you pass `--fail-fast`. The last line of the report says
`gates ok` or `gates FAILED` and names what failed. If it is missing, the run was stopped. When the report does not explain a
failure, read the complete output in `path@knowledge-architect@target/gates/`. The next run removes it, except for
what failed gates printed, which stays in failed/ below it.

Redirect the report to a file under the ignored `target/` or outside the tree, as `path@xtask@README.md` shows. The gate
`clean` counts a new file anywhere else. After a pipe the exit code is usually that of the reader, so keep a push or a merge
out of such a command. See `design@gates@a-pipe-on-the-report`.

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

The gate `commits` checks each message of the branch and the files of the newest commit. After a commit,
`cargo klarch commits` does it for that commit alone. See `design@xtask@checking-contribution-history`.

## Working on the workflow

The owner expects most changes to the methods and the handbook to need no plan before the work, since they only change prose. Propose one at the close of a discussion if yours differs.

Use the feature checkout's Cargo alias. Read the source and its rationale, then inspect the actual
output for every affected role, including project additions and continuations.

Use comments for checked citations in every Rust directory listed as
`checker source` by `cargo klarch check`. These include libraries linked
into the checker, even when their main purpose lies elsewhere.
See `design@check@checker-source-literals-are-data` for the scope of the
exception for string literals.

Follow `design@knowledge-architect@workflow-findings-stay-here`. This repository owns
the methodology and checker. Route their defects as project findings even when met
outside the task. A session report can mention an item that is already fixed or
recorded here in a few words. It needs no second account of it, and neither does an audit.

## Git

Work reaches main through a pull request that contains main and whose check has passed.
`design-area@knowledge-architect@reaching-main` explains the reasons. Inside a slot of
`cargo klarch worktree`, an experiment can edit, commit and reset as it likes, and none of this
section applies except the last part.

### Commit and push as you go

- **Push the branch once it has a commit**, with `git push -u origin <branch>`. Until then your
  checkout is the only copy. Open the pull request when the work is ready, as
  Contribute describes.
- **Run `cargo klarch commits` before the push.** It checks the newest commit, whose message an amend still repairs.
  Give it `origin/main..HEAD` after several commits or a rewrite. The gates and CI check that range too, later. Keep the push in a command of its own or behind `&&`
  on the plain check. After `;`, or when the check goes through `tail`, a failed check does not stop the push.
- **Name a commit of your own branch by its subject.** The merge gives every commit a new SHA. One
  that is already on main can be cited.
- **Give a message you want to keep a commit that changes a file.** The merge drops the others.
- **Write the changelog entry on the branch**, under `Next release` of the crate through which a
  project meets the change. `design@knowledge-architect@changelog-entries` says which changes need one,
  in which category and where, and `design@knowledge-architect@versioning-policy` gives the class. Then run
  `cargo klarch generate`, which rebuilds the CHANGELOG.md at the root.

### Look before a command that discards

The section "Can you go back after a trial?" of .knowledge-architect/handbook/methods/implement.md says how. It holds for
edits of documentation and records too. Here also mind the following.

- Staging a file before a trial is enough if you undo the trial by hand
  or with `git restore <path>`. `git reset` and `git checkout HEAD` also discard what is staged.
- After a commit, look at what it holds with `git show --stat`. A file that went back to an older state passes every check.

See `design@knowledge-architect@git-typed-by-hand`.

### Rewrite your own branch, then compare

You may rewrite and force-push a branch of your own. Nobody rewrites main. Start with everything
committed, and note `git rev-parse HEAD`, so that you can compare the result with the old head.

| You want to | Use |
| --- | --- |
| Repair the newest commit | `git commit --amend`, with nothing open except what you staged for it |
| Change a message further back | Write it to a file. Run `cargo klarch history reword --message-for <commit> <file>`, read its plan, then add `--apply`. It touches no file, so other edits can stay open. For one word in several messages, name the commits and give `--replace '<old>' '<new>'`. |
| Repair an older commit | Commit the repair with `git commit --fixup <commit>`, then fold it with `cargo klarch history squash-scattered --fixups`. If that is refused because a later commit touched the same lines, give the repair an ordinary message and leave it as a commit of its own. |
| Gather the commits of records | `cargo klarch history squash-scattered`, as .knowledge-architect/handbook/methods/contribute.md describes. |
| Split commits that hold code and records | `cargo klarch history split-by-path` with the groups below |
| Move onto a newer main | `cargo klarch history move-commits --onto origin/main`, see below |

Some Markdown here belongs to the code, namely the handbook sources, the test projects and what `init` writes. Working documents and archives have to stay
in commits of their own. So split with these groups, and gather only the ids of `records`.

```sh
cargo klarch history split-by-path --group 'records=*.md' \
  --group 'records=:(exclude)crates/knowledge/methodology/src' --group 'records=:(exclude)crates/testing/tests' \
  --group 'records=:(exclude)crates/cli/src' --group 'records=:(exclude)docs/work' \
  --group 'records=:(exclude).knowledge-architect/history' \
  --group 'kept=docs/work' --group 'kept=.knowledge-architect/history'
```

Compare afterwards. With the same base, `git diff <old-head> HEAD` is empty, or shows what you staged for an amend. With a new base,
`git range-diff <old-base>..<old-head> <new-base>..HEAD` shows each commit beside its replacement. Neither
tells you that a plan or a report disappeared from the middle of the branch, which Contribute explains how to check.
The `history` commands keep the old head and print how to drop it. Drop it once you have checked. Look for a forgotten
`fixup!` in `git log`, since no check reports one.

Check the messages again before pushing, because an
older one can cite something main has removed since.

After a rebase by hand, a generated file can be wrong although Git merged it without a conflict. See
`design@history@when-a-rewrite-stops` for the way out. Push the rewritten branch with `git push --force-with-lease`.

### Bring the branch up to date before the review

Then the reader sees what will land. GitHub refuses a branch that lacks part of main.

```sh
git fetch origin main
git merge-base --is-ancestor origin/main HEAD    # exit 1: move the branch
cargo klarch history move-commits --onto origin/main
```

The last command prints a plan. Run it again with `--apply` when it exits 0. It rebuilds generated files. When it
stops, it has moved nothing and says why. For a conflict, rebase by hand with `git rebase origin/main`.

During a rebase by hand:

1. Resolve the files people write first, such as the changelog of a crate or a handbook source.
2. For AGENTS.md and the handbook, compare both sides with `git show :2:<path>`, which is main, and `git show :3:<path>`,
   which is your commit. One can be missing after a deletion. If someone edited only the generated file, or left an untracked page in
   the handbook, save that work in its source. The next step overwrites the first and deletes the second.
3. Run `cargo klarch generate` once the sources are right, and compare the result with both sides.
4. Stage, then finish the commit with `git commit -q --cleanup=verbatim -C REBASE_HEAD` and run
   `git rebase --continue`. A plain `--continue` deletes the lines of the message that begin with `#`.

### Try another revision in a slot

`cargo klarch worktree take --at <commit> --agent <name>` gives you a checkout of it, and
`cargo klarch worktree release <take id>` gives it back with everything in it. Put what you want to keep on a branch or in the
scratch directory first. Branches, the stash, the configuration and the remotes are shared with every other checkout, so do not
change them from a slot.

For the review, the pull request, CI, the merge and the clean-up, follow Contribute in the handbook.

## Release status

**The crates are published on crates.io, and at least one consumer is known.**

- **We stay at 0.x and may break things** until the owner says otherwise.
  `design@knowledge-architect@versioning-policy` says how each kind of change is numbered.
- **Ask what a project could no longer do.** That is the cost that counts first, and the work of migrating
  counts last. That a later change would be breaking is no argument for a worse design now. See
  `design@knowledge-architect@capability-cost-before-migration`.
