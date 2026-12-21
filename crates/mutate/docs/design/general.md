# Design — mutate

How the hand mutation is built, and why. It serves the check that a test discriminates, performed
even on uncommitted changes. A targeted mutation can expose a test that passes despite the defect it was meant to detect.
Where the crate sits in the project, and who depends on it, is the root's
`design@knowledge-architect@mutation-command-host`.

## What a run mutates `group:what-a-run-mutates`

### A mutation is one the caller writes and names; the tool generates and enumerates none `##mutation-command`

`run` takes one mutation from its caller, `--replace OLD --with NEW` or `--patch`, and applies
it to the live tree; the tool chooses no site and generates no mutant. The value of the check is a
mutation its author writes against a claim, the plausible wrong implementation the claim is about,
and a tool that generates its own mutants answers another question: whether some mutant of a
function survives, not whether the test written for one claim catches the wrong implementation of
that claim. That is why cargo-mutants, which generates its own, by default replacing a function's body, is no
substitute: a function with one tested branch and five untested ones can read as covered, a
mutation the author wrote cannot be expressed at all, and it is an external install that a
project's build does not pin. Running it over a branch's changed code, as a source of leads beside
the hand mutation, is another question, which this head does not settle. It is also why thaum's
sweep, which enumerates the
invariant-check sites of one directory of its engine, is not taken in: a generic sweep would need
each project to declare its sites and its mutation, a recorded list that no second project has asked
for. One mutation per run over a recorded list of
mutations, the sweep generalised, which no goal ranks: the owner's ranking; the list waits for a
second real use.

The owner chose to share the generic part of thaum's tool. Under
`goal@targeted-mutation-testing`, the caller selects a plausible defect.
Sharing the operation lets callers rely on the same baseline, application
and restoration procedure without repeating those steps by hand.

### A run mutates one file, and refuses a patch that names another `##one-file-per-run`

`run` takes the one file `--file` names; a `--patch` that names any other path is refused with 2,
before the baseline. The record, its comparison and its restore are per file, and a patch whose
other hunks the run would drop gives a verdict about a mutant that is not the one the caller wrote.
This is the current limit of the tool, not its scope: a crate that applies a mutation of
several files over one limited to one file, which no goal ranks: the owner's ranking;
`issue@mutate@a-mutation-of-several-files` holds the work.

### The apply, the run and the restore are one command `##one-command-owns-the-interval`

A hand mutation performed as separate acts leaves a window in which the file is mutated and
anything may edit it. Both failures the tool exists to prevent live in that window: an edit inside
it defeats the exact reversal, and nothing between applying and observing establishes that what
ran was mutated. One command bounds the window to its own execution, so the tool asserts both ends,
the read-back line before the command runs and the comparison before the restore, rather than
instructing a session to.

The measurement it rests on was taken in thaum, where the tool was built: performed by hand against
an instruction, three of five mutation checks in a single unit of work were invalid, two because the
edit never applied and one because the verdict was read off a grep that matched cargo's own error
line, as thaum's commit "1f unit 10: who answers a question is one value, so the fabrication is
unrepresentable" records.

### Git converts nothing of the file that a `--patch` run plans, or that a test of the hand mutation compares, whatever the machine's git is set to `##git-converts-no-line-ending`

`apply_in` of `path@mutate@src/run.rs`, which plans the mutant in a scratch repository, gives that
repository the attributes `* -text -ident -filter -working-tree-encoding`, in the file of it that git
reads before the machine's attributes and before the target's own, where the target is a
`.gitattributes`; and `git_in` runs git there under `apply.whitespace=nowarn` and
`apply.ignoreWhitespace=no`. Each turns off one way in which `git apply` writes a mutant other than the
one the patch names, or takes a patch that names another text:

- `-text`: the line endings, under `core.autocrlf=true`, the default of Git for Windows, or an attribute
  that gives the target CRLF;
- `-ident`: the keyword `$Id$`, which an attribute of the machine expands;
- `-filter`: the content, which a filter of the machine's configuration rewrites;
- `-working-tree-encoding`: the encoding, in which git would read and write the target, or refuse it;
- `apply.whitespace=nowarn`: the trailing spaces of an added line, which `fix` strips;
- `apply.ignoreWhitespace=no`: a context line that differs by its spaces, which `change` takes.

A patch that changes nothing then gives a mutant, whose verdict is `SURVIVED`. The test
`a_patch_run_converts_nothing_that_the_machine_s_git_is_set_to_convert` of
`path@mutate@tests/modes.rs` holds each, both ways of a line ending, and fails with any attribute or
either setting taken out. The tests that compare a file a git command wrote run it under
`core.autocrlf=false`: `apply_and_reverse` of `path@mutate@tests/harness.rs` and `linked_worktree` of
`path@mutate@tests/modes.rs`.

The nearest rival, the settings of the machine, gives the mutation's author the conversions they chose
for their checkouts, and a verdict that depends on the machine. A verdict is about the one mutation its caller names, per
`design@mutate@mutation-command`.

**Relies on:**

- `design@mutate@mutation-command`

## How a run gives its verdict `group:how-a-run-gives-its-verdict`

### A verdict is never the tool's exit code, which says only whether the run started and whether the tree is owed a look `##report-not-gate`

The verdict is the exit code of the caller's command, printed as `caught` or `SURVIVED`, or
`unmutatable here` where the `--build` probe failed. A command or a probe that cannot be spawned
gives no verdict. The tool's own code is 0 after any completed run, 1 when it acted and something is
owed on the tree (no verdict reached, the target left mutated, a record still standing), and 2 when
the run never started (a bad argument, no repository, or a precondition that refused before the
target was written). The table's home is the crate-level documentation of `path@mutate@src/lib.rs`.

A survivor is information the session records in its commit, and a run whose mutation survives has
done its work; a nonzero code for it would read as the tool failing. The line between 2 and the
rest keeps the reason of `design@cli@exit-code-ladder`, which binds the commands of `cli::Command` alone: a
caller told "never ran" from "ran". 1 means something else than the ladder's negative answer,
because no answer about a subject is the tool's to give.

**Relies on:**

- `design@cli@exit-code-ladder`

### A build failure of the mutant is told apart from a catch only by a probe the caller names `##build-probe-separates-unbuildable`

A mutant that does not compile makes the command fail for a reason that is no test noticing. With
`--build`, a probe that fails reads `unmutatable here`; without one, a failing command reads
`caught` with the words that it cannot tell the two apart. A verdict tells two causes apart from a
catch, since neither is a test noticing: this one, and a base on which the command already fails,
which is `design@mutate@baseline-runs-by-default`. The probe is the caller's, because the
command is: the tool cannot know which build a command implies. Where the baseline runs, the probe
runs over the unmutated tree first, per `design@mutate@baseline-runs-by-default`, so a probe that
always fails, or cannot start, refuses the run before the target is written. Under
`--no-baseline` it is not run there, and a probe that always fails reads every mutant as
unbuildable, which the printed verdict shows the caller.

### The command runs over the unmutated tree first, and a failure there refuses the run, unless the caller skips it `##baseline-runs-by-default`

Over a base on which the command already fails, every mutation reads as caught, so the baseline is
the default and `--no-baseline` the caller's word that the failure is expected and understood. An
opt-in baseline would leave the default run open to that false catch. With `--build`, the baseline
runs the probe before the command, so a command that builds nothing, such as a script calling a
built binary, takes its baseline on the unmutated build and not on whatever the target directory
holds, a previous run's mutant included.

### The caller's command runs in the caller's environment `##caller-environment-kept`

The baseline, the probe and the command inherit the environment of the process that runs the mode,
`RUSTC_BOOTSTRAP` included. The gates library scrubs that variable from its gates, per
`design@gates@gates-scrub-rustc-bootstrap`, because a verdict of the gates is taken from one run.
A verdict here compares the baseline and the mutant, both under the same environment, so a variable
both inherit changes neither side of the comparison, and a caller who set one for its command gets
it.

## How a run restores `group:how-a-run-restores`

### The restore compares bytes, and writes only what the run produced `##restore-by-comparison`

Write the restored bytes afresh. Renaming a saved copy back can restore
its old timestamp too, leaving Cargo to run the last mutant's binary.

Before restoring, the run reads the target back and compares it with the mutant it wrote. It writes
the pre-image only on equality. When the file differs it writes nothing at all and prints the
mutation's patch, which reverses the hunk and leaves a concurrent edit standing. The restore can
never remove content the run did not itself put there, which is what lets a mutation run over
uncommitted work, per `design@knowledge-architect@no-operation-loses-content`, and what
`design@knowledge-architect@a-tool-s-writes-lose-nothing-the-project-wrote` asks of the crate's own
writes. Holding the mutation
in a worktree instead, so that it could never touch uncommitted work, loses on build cost alone: a
worktree created for a run carries no `target/` directory, so every mutation check would pay a full
cold build of the workspace, on the mid-work case the tool exists for. It was measured in thaum by
dispatching an agent into an isolated worktree and reading `git status`, `git rev-parse HEAD` and
`ls -d target` inside it. That a worktree cannot see uncommitted work is no reason, since a tool can
copy the modified files in, so a shape that removed the cold build would reopen the choice. The
slots of `worktree-pool` that an isolated reviewer runs in fall outside it: a slot persists with its
build between leases, and a mutation run there is governed by
`design@mutate@discard-is-the-callers-word`.

The patch is the fallback, and its bound is measured: `git apply -R` matches the hunk's three
context lines, so any edit inside them makes it refuse; `-C1` narrows the match to one line either
side and recovers an edit two or more lines from the mutation; an edit adjacent to the mutated line,
or on it, reverses under neither, as thaum's commit "[mutate] The review's findings repaired: an
unsound discharge dropped, and the binary put under test" measured. Byte comparison has no such
bound. Every failure of either is a refusal that writes nothing.

**Relies on:**

- `design@knowledge-architect@no-operation-loses-content`
- `design@knowledge-architect@a-tool-s-writes-lose-nothing-the-project-wrote`

### Nothing discharges a recovery record but the caller's `--discard` `##discard-is-the-callers-word`

A restore that refuses leaves the record standing, and the caller drops it with `--discard` once
they have unwound the mutation themselves. `--discard` writes no file, so it cannot be wrong about
the tree. A test that answers "somewhere in this file" where the question is "at this position"
clears a record over a live mutation, and the record is the only copy of the pre-image. Such a test
was adopted first, in thaum where the tool was built: after a refused restore unwound with the
`git apply -R` the tool offers, it applied its own patch forward with `git apply --check` to notice
that the mutation had gone. A reproduction refuted it: `git apply` places a hunk at any offset, so
a command that duplicated the pre-mutation region satisfied the check while the mutant sat
untouched at its site, and the tool reported the record cleared, deleted the pre-image and exited 0
with the mutation live.

The rule binds this crate. Outside it, one boundary applies: a slot of `worktree-pool` that its
holder released. The release relinquishes the slot's whole contents, its mutation record and the
mutant included, per `design@worktree-pool@release-relinquishes-the-slot`, and the pool's next take
removes the record in the slot's own private Git directory before it resets the slot, per
`design@worktree-pool@take-resets-slot`. That removal is no discharge by this crate: the release
is the caller's word, given for the whole slot, and the reset discards the mutated file with its
record, so no mutant outlives the record that describes it in the slot's tracked files. The
target directory may still hold the mutant's build, per
`issue@mutate@the-target-directory-holds-the-last-mutant-s-build-after-a-run`. While a lease holds the slot, and in every other checkout, a feature worktree and the
principal checkout among them, the record stands until `restore` or `--discard`.

### The recovery record is written whole before the target is touched, and kept while the target may lack its content `##record-survives-the-run`

The pre-image, the mutant and the patch are written, complete, before the target is written. A hard
kill at any later instant leaves the original recoverable by `restore`, and a record that reports
itself present always carries its pre-image. A write of the mutant that fails after the file was
opened has truncated it, so the record stays unless the file still holds its pre-image. The record
is where the content is kept when the crate cannot put it back, so that the crate's own writes lose
none of it, per `design@knowledge-architect@a-tool-s-writes-lose-nothing-the-project-wrote`.

The guarantee holds for live work: in a feature worktree, in the principal checkout, and in a slot
while its lease holds. A released slot's record is relinquished with the slot, per
`design@mutate@discard-is-the-callers-word`, so a session that needs the pre-image restores before
it releases. The crate's own writes are the same everywhere; only the pool's reclamation differs.

**Relies on:**

- `design@knowledge-architect@a-tool-s-writes-lose-nothing-the-project-wrote`

### A hard kill of a run does not reach the command it started `##hard-kill-leaves-the-command`

The run starts the caller's command with `std::process` and waits on it, and the command does not
share its fate: a `SIGKILL` of the run leaves the command running, with nothing waiting on it. The
tree is unaffected, since the record is whole before the target is touched, per
`design@mutate@record-survives-the-run`, so `restore` puts the file back whether or not the command
still runs. What is left is a stray process, and, where the command writes to its target, one that
can write into a file a later run has claimed. That later run then loses nothing either: its restore
writes only over the mutant it wrote, per `design@mutate@restore-by-comparison`, so a file the stray
command changed is left as it is and reported. Whether a command a session passes writes to its own
target is not established. Stopping the command would take what `std::process` does not offer: a
`SIGKILL` runs no handler, so only `prctl(PR_SET_PDEATHSIG)` through `libc` reaches the child, a
call the prctl(2) manual page marks Linux-specific, and a process group of the command's own
reaches it on the signals a handler can catch, never on `SIGKILL`. The stray process over a
dependency on `libc`: the session ranked a dependency on `libc` and code for one platform above a
stray process that can write into a file a later run has claimed, which no goal ranks.

**Relies on:**

- `design@mutate@record-survives-the-run`
- `design@mutate@restore-by-comparison`

### The recovery record lives in the git directory `##record-lives-in-the-git-directory`

The record is at the path `git rev-parse --git-path knowledge-architect-mutate` names. The mutation command requires a Git worktree independently of the
documentation workflow. This supplies a recovery location where neither `cargo clean`
nor `git clean` reaches the only copy of a pre-image. No project writes an ignore rule for it, the
checker's walk, which lists untracked files that no ignore rule covers, per
`design@model@git-supplies-the-walk`, never reads it, and each worktree of a repository gets its
own. A directory of the working tree, as thaum's tool keeps under its own directory, would ask every
project to choose and ignore one, and `target/` would lose the record to a routine `cargo clean`.
