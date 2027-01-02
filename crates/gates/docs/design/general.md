# How a project runs its checks

`gates` runs the checks that a change has to pass before it is merged, one after the other, and gives one
answer. We call each check a gate. A project keeps the list in a small program of its own, usually named `xtask`,
and starts it with `cargo x gates`. Why this is a library is in
`design@knowledge-architect@one-program-for-the-tools`. This repository's own list is in
`design@xtask@gates-list-primary-home`.

## Which gates run, and who decides? `subject:a-project-holds-its-gate-list`

The tool began in another project of the owner, thaum, in August 2026. Agents ran four commands by hand and the CI of that
project repeated them. The owner gave the purpose later. In a project developed by agents, "if tests get all over the place, it can
become hard for me" to find how to launch every test suite. "The same can happen in any large project, agents or not". An earlier project had come to the point where "only the
agents knew". And "the point of the gates library is to unify everything that must block a merge, to end up with as
little deviations possible between dev environment, CI, and various platforms".

### The project's own list decides, everywhere

The same list runs on a contributor's machine, in CI and on each system. A second list in a workflow file would
have to be kept equal by hand. A project can add, remove or reorder gates. Before removing one, ask what depends on it. For
example, if Clippy is what refuses missing documentation, that check goes with it.

### We offer a list to start from

`rust_project` returns it for a Rust project that uses the checker. The cheap gates come first.

| Gate | What it runs |
| --- | --- |
| `rebased`, `clean` | See `design@gates@merge-checks-behind-one-flag` |
| `fmt` | `cargo fmt`, only checking |
| `check`, `commits` | The checker, on the tree and on the messages of the branch |
| `clippy` | Clippy, with warnings denied |
| `doc` | The documentation, with warnings denied. See `design@gates@doc-gate-denial`. |
| `test` | Every test. See `design@gates@gates-run-all`. |

None of them is mandatory. The owner once found that `commits` "makes little sense to enforce overall, especially onto ourselves", and that "on a
target project it makes more sense". It then judged the files of every commit too, which `design@check@only-the-newest-files-are-judged` ended.
We keep it in the list for the messages, which cannot be corrected on main, and this repository runs it again.

The gate gives its base to `commits` with `--base` too, and not only in the range. Without one, `commits` passes and says that it did not look for
SHAs of the branch, per `design@check@branch-shas-are-refused`. Nobody sees what a gate that passed has printed, so a project whose manifest declares no base would never learn of it.

The owner also named an oddity of this gate, which remains. It "does not show the same behavior once on main than on the brannch", since main has no
commits of its own to judge. "This is quite weird for a gate."

A gate that many projects
could not run belongs beside the list, as `design@gates@cross-clippy-gate` does.

### The library owns the options, the kinds of gate and the ways to shorten output

A project's program takes the options from the library, so `cargo x gates --merge-ready` means the same in each. A
gate is a command, or the question whether the tree is clean. Its output is shortened in one of a few ways. A project
cannot add its own kind of either. An agent chose that so that each kind is tested here, and nobody has asked for another. A need for
one is a good reason to extend the library.

The options use clap, so a new major version of clap is a breaking change here too.

- `relies-on` `design@knowledge-architect@one-program-for-the-tools`

## What can I conclude when the gates pass? `subject:verdict-from-each-gate-s-own-result`

Each command of the list ended with success, once, on the files on this disk, in this shell. The answer comes from the commands
themselves. Whatever goes wrong while we shorten or print their output, it cannot turn a failure into a pass.

| Exit code | Meaning |
| --- | --- |
| 0 | Every gate that was asked for ran and passed |
| 1 | A gate failed, or its program could not be started |
| 2 | Nothing ran. For example, it was started outside a project, or with an option it does not have. |
| 101 | From Cargo. It could not build `xtask`, or `Cargo.lock` needed a change that `--locked` forbids. |

### What a pass does not tell you

- **That the commit is sound.** A plain run includes edits you have not committed. See
  `design@gates@merge-checks-behind-one-flag` for the run before a merge.
- **That every test ran.** An ignored test passes in silence. So does one that returns early because a tool is missing, and Cargo skips a
  test target whose features are off.
- **That it passes in another shell.** With `RUSTFLAGS="--cap-lints allow"` exported, `clippy` lets every
  warning through. See `design@gates@gates-drop-git-repository-variables-and-rustc-bootstrap`.
- **That it passes on another system.** Between 26 November and 23 December 2026 eight CI runs failed on Windows,
  each on a test.

On Linux a local pass has been a good prediction. In the same weeks the required check of this repository ran 134 times
in CI, and the gates failed there once on Linux. A dependency had been withdrawn from crates.io that day.

## What does the run before a merge add? `subject:merge-checks-behind-one-flag`

`cargo --locked x gates --merge-ready`. In the middle of the work a branch may be behind main and the tree may hold edits, so an
ordinary run accepts both. Just before a merge they matter.

| It also requires | Because |
| --- | --- |
| `rebased`: HEAD contains the main branch | The files that were judged are then the files main receives |
| `clean`: Git lists no change, tracked or not | A file you forgot to add passes here and is missing for everyone else |
| `--locked`: no gate may change `Cargo.lock` | The merged commit would not have the change |

### One option with a fixed name

The owner proposed a name for the moment, "bundled with require rebased and any other check we might need to add later at this step". The
point is "an explicit command before a merge, with a fixed name, that our workflow can then ask exactly to run".

### Fetch first, and start Cargo with `--locked` too

`rebased` compares with your local copy of the main branch and does not fetch. Without the first `--locked`, Cargo
repairs a drifted `Cargo.lock` before the tool starts, as `grounding@knowledge-architect@lock-rewritten-by-an-alias` shows. `clean` then
reports the file as changed.

### What `clean` cannot see

It is close to asking whether the disk holds what the commit holds, and it is not the same.

- **An ignored file.** We committed `mod local;` while a rule ignored the file local.rs. Every gate passed, and a clone did not
  compile. `clean` still passes, since a project can generate such a file on purpose. It now names the ignored files under `src`, `tests`, `benches`
  and `examples`, and any `build.rs`. It leaves out the directories that tools fill, such as `target`. A file in a less usual place goes unmentioned.
- **What happens after it.** It runs before the gates that build. A test that writes into the tree is not noticed.
- **The inside of a submodule**, except its commit and its tracked files. An edit there behind one of the marks below passes.

Only a build of a fresh checkout answers the question fully. CI does that. A project without CI can run the gates in a new
worktree before a merge that matters.

### What it refuses although `git status` is silent

Git can be told to stop looking at a file, with the marks assume-unchanged and skip-worktree. A reviewer noticed that an edit
to such a file would pass. Nobody has met it. The cost is that `clean` always fails in a sparse checkout, which uses the second mark. It also fails when it cannot
get an answer from Git.

It reads the ignore rules of the project and of the clone, and not those of the user, which nobody else has. It looks at the whole
worktree, even if the project is in a directory below its top. The run writes its logs into `target/`,
so a project has to ignore that. If it does not, the message gives the rule to add.

- `relies-on` `principle@git-is-reached-through-the-shared-library`
- `relies-on` `design@git@per-user-ignore-file-left-out`
- `relies-on` `design@worktree-pool@build-output-is-ignored`

## What if a gate needs something only on CI? `subject:ci-needs-belong-in-the-command`

### Keep it in the command, and not in the workflow

The owner sees a danger in a CI that "starts to itself diverge much from local gates by configuring many local things". Maintaining it then
"becomes much more complicated over time". What CI needs should come from an option of the gates command, so that someone can repeat the run on
their machine by copying one line.

### The option `--ci` existed for this, and is gone for now

It was "so that a project that needs to setup something specifically for ci can do it from cli and have an easy local reproduction".
All it did was set `KNOWLEDGE_ARCHITECT_CI=1` for the gates. One test here read that variable and went away on 17 December 2026.
We found no other reader in four projects of the owner, so it did nothing for anyone.

We removed it before 0.13. The owner wants to bring it back "in a shape that is much more meaningful", with other
changes to how the command is started. Until then a project that needs such a difference has to set a variable in its workflow.
That is the divergence described above, so keep it small. See `issue@gates@rework-how-the-gates-are-started`.

## Why does a failure not stop the run? `subject:gates-run-all`

An agent that repairs a branch wants the complete list of what to repair. If the run stopped at the first failure, each repair would
cost another run to find the next one. This was the reasoning of the agent that designed the tool.

### The test gate goes on too

`cargo test` stops after the first test binary with a failure, and leaves out the documentation tests. We kept our promise between gates and
broke it inside this one until December 2026. A session's script "had to learn that `cargo test` without
`--no-fail-fast` hides every binary after the first failure", and two runs on other systems hid failures in the same way. The gate now
always passes `--no-fail-fast`, even when the run itself stops early.

### `--fail-fast` stops at the first gate that fails

CI uses it, since there the question is only whether the branch passes. Locally it saves time after a build error, which `clippy`, `doc` and `test`
would each report again. The last line of the report names the gates that did not run.

## What does the report show, and when must I read the log? `subject:distill-over-full-logs`

In thaum, agents filtered the output of the checks themselves. "The ad-hoc filters hide lines that were needed, and a mistake in a pipe loses the exit code",
says the design of the tool. A run of our tests prints about 1,800 lines for tests that pass.

So everything a gate prints goes to `target/gates/<gate>.log`. The report has a line for each gate, then the
useful part of what each failed gate printed, then a line with the verdict.

### Look at the last line

Agents redirect the report to a file and read its end. Of 59 failed runs in our
transcripts, 36 showed the agent no line that names a failed gate, because the lines were at the top. The last line now names what failed and what did not run.

A report without that line comes from a run that was stopped, for example by a time limit. The gate that was
running has no log then, and its command can still be running. A log directly in target/gates/ is always from the latest run,
which removes the older ones first.

Whoever reads only that line does not see where the output is. It could name target/gates/failed/ when something failed, and `--help` could name target/gates/. Neither is done. The README of a new project and Contribute say it.

### What a failed gate printed outlives the next run

The usual answer to a surprising failure is to run the gates again. That used to remove the only trace of it, and a test that fails at random may not fail again soon. On
26 December 2026 a session lost such a failure that way, and could not make it happen again in 131 runs of the tests. See
`issue@testing@a-worktree-pool-test-failed-once-at-random`. So what a failed gate printed is kept in `target/gates/failed/` as well. The report names only this copy, as soon as the gate ends, so
the name holds after the next run and when the run is stopped. A
rule to read the log first would depend on someone who does not know yet that the failure was rare.

- The copies are numbered and lie apart, so that nobody takes one for the result of the latest run. A number is not used again while a later one is there.
- The last five of each gate stay. With one, the next ordinary failure would replace the rare one. A log of our tests has about 300 KB. Nobody compared other numbers.
- A gate that was stopped has no copy, as it has no log.
- A slot of the worktree pool keeps its `target/`, so the copies there can come from an earlier holder at another commit. They go when the slot or the worktree is removed.

### Show what we do not recognise

For the tests we drop what comes from tests that passed and keep the rest. It was the reverse until December 2026.
We kept the blocks in which libtest lists failures and dropped the rest. Beside one ordinary failure, that hid

- a stack overflow, which ends the process before libtest can report it
- the message of a test that has its own `main`
- the panic of a test that runs `cargo test` itself, whose output looked like the end of the block
- any test binary that had died, when `CARGO_TERM_COLOR=always` put colours inside the words we looked for

We tried these four, and nobody had reported one. A test that writes to its output directly, past libtest, can add hundreds of lines before a failure.
Of those we show the last twenty and say so. From the first line of libtest's own report to its result, nothing is left out, since a failed
test can have printed anything. We once read a test's line "Running migration 3" as the name of the next binary, and the report then
showed 4 panics of 13.

Someone who adds a way to shorten output should drop only what they know to be useless. The log has every byte, so read it when the
report does not explain a failure. If you do so often, improve what is shown.

### Both streams of a command share one pipe

Cargo names a test binary on one stream and libtest prints its failures on the other. We read them through two pipes, and the order between them was
lost. With twelve failing binaries, 15 of 25 reports put a failure under the wrong name or under none. With one pipe
none of 25 did.

A file shared by both streams was tried in September 2026 and dropped. It lost what a child writes
after reopening its output, and what a process left behind writes later. One pipe loses neither.

A gate ends when every process that holds the pipe has ended. A test that leaves a server running therefore holds its gate until
somebody stops the server.

### In GitHub Actions

One step runs all gates, so GitHub alone could not say which one failed. There each gate becomes a section that
can be folded, and a failed gate adds an error to the summary of the job.

- `relies-on` `grounding@knowledge-architect@what-cargo-test-reports`

## What happens when the report goes through a pipe? `subject:a-pipe-on-the-report`

The run goes on as usual, and the report still ends with the verdict. What the shell then says depends on the shell. After
`cargo x gates | tail -1` it normally reports how `tail` ended, so the exit code is lost and the last line is what you have.

### Before a push or a merge, do not chain after a pipe

`cargo x gates | tail -1 && git push` pushes after a failure, unless the shell option `pipefail` is on. The handbook page references/setup/harnesses.md
recommends it. `cargo x gates > file; tail file` has the same problem, and `pipefail` does not help there. Run the gates alone, or write
`&&` directly after them.

### We refused a pipe until December 2026

In September 2026 a session of thaum ran the gates through a filter, "missed a failing fmt gate under it, and
committed". Its instructions already forbade the pipe, so the tool began to refuse it.

- It did not stop the chain above. A refusal is an exit code too, and `tail` hides that in the same way.
- Codex gives every command a pipe. It was refused twice although nobody had written one.
- On Windows we could not recognise a pipe.

What the refusal did achieve is that nobody could overlook a failure in a filtered report. The last line, which names what failed, now does
that for `tail`. A filter such as `grep error` can still hide it. If sessions miss failures again, look first at which filter they used.

## What does a gate take from my shell? `subject:gates-drop-git-repository-variables-and-rustc-bootstrap`

All of its variables, except `RUSTC_BOOTSTRAP` and six by which Git names a repository or its index. A gate can set any for
itself, and those win over yours.

### Why `RUSTC_BOOTSTRAP` is removed

It makes a stable compiler accept unstable features, so the gates would pass code that fails for everyone else. The first
version of the tool set it itself, to get the duration of each test, and a reviewer showed such a test passing. Then the same was found to
happen when the caller exports it. We know of nobody who did that by accident. See
`grounding@knowledge-architect@rustc-bootstrap`.

### Why the variables that name a repository are removed

A test that creates a repository would write into yours. We tried a small project on 24 December 2026 with Git 2.53.0, in a linked worktree.

| The gates started by | What the test did to the project |
| --- | --- |
| A pre-push hook, or `git rebase -x` | It replaced the index, set `core.bare` and changed `user.name` in the shared configuration. |
| A pre-commit hook | The same. The commit then deleted every file of the project and added the test's own. |

Every gate passed each time. Our own suite had done the same, per
`design@knowledge-architect@tests-apart-from-the-callers-git`. `rebased` also judged the repository that `GIT_DIR` named.

We remove the five that the Git library removes, from the same list, and `GIT_INDEX_FILE`. A gate works
on the files on disk and has no use for it. One that runs `check --staged` in a pre-commit hook sets it for itself, as
`path@gates@README.md` shows.

### Two cases stay outside

- **A project whose repository only `GIT_DIR` or `GIT_WORK_TREE` names.** Inside another repository, `rebased` and `clean` judge that
  other one. Such projects are unsupported, per `design@git@repository-variables-dropped`.
- **A pre-receive hook on a server.** Git sets `GIT_QUARANTINE_PATH` there, which we leave. A test that commits then fails with "ref updates
  forbidden inside quarantine environment", and nothing is damaged.

### Why the gates do not refuse to start instead

The contributor would have to find out how to unset the variables, in a hook that Git started. The Git library made the same choice, since a
refusal would leave the hook of a linked worktree without a checker, per `design@git@repository-variables-dropped`.

### Why not everything that begins with `GIT_`

The script before our own tests does that. It serves one repository, whose tests need nothing from the caller. A project's gates may.
People set `GIT_SSH_COMMAND`, `GIT_CONFIG_GLOBAL` or `GIT_CONFIG_COUNT` on purpose, for example so that Cargo can fetch a private
dependency.

The cost is that the editors and the author that Git sets for a rebase or a commit still arrive. A test that runs `git rebase -i` can fail on
them, as one of ours did. It fails where you see it and damages nothing. If projects meet that often, remove `GIT_EDITOR` and
`GIT_SEQUENCE_EDITOR` too, since a gate has no terminal to edit in.

### `clean` still refuses while `GIT_INDEX_FILE` is set

It runs inside the gates' own process, through the Git library, which refuses there per `design@git@index-file-variable-kept`. We kept that. The
variable means that a commit is being made, and `clean` compares the disk with the commit before it. The answer would be a list of the very files being
committed. The refusal names the variable and can never let a tree pass. If someone needs `--merge-ready`
there, give the library's functions an option for the index.

### Others can change a verdict too

`RUSTFLAGS` can silence Clippy. We leave it. Someone may need it to build at all, and nobody has met the case. If a verdict
differs between two machines, compare the variables first.

### Start commands through the library

`run_captured` removes these variables, gives the command an empty input and captures its output in order. A project can use
it for its other commands. A command started in another way has none of that. The exception is `clean`, which asks through our Git library.

- `relies-on` `grounding@version-control@variables-git-sets-for-commands`

## How does the documentation gate refuse a broken link? `subject:doc-gate-denial`

A reviewer once found a link to a module that no longer existed. `cargo doc` had warned, and every gate had passed. `cargo test --doc` does
not report it either.

### The gate sets the variable that Cargo reads first

Cargo takes the flags for rustdoc from the first of several places that has any, and ignores the others. A denial written in a later place
disappears when someone exports a variable for an earlier one. Our first version used `RUSTDOCFLAGS` and
could be switched off that way, without a word. The gate now sets `CARGO_ENCODED_RUSTDOCFLAGS`, which comes first. The measurements are
in `grounding@knowledge-architect@rustdoc-flag-sources`.

### If your documentation needs a flag of its own

The gate ignores the flags in your configuration, for the same reason. Add them to that variable in your list, as the documentation of
`rust_project` shows. Lint levels in `Cargo.toml` still apply. They could replace the gate's variable only if every project
remembered to write them.

### Private items are left out, except those of a program

That is what plain `cargo doc` does, and what docs.rs shows of a library. Checking the private items of a library too would help a developer who
follows links in an editor. It would also bring each project new warnings to repair when it moves to our next version, and we
gave that more weight. A project can add `--document-private-items` in its list.

One missing comment can fail both `clippy` and `doc`. We accept that.

- `relies-on` `grounding@knowledge-architect@rustdoc-flag-sources`

## Can I check code for Windows without Windows? `subject:cross-clippy-gate`

Partly. `cross_clippy("x86_64-pc-windows-gnu")` returns a gate that runs Clippy for that system. It finds what does not compile
there. The idea is the owner's. When it was tried, two published crates turned out not to compile on Windows.

### It is offered beside the list

The owner's words were to "take in and offer it as opt in. If it comes to start failing to something external to us, consumers can just opt
out, and they lose little because it is only meant to catch some windows failures slightly earlier." In the list it would fail in
every project that has not installed the target's standard library.

### It cannot replace a run on that system

The tests do not run. The owner asked whether this gate would be enough "to catch the majority of problems in advance". In the
four weeks after it was added, every Windows failure in our CI was a test.

### No C compiler is needed

Clippy links nothing. Some dependencies still compile C while they build, so the gate names the program `true` as the
compiler. It succeeds and does nothing. 13 of 16 crates that we tried accept that, and `openssl` and `aws-lc-rs` do not. A project with a real cross compiler removes the
variables from the gate. Use a `-gnu` target, since `-msvc` fails with this trick. The details are in
`grounding@knowledge-architect@clippy-for-another-system`.

A build script that asks the compiler what it supports gets a wrong answer. And no promise of the `cc` crate covers any of this,
so a new version can break it.

On a machine of the same system the function returns nothing, even for another processor.

- `relies-on` `grounding@knowledge-architect@clippy-for-another-system`
