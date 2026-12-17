# xtask — design

Workflow automation for this repository. One subcommand per workflow: `skill`, which prints the
source of one shipped text with its fragments and snippets inlined and its comments kept; `mutate`, which
runs the published hand mutation, per `design@knowledge-architect@mutation-command-host`;
`transcript-kinds`, which counts the line kinds of Claude Code and Codex transcripts before a value of their
format is classed; and `gates`, which runs this repository's gate list through the published gates
library, `register@gates@design`. Which workflows belong here is
`design@xtask@a-local-task-is-the-maintenance-tool-s`.

How its arguments parse is not a decision of this tool's: it parses through clap and tests its
declaration, as `design@cli@arguments-parse-through-clap` argues for the checker's binaries.

### A task this repository's own instructions require, or whose procedure they fix, is a command of this tool, until a published crate ships its generic part `##a-local-task-is-the-maintenance-tool-s`

A task is local to this repository when its own instructions require it, or when they fix the
procedure of a task the installed text requires. A local task that becomes a command is a command
of this tool, however rarely it recurs: a command for a task done once is admitted. A task the
installed text asks of every project, with no procedure of this repository's own, is no local task,
and this head places none: which program holds it is the root's to decide, per
`design@knowledge-architect@one-program-for-the-tools`. The line moves with what is shipped: the part of a task's procedure that
knowledge-architect's owner takes in as generic stops being local once a published crate ships it,
per `goal@generic-tools-and-procedures-are-shipped`, which has that part
shipped so that it serves each target project that carries out the task. Until then the local
command stays.

`goal@tasks-a-tool-does-better-are-the-tool-s` has knowledge-architect provide
a tool for a task that recurs and that a tool does at a lower cost or better, once
knowledge-architect's owner has taken the task in, so that each session of a target project gets the same result: a tool for a
task of the installed text that the owner has taken in is therefore published, and this tool is
published to nobody. The rival, a local task as a command of `klarch`,
puts in the command line of every adopting project's checker a command that serves this repository
alone, as `design@xtask@source-view-in-the-tool` argues of the source view against a subcommand of
the checker, and as the inventory of the transcripts' line kinds, which only this repository's
instructions ask for, in `design@transcript@format-classed-on-the-inventory`, takes against a verb of `klarch transcript`.
The line stops where a task is the installed text's: as
a command of this tool it would leave a project that adopts the workflow, such as thaum, with no
copy, as `design@transcript@transcript-command-reads-any-project` argues of the transcripts.

### One module per subcommand, sharing only what every subcommand needs `##one-module-per-subcommand`

A subcommand is one module owning everything it is, plus one variant in `path@xtask@src/main.rs`'s
command enum. Code is shared only when every subcommand needs it. What that admits today: the gates
library's output helper `complain`, which `design@gates@one-spawn-helper` keeps in its process
module; its `project_root`; and the `MANIFEST_NAME` of the package `knowledge-architect`. Adding a workflow adds its module and
its variant and edits no other module of this tool. This is what keeps later workflows independent
of each other and of `gates`.

### The gate list lives here, and CI runs it `##gates-list-primary-home`

The list in `path@xtask@src/gates.rs` is the one home of what the project's gates are: the
recommended list of the gates library, `design@gates@recommended-gate-list`, with this
repository's own package as the checker, and, after `clippy`, clippy for Windows, per
`design@gates@cross-clippy-gate`, its target `x86_64-pc-windows-gnu`, since the stub of
`design@gates@cross-clippy-stub` fails for an `-msvc` one. No code here is particular to macOS, so no
gate is for it.

A local run is `cargo x gates`, and CI runs the same tool in one step, on each system of
`design@knowledge-architect@platforms-served`: in the job `check` of
`path@knowledge-architect@.github/workflows/ci.yml` on Linux, and in the job `gates` of
`path@knowledge-architect@.github/workflows/gates.yml` on Windows and macOS, at a release tag, and
on main to save the build caches, when `design@knowledge-architect@other-systems-on-each-pull-request`,
`design@knowledge-architect@release-platform-check` and
`design@knowledge-architect@weekly-cache-fill-on-main` say. The flags each run passes are
`design@xtask@ci-differs-by-flags`, and which run passes the merge flag is
`design@xtask@only-the-run-a-merge-waits-for-passes-merge-ready`. The step names no gate. A list restated as workflow steps drifts from this one, and a gate added to one list
and not the other makes a local run pass what CI fails, or the reverse. A subset of the gates named for the two
other systems, the nearest rival there, is such a second list. What it would save is small: on each
system the gates other than `test` take less time together than `test` alone, and the jobs run in
parallel, as the times between the groups that `gh run view <run id> --log | grep '##\[group\]'`
prints re-take. Gates that come to take as long as `test` there would reopen the subset. `cargo test` run directly in place of
the tool hides what the tool itself does on that system.

The job UI names the failing gate through
`design@gates@annotations-under-actions`, and the logs reach the reader as the workflow's
artifact `gate-logs-<system>`, uploaded when the job of that system fails.

**Relies on:**

- `design@gates@cross-clippy-stub`

### CI and a local run differ in what they run by flags alone `##ci-differs-by-flags`

Where CI and a local run differ in what they run, the difference is a flag that CI passes and a
local run does not: a flag of the gates library, per `design@gates@the-library-owns-the-flags`, or
cargo's own `--locked`, per `design@xtask@ci-passes-locked-ahead-of-the-alias`. The nearest rival, a
run that reads a variable CI sets, loses: the command copied from CI then no longer reproduces CI's
verdict exactly, a possible source of unexpected results, as
`design@gates@ci-flag-for-ci-only-requirements` argues of the variable `CI` for `--ci`. How many
flags carry the differences is that head's question. A gate that the list leaves out on a machine of
one system, as clippy for another target on a machine of that target's own system, is left out in CI
and locally alike, so it is no difference between them. How the
run reports also differs with no flag, beside `--full`: under Actions the library accepts a pipe on
stdout and wraps each gate in workflow commands, per `design@gates@gates-refuse-a-pipe` and
`design@gates@annotations-under-actions`, which change no gate and no verdict.

`--locked`: locally a
legitimately updated `Cargo.lock` must not fail a gate, while in CI lock drift is exactly what
must fail. `--fail-fast`: CI's deliverable is a verdict, a local run's is the complete work list,
per `design@gates@gates-run-all`. `--merge-ready`, per `design@gates@merge-checks-behind-one-flag`: the merge predicate in root
`CLAUDE.md` asks the same ancestry question with git before the merge, and CI's full-depth
checkout has fetched origin/main before the gate `rebased` reads it; the session assumed that the gate
`clean` passes on a fresh checkout of CI's, which writes the branch's head alone, its build under the
ignored target/, an assumption each run of the job `check` tests. The job `check` keeps the tool's
`--locked` beside `--merge-ready`, which implies it, so its command and that of
`path@knowledge-architect@.github/workflows/gates.yml` differ by `--merge-ready` alone, which
`path@xtask@tests/workflows.rs` checks. Which CI run passes `--merge-ready` is
`design@xtask@only-the-run-a-merge-waits-for-passes-merge-ready`.
`--full`: the library writes a gate's log and its extract once the gate ends, so of a gate that hangs
until the job's time limit, the job's log holds the output under this flag alone. Which gate it is, the
group line says without it, per `design@gates@annotations-under-actions`. `--ci`, per
`design@gates@ci-flag-for-ci-only-requirements`: a test that needs a tool a machine may lack, such as
the parse test of the saved workflows with `node`, skips without it locally and fails without it in
CI.

### Only the CI run a merge waits for passes `--merge-ready` `##only-the-run-a-merge-waits-for-passes-merge-ready`

The job `check` of `path@knowledge-architect@.github/workflows/ci.yml` alone passes
`--merge-ready`: its run is the verdict a merge waits for, and the ruleset of
`design@knowledge-architect@main-is-guarded-by-a-ruleset` merges a branch only once it is up to date
with main, so the rebase and the clean tree are judged there. The run on Windows and macOS passes none: its workflow
blocks no merge, per `design@knowledge-architect@other-systems-on-each-pull-request`, so its job can
start after the merge, once main holds the branch's commits under new SHAs, and the gate `rebased`
would then fail with no verdict on the code; the gate `clean` would add nothing there, on the
assumption `design@xtask@ci-differs-by-flags` states of a fresh checkout. CI's run at a release tag passes none: a tag is judged
and is no branch, and the commit it names is on main, which the release's job `verify` checks. The
run that saves the build caches passes none: it runs on main's head, which is no pull request's
branch. So `path@knowledge-architect@.github/workflows/gates.yml`, which each of those calls, takes
no flag.

The nearest rival, the flag kept on Windows and macOS and a late job run again, loses: a run again
checks out the same commit and fails the same way while main is ahead of it. A flag passed only
while the pull request is open loses too: it would judge nothing the job `check` does not; the
session assumed, besides, that GitHub gives a job no reliable view of whether the pull request
merged before the job started. A failure of Windows or macOS that main's newer commits alone cause
shows on the run of the rebased head of the pull request that brought those commits, since the
ruleset merges no branch behind main, and the release gate of
`design@knowledge-architect@release-platform-check` judges every published version on the three
systems.

**Relies on:**

- `design@knowledge-architect@main-is-guarded-by-a-ruleset`
- `design@knowledge-architect@other-systems-on-each-pull-request`

### CI passes `--locked` to cargo ahead of the `x` alias, as well as to the tool `##ci-passes-locked-ahead-of-the-alias`

In CI lock drift must fail, per `design@xtask@ci-differs-by-flags`. The tool's flag alone, the
nearest rival, reaches its children alone: the `x` alias resolves the workspace
before the tool starts and rewrites a drifted lock, so CI also passes cargo's own `--locked`
ahead of the alias. Re-taken by deleting one package block from `Cargo.lock`: `cargo x --help`
exits 0 and restores the block, and `cargo --locked x --help` exits 101.

**Relies on:**

- `design@xtask@ci-differs-by-flags`

### CI builds and tests the branch's tip alone `##ci-builds-the-tip-alone`

`commits` judges every commit's message and tree, and nothing compiles or tests a commit before
the tip: the suite takes minutes per run on the runners, and a range holds several commits. The
jobs' step times re-take it, `gh api 'repos/{owner}/{repo}/actions/runs/<run id>/jobs' --jq '.jobs[] | .name as $job | .steps[] | [$job, .name, .started_at, .completed_at]'`,
where the `gates` step of a job holds every gate that job runs. A
commit before the tip that does not compile passes CI, and is found only by whoever builds it
later.

### The source view of the shipped text is a command of this tool, not of the checker `##source-view-in-the-tool`

`cargo x skill <name>` prints one shipped skill, agent, saved workflow or the primer from its source
under `path@agent-skills@content/`, with its fragments and snippets inlined and its `%%` comments
kept, the comments the build removes from every installed copy, per
`design@agent-skills@shipped-text-line-comments`. Its usage is `path@xtask@README.md`, and a session
of this repository grounds in a shipped text through it, per `instructions@repository-skills`.

That source is this repository's alone: no adopting project holds content/, its fragments or its
comments. Reading it is a task local to this repository, so it is this tool's, per
`design@xtask@a-local-task-is-the-maintenance-tool-s`. The rival, a subcommand of the checker,
would put in the command line of every adopting project's checker a command that either finds no
source there or ships this repository's in every binary.

**Relies on:**

- `design@xtask@a-local-task-is-the-maintenance-tool-s`
