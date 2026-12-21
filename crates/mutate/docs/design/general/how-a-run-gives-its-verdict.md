# How a run gives its verdict

## A verdict is never the tool's exit code, which says only whether the run started and whether the tree is owed a look `subject:report-not-gate`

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

- `relies-on` `design@cli@exit-code-ladder`

## A build failure of the mutant is told apart from a catch only by a probe the caller names `subject:build-probe-separates-unbuildable`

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

## The command runs over the unmutated tree first, and a failure there refuses the run, unless the caller skips it `subject:baseline-runs-by-default`

Over a base on which the command already fails, every mutation reads as caught, so the baseline is
the default and `--no-baseline` the caller's word that the failure is expected and understood. An
opt-in baseline would leave the default run open to that false catch. With `--build`, the baseline
runs the probe before the command, so a command that builds nothing, such as a script calling a
built binary, takes its baseline on the unmutated build and not on whatever the target directory
holds, a previous run's mutant included.

## The caller's command runs in the caller's environment `subject:caller-environment-kept`

The baseline, the probe and the command inherit the environment of the process that runs the mode,
`RUSTC_BOOTSTRAP` included. The gates library scrubs that variable from its gates, per
`design@gates@gates-scrub-rustc-bootstrap`, because a verdict of the gates is taken from one run.
A verdict here compares the baseline and the mutant, both under the same environment, so a variable
both inherit changes neither side of the comparison, and a caller who set one for its command gets
it.
