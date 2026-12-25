# This repository's own maintenance commands

`cargo x <command>` runs tools/xtask, which is never published. `gates` runs our list of checks through the library that
other projects use, `register@gates@design`. `mutate` runs our mutation library over this repository.
`ci-watch` waits for the check that a merge needs, `design@knowledge-architect@ci-trigger-shape`.
`release-checks` makes the comparisons of a release that need no judgement, `design@xtask@release-comparisons`.
`transcript-kinds` counts the kinds of lines in harness transcripts, which we need when their format changes.

## Which commands belong in xtask? `subject:a-local-task-is-the-maintenance-tool-s`

The owner said it this way. "A local task related to the project that agents have to routinely perform should be automated. The xtask
component we ask is the intended destination of such tasks."

This serves `goal@automate-recurring-tasks`, which also covers the second case below.

### Ask whom it serves

- **Work that only this repository has** goes here, such as a check before our releases.
- **Something other projects would do too** goes in a published tool, usually as a command of `klarch`. See
  `design@knowledge-architect@one-program-for-the-tools`. The owner decides whether we offer it, per
  `design@knowledge-architect@shared-product-scope`.

One command can hold both. Our list of gates is here, and the program that runs a list is a library. Counting kinds of transcript lines helps only
those who maintain the reader. Reading a transcript helps every project, so that is in `klarch`.

### One command, one module

`path@xtask@src/main.rs` names the commands, and each has its own module. This keeps a new command away from the others. It was the
design of the agent that wrote the tool.

## What does a release compare without a reader? `subject:release-comparisons`

A version on crates.io cannot be replaced, and a crate overlooked before the tag stops the upload after the crates before it are out.
Until 0.13.0 a session compared citations, package contents and the state of crates.io by reading, for each of 13 crates. `cargo x release-checks`
does it, and `path@agent-config@release.md` keeps what needs a reader.

It is a command and no gate. Between two releases every version is on crates.io, so it always reports something. A gate would also need the network.

### It searches the built program for citations

Comments and tests in our sources cite the record, and they should. The program `klarch` holds only what it can print or write: the
handbook, the files of `init`, the help and the messages. The first run found a comment in our sources that clap had put
into the program, because it began with `///`.

- **Not searched:** the messages of `gates` and `testing`, which are not in `klarch`.
- **Not found:** a missing reason, which takes a reader. See `design@knowledge@adopter-context`.

### It expects the tracked files under src/ and a fixed list beside them

Comparing with `include` in Cargo.toml would repeat a mistake made there. A new kind of file outside src/ has to be added to the list in
`path@xtask@src/release_checks.rs`.

- `relies-on` `design@knowledge-architect@package-include-whitelist`

## Which gates run in this repository, and where? `subject:gates-list-primary-home`

The list is in `path@xtask@src/gates.rs`, and `path@xtask@README.md` shows each command. It is the list the library recommends,
`design@gates@a-project-holds-its-gate-list`, with two changes.

- `commits` is left out. See `design@xtask@checking-contribution-history`.
- Clippy also runs for Windows, on machines that run something else. See `design@gates@cross-clippy-gate`. Nothing in our
  code is particular to macOS, so there is no gate for it.

### CI runs the same list in one step

No workflow names a gate, so a gate added to the list runs everywhere. `design@knowledge-architect@blocking-jobs` says which
systems run when. If a run fails, GitHub keeps the logs as an artifact named after the system.

We run every gate on each system, although only the tests have failed on Windows. The owner first asked to run fewer there and then
considered "retracting my earlier ask", because the purpose is to have as few differences as possible. The other gates together take less time
than the tests.

- `relies-on` `design@gates@a-project-holds-its-gate-list`
- `relies-on` `design@gates@cross-clippy-gate`

## Why does CI pass options that I do not? `subject:ci-differs-by-flags`

Everything CI does differently is written in its command, so you can copy it to repeat a run. The workflows are
`path@knowledge-architect@.github/workflows/ci.yml` and `path@knowledge-architect@.github/workflows/gates.yml`.

| Option | Why CI passes it | Why you usually do not |
| --- | --- | --- |
| `--locked` before `x` | A `Cargo.lock` that needs a change must fail | You may be changing dependencies |
| `--fail-fast` | The question is whether the branch passes | You want the whole list of what to repair |
| `--full` | If a gate hangs until the time limit, the job still shows what it said | The log is on your disk |
| `--merge-ready` | See below | You run it once, before the merge |

In GitHub Actions each gate also becomes a section of the log.

### The second `--locked` adds almost nothing

CI passes it to the tool as well. We tried both. With the one before `x`, Cargo stops before the tool starts. Without that one, Cargo has already
rewritten the file when the tool passes its own. See `grounding@knowledge-architect@lock-rewritten-by-an-alias`. The second can only catch a
change made while the gates run. `--merge-ready` implies it.

### Only the check that a merge waits for passes `--merge-ready`

That is the job `check` on Linux. The run on Windows can start after the merge. Main then has the commits under new names, so the
branch no longer contains main, and `rebased` fails although the code is fine. This happened to a macOS job on 2 December 2026.
Running it again would not help. The runs on main and at a release tag judge no branch, so the question makes no
sense there. A test in `path@xtask@tests/workflows.rs` checks that the two commands differ by this option alone.

- `relies-on` `design@knowledge-architect@blocking-jobs`
- `relies-on` `grounding@knowledge-architect@lock-rewritten-by-an-alias`

## Which commits of a branch does anything check? `subject:checking-contribution-history`

The gates and CI judge the files at the tip. Nothing builds or tests the commits before it, and nothing repeats the check
of their messages. You run `cargo klarch commits` on each commit before you push it.

### Why the gate `commits` is not in our list

It judges every commit of the branch with the checker at the tip. Here a branch often changes the checker. In December 2026 one had 246 commits, and 220 of
them broke rules that were made after them. Reordering sound commits to satisfy later rules would hide how the work developed. So
the gate is not in our list. It stays in the recommended one, since a project normally keeps one checker over a whole branch.

Judging each commit with its own checker would mean building hundreds of old checkers. That is too much for commits that were checked when
they were written.

### After a rewrite, check the new commits again

A message can cite an issue that the new base has closed, and the rebase shows no conflict. Checking only the newest commit
misses that. If the checker changed in the middle of the range, check each part with the checker of its time.

### What gets through

- **A commit you forgot to check.** Its message cannot be corrected once it is on main. See `design@knowledge-architect@rebase-merge-alone`.
- **A document that cites a commit of the branch.** Only `commits` compares such a citation with the history, and the merge gives every commit a new
  name. See `design@check@branch-shas-are-refused`.
- **A commit in the middle that does not compile.** Whoever builds it later finds out, for example during a bisection. A test
  run for each commit takes minutes each. Nobody has measured a plain build of each, or weighed it.
  `issue@gates@run-the-gates-on-each-commit-of-a-branch` has the one branch that wanted it.
