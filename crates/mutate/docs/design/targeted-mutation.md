# Trying one mistake to see which test notices

A **mutation** is a deliberate change to one file. The changed file is the **mutant**.
The tool applies it, runs a command the caller names, puts the file back and prints
a **verdict**. The command is usually a test.

## Why a tool, and why does the caller write the mutation? `subject:the-caller-writes-the-mutation`

### Reverting a mutation by hand destroyed other work

This is the main reason. On 24 December 2026 we asked the owner what killed mutation runs had cost them. They answered that the
loss came from somewhere else:

> what was losing work was agents trying out mutations manually and hard resetting or using checkout -f to revert, while much more than the mutation was sitting in the file. Mutate was meant to cover for these cases mostly, and overall facilitate the process of mutation testing.

So the tool takes out its own change and nothing else, as `design@mutate@restore-by-comparison` explains. An agent had
written in August 2026 that the work was lost after a killed run. That is not what the owner met.

### By hand, the result was also often about other code

In August 2026 three of five checks in one piece of work were invalid. It was in thaum, the project of the owner where the tool began.
One edit matched nothing, because `cargo fmt` had wrapped the line differently, and the run was read as a surviving mutation.
In another case a script searched the output for `^error`, found Cargo's own `error: test failed`, and reported a compile error where the
tests had caught the mutation. The instructions already asked for care. So one command now does the whole sequence.

### The caller chooses, because the question is about one test

cargo-mutants chooses its own mutations and tells which of them no test notices. It cannot answer whether this test would notice
that mistake. The owner took the tool in for this difference, "allowing to write our own mutation on the go, or use a list of recorded
ones, right ?", and later called it "a really interesting tool that no one else provides afaik". Nobody has surveyed other tools.

The owner also said early that mutation "does not apply well to every project or kind of tests". It suits pure logic better than tests that
imitate a large environment or compare with a golden reference. In December 2026 they found that agents "had gotten the habit of
overusing mutate for everything". The methods therefore suggest it only where someone doubts that a test would notice, and otherwise ask an author to see each new test fail once, which needs no tool. See
`design@methodology@testing-sensitivity`.

### Why not in a separate checkout?

The owner proposed that first. It lost because a new worktree has no build directory, so each mutation would have paid for a full build. Uncommitted
work could have been copied in. Slots of the pool have since begun to keep their builds, and nobody has weighed the choice again.

### One file for each run

The first version had this limit, and nobody chose it for a reason. A patch that names a second file is refused, since dropping that part would
test another mutation. See `issue@mutate@a-mutation-of-several-files`.

### Which of several equal texts?

`--replace` refuses a text that occurs more than once. Replacing all of them would be another mutation, and taking the first would be a guess. This is
the refusal met most, 36 calls in this project from 24 November to 24 December 2026. More of the surrounding text usually helps. On 12 November it did
not, because two declarations differed only three lines away, and a session wrote two patches by hand.

So `--line` names the line on which the text starts, as the refusal prints it. If the text does not start there, the run is refused. We chose it over the
number of the occurrence, which would silently mean another place after an edit above. A line number goes stale too, so a stored mutation
could not rely on it for long.

### A stored list is wanted and not built

At first we waited for a second real use. That wait is over. How often sessions write a loop for this, and what the
owner would like, is in `issue@mutate@no-stored-list-of-mutations-to-run`.

## Can I believe the verdict? `subject:a-verdict-shows-its-evidence`

Only as far as the evidence beside it goes. The tool sees the exit code and the output of a
command. It cannot know why a test failed, or whether the right one ran.

### What went wrong with the bare word

- **No test ran.** `cargo test` with a wrong test name runs nothing and succeeds, so the mutation "survived". We know of five
  cases, some of them after the instructions had warned about it.
- **Something else failed.** With a full disk or an exhausted quota, unrelated tests failed and the mutation was
  "caught". That happened three times.
- **The mutant did not compile.** That fails too, and no test noticed anything.

We looked at 802 calls in this project, from 24 November to 24 December 2026. In 494 of them, what the agent saw held
a verdict and nothing about any test. Agents run several mutations in a loop and filter the output for the verdict.

### So the evidence is on the same line

It survives the filter there. The tool reads the summaries of Rust's test harness and of nextest.

```text
src/view.rs: caught, 1 of 14 tests failed: view::tests::loses_visibility
src/view.rs: SURVIVED, 14 tests ran and passed
```

Read the name of the failed test. If no failed test is recognised, the line shows the exit status, the first
error and the last line of the output. "No space left on device" is then in sight.

If the end of the output was given up, as `design@mutate@what-can-leave-a-mutant-or-a-command-behind` explains, the line says so. A reviewer had a command that
printed a failed test there and exited with 0. The verdict was `SURVIVED` without a word about the missing part.

### When there is no verdict

- `cargo test` or nextest selected no test. Usually the baseline shows it, and the tool refuses before it applies the mutation. For another command it
  only says so beside the verdict, since a script can check more than its output tells. With `cargo test -q` it also refuses a run in which
  a test program with its own harness did run while the name left out all other tests. Cargo does not announce that program then, and the refusal
  protects from a wrong name, which is the common mistake. Leaving out `-q` avoids it.
- A signal ended the command. When a signal ends a test binary under Cargo, that is a failure like others, since a crash can be how the mutation shows.
- The file did not hold the mutant any more at the end, as after an editor saved an old buffer. Nobody knows which text the command read.
- The command could not start.

### The original has to pass first

If the command already fails, every mutation reads as caught. So it runs once over the original, which is the **baseline**. That doubles the
time. The build probe goes before it, because a reviewer found a baseline that had run the binary of the mutant before.

### What it cannot notice

The mutation is in the file. That does not mean it reached the program. If a build script reads a file without telling Cargo, a change to that file causes
no build, and the old program passes. A test can also fail for a reason that has nothing to do with the mutation.

### The exit code is about the run, not the verdict

It is 0 for a completed run, 1 when there is no verdict or the file could not be put back, and 2 when the run never started. In the first version
a mistyped option and a mutation still in the file gave the same code. A surviving mutation is an answer and no failure of
the tool, so it gives 0. What scripts may rely on is in `design@knowledge-architect@printed-output-internal-unless-named`.

- `relies-on` `grounding@knowledge-architect@cargo-test-passes-when-no-test-matches`

## Is my file safe, with uncommitted work in it? `subject:restore-by-comparison`

That is the case the tool is made for. Agents used to undo a mutation with `git checkout -f` or a hard reset, and lost everything else that was in the
file. In every trial of December 2026 the original came back, or stayed in the record, or an edit made meanwhile was kept. A
power failure can still lose what the disk had not written yet.

### It writes only over its own mutant

Before it restores, the tool compares the file with the mutant it wrote. If anything else is in the file, someone has edited it meanwhile, and the tool leaves
it as it is. It prints two commands that take out the mutation and keep the edit, unless that is on the mutated line or next to it, see
`grounding@version-control@applying-a-patch`. An edit saved while the baseline runs stops the run before it writes.

It writes the original anew and never renames a copy. A copy can bring its old time back, and Cargo then goes on running the mutant, see
`grounding@knowledge-architect@rebuild-by-time`.

### The original is on disk before the file changes

The tool first writes a **record** with the original, the mutant and the patch. It stays if the file cannot be restored. It is in Git's directory, where no
clean-up of the project reaches it, nobody has to ignore it, and each worktree has its own. The tool therefore needs a Git worktree whose Git directory it can
write. The sandbox of Codex once prevented that, see `grounding@harnesses@headless-invocation`. Taking the record also keeps two runs apart.

A full disk can cut short the write that restores. The tool marks the record while it writes, and `mutate restore` repairs such a file later. Without the
mark, a file that lacks its end is somebody's edit, and it is left alone.

### Only you can say that a mutation is gone

After you have repaired a file by hand, `mutate restore --discard` drops the record. An early version decided this itself, by asking
`git apply --check` whether the patch could be applied again. A reviewer showed that Git finds a place anywhere in the file. The tool had deleted the only copy of
the original with the mutant still in place.

A slot of the pool is the exception. Its release gives up everything in it, the record included. See
`design@worktree-pool@release-relinquishes-the-slot`.

### What stays behind

The program built from the mutant stays in the build directory until the next build. A reviewer once started it directly and took what it did for the
behaviour of the restored code.

Other files that the command wrote stay too. The usual one is `Cargo.lock`, which the build rewrites after a mutation of a dependency in `Cargo.toml`. People found the
change later and did not know where it came from. So the verdict names the tracked files whose content differs from the start of the run, the first three of them,
and counts the others. After a run that was killed nothing names them. The tool puts none of them back and does not say that the command wrote them, since another session can work in the same checkout. New untracked files are left out, because
many tests and builds leave some. What a mutation of a build file can do besides is in `issue@mutate@a-mutation-of-a-manifest-leaves-the-lock-file-rewritten`.

- `relies-on` `design@knowledge-architect@tools-protect-work-outside-disposable-places`
- `relies-on` `grounding@version-control@applying-a-patch`
- `relies-on` `grounding@knowledge-architect@rebuild-by-time`

## What happens when a run is stopped? `subject:what-can-leave-a-mutant-or-a-command-behind`

| What stops it | The file | What to do |
| --- | --- | --- |
| Ctrl-C, or SIGTERM | The tool puts it back | After SIGTERM to the tool alone, stop what the command started. A test in an endless loop goes on. |
| SIGKILL, a closed terminal, a crash or a power failure | It can still hold the mutant | `mutate restore` |

This is a smaller matter than the revert by hand. We know of one mutant left behind this way, in August 2026, before the tool restored anything.
A time limit of two minutes killed a script, the tests no longer ended, and someone found the mutant with grep. We looked through the
transcripts since late November and found no mutant that an accidental kill had left. Recovery comes almost for free, since the
record is needed anyway for a file that cannot be restored. More effort for it would need a new reason.

### Ctrl-C used to leave the mutant there

It ended the tool at once and without a word, and a `git commit -a` could then commit the mutant. Now the tool notes the signal, gives the command
half a second to end, kills it if needed, restores the file and ends as the signal would have ended it. The last part matters in a loop. A shell goes on
with the next mutation after a program that exits by itself on Ctrl-C, whatever its code.

The standard library cannot notice a signal, so this takes the crate `signal-hook`, which brings `libc`. An earlier version avoided `libc`. The owner asked on
what ground, and the agent answered that no goal stood behind it. A closed terminal is left out, because noticing it would defeat `nohup`.

On macOS two tests that send SIGTERM passed in December 2026, and the one that sends Ctrl-C has yet to run there. On Windows the crate notices Ctrl-C and there is no SIGTERM. Ending a program from the task manager is like SIGKILL.

### Nobody who reads the output can hold the mutant in place

The tool reads the output of the command to find its evidence. In the first version a stalled reader delayed the restore, the unread output filled
the memory, and a background process that kept printing held the run open. A reviewer reproduced all three. Now the command waits when nobody reads, as it would without the tool, and the part that
restores never waits for a reader. After the command has ended, the tool goes on reading for one second, or for ten if a slow reader is the cause.

The first repair covered only the output of the command. The tool still printed lines of its own while the mutant was in place, such as "running:", and a second
review showed that they could block it, and that SIGTERM did not help then. So the threads that pass on the output of a command now also print the line that belongs above it.
Between writing the mutant and restoring the file, the main thread prints nothing.

### After SIGKILL

No program can react to it. Every new run is refused until you use `mutate restore`. If the run was stopped during the baseline, there is nothing to restore, and
`restore --discard` drops the record. The command itself goes on running, since nobody tells it. One of our own tests once left 14 processes on the owner's machine. If it
writes to the file during a later run, that run finds a text that is not its mutant and leaves it alone.

### How `restore` knows that a run is still going

Restoring under a live run would change what its command reads. So `restore` refuses while the process that took the record exists. Outside Linux that is judged wrongly
in some cases, see `issue@mutate@a-run-s-liveness-is-read-wrongly-outside-linux`.

- `relies-on` `design@mutate@restore-by-comparison`

## Where do the paths and the command start? `subject:paths-start-at-the-project`

At the root of the project, wherever you are inside it. The root is the nearest directory with a
`knowledge-architect.toml`. In a repository without one, it is the top of the Git worktree.

### Two programs once read the same path differently

`cargo x mutate` always used the project's root, and `klarch mutate` the top of the repository. In a project below the top they mutated different files, and nothing said
so when both had a `README.md`. Nobody reported having met it. `klarch` now follows the older rule, which projects already used.

They still differ in a repository without a project that lies inside another project. `klarch mutate` stops there, and `cargo x mutate` of our own `xtask` takes the project around it.
New projects get no `cargo x mutate` any more, since `cargo klarch mutate` is in the same program. Ours stays, because it can still be built when a mutation breaks the checker.

### Why not the directory you are in?

A shell completes a path from there, so many people will type that. One rule for the file, the patch and the command is easier to
state in instructions that agents share. Nobody has weighed the two at length. When the working directory or the top of the repository has a file of the same relative path, the
tool says which one it takes. If only the working directory has it, the tool prints the path to pass.

## Why does a patch give the same mutant on every machine? `subject:patches-applied-without-git-conversions`

`git apply` turns a patch into the mutant. It follows the settings of the machine. Git for Windows
changes line endings by default, and other settings strip spaces or rewrite content. A reviewer
constructed a case where the mutant was not the one in the patch, and another where a patch that changes nothing gave `SURVIVED`.
Nobody met either in use.

The command the tool prints to reverse a mutation runs in the caller's repository. With the default of
Git for Windows it also gave every line of the file a Windows ending, so the printed command turns that
setting off. A test on GitHub's machine showed it.

### In a repository of its own, with every conversion off

The tool applies the patch to a copy, in a new repository inside the record. The attributes and options it sets there are in `path@mutate@src/run.rs`, with a test for each. A
patch that no longer fits is refused before the file is touched.

The caller's own repository must not reach that Git either. A hook or `git rebase -x` names it in the environment, and a run started from one once marked the main
repository as bare. See `design@git@one-tested-way-to-use-git`.

### What a patch cannot do

`path@mutate@README.md` lists it. Two of the cases there, a symbolic link and a line that looks like a file name, were constructed by reviewers. Nobody has
met them, so they are left as they are.

- `relies-on` `design@git@one-tested-way-to-use-git`
