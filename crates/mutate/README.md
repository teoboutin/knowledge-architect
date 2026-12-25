# knowledge-architect-mutate

Would a test notice this mistake? Introduce the mistake, run the test and look. `klarch mutate` does this with one
change that you write. It changes the file, runs your command, puts the file back and says what happened, with
uncommitted work in the file or not. If the change was no longer in the file when the command ended, you get no verdict.

In a Git repository `klarch mutate` needs no project of ours. A project with a maintenance crate can have the same command as
`cargo x mutate`. The reasons behind it are in `register@mutate@design`.

```sh
klarch mutate run --file <FILE> --replace <OLD> --with <NEW> [options] -- <command>
klarch mutate run --file <FILE> --patch <PATCH>              [options] -- <command>
    --line <LINE>         which <OLD>, where it occurs more than once
    --build "<command>"   check first that the mutant builds
    --no-baseline         do not run <command> over the original first
klarch mutate restore              # after a run that was killed
klarch mutate restore --discard    # forget that run and change no file
```

```
$ klarch mutate run --file crates/mutate/src/harness.rs \
    --replace '0 => Err(PlanError::NotFound),' --with '0 => Ok(source.to_string()),' \
    --build 'cargo test -p knowledge-architect-mutate --no-run --quiet' \
    -- cargo test -p knowledge-architect-mutate --quiet --test harness
baseline: build probe: cargo test -p knowledge-architect-mutate --no-run --quiet
baseline: running the command over the unmutated tree
...
mutation applied to crates/mutate/src/harness.rs, first changed line 71
build probe: cargo test -p knowledge-architect-mutate --no-run --quiet
running: cargo test -p knowledge-architect-mutate --quiet --test harness
...
crates/mutate/src/harness.rs restored
crates/mutate/src/harness.rs: caught, 1 of 32 tests failed: plan_replace_refuses_an_absent_pattern
```

## What does the verdict tell me?

| Verdict | What happened | What to check |
| --- | --- | --- |
| `caught` | The command failed. | Is the failed test the one you meant? If the line names no test, something else failed, such as the build or a full disk. |
| `SURVIVED` | The command succeeded. | Did the number of tests include yours? Did the change reach the program? |
| `unmutatable here` | The mutant does not build. | Try another mutation. |
| `no verdict` | The result would mean nothing. The line says why. | Repair the cause and run again. |

- **Evidence.** The names and numbers come from the output of `cargo test` or nextest. For another command you see its first error and last line. `cargo test`
  with a name that selects no test is refused. With `--quiet`, Cargo does not say which test programs it starts. The tool then refuses if
  the name left out every test it can count. It cannot see a test program with a harness of its own (`harness = false`), so it also refuses where only such a
  program ran. Leave out `--quiet` there. In the other cases look at the number of tests.
- **Output that was cut short.** If whoever reads the output is too slow or has stalled, the tool stops waiting ten seconds after the command ended, to put the file
  back. The verdict then says that the output was cut short. A failed test may be in the missing part, so run again.
- **Git's variables are removed.** Your command and the build do not see `GIT_DIR`, `GIT_WORK_TREE` and the others by which Git names a repository or its
  index, so a test cannot write into the repository of a hook that started the tool.
- **Pass `--build` when the mutant might not compile.** Let it build everything the command builds, such as `cargo test --no-run` before
  `cargo test`. Doc tests are not part of that build. It is run without a shell and split at spaces.
- **The original has to pass.** The command runs over it first. `--no-baseline` skips this when you know why it fails. Every mutation then
  reads as caught.
- **A mutant can loop.** The tool sets no limit. Put one in the command, as in `-- timeout 60 cargo test`. A `caught` with exit status 124 is then the limit.
- **A pipe hides a failure.** `-- sh -c 'cargo test | tail'` has the exit code of `tail`.

## Is my file safe?

- **It comes back exactly**, also after Ctrl-C. You never need `git checkout` or a reset, which would discard your other edits too. If someone changed it during the run, the tool leaves it alone, gives no verdict and prints the
  commands that take out the mutation and keep the edit.
- **After a run that was killed**, `klarch mutate restore` puts it back. The original is in Git's directory, where
  `git rev-parse --git-path knowledge-architect-mutate` points. The next run is refused until you do this. If you repaired the file yourself, use `--discard`.
- **Only this file comes back.** If other files that Git tracks changed during the run, the verdict ends with their names, as in
  `Also changed during the run, and not put back: Cargo.lock`. That is usual after a mutation of `Cargo.toml`. The tool cannot know who wrote them,
  so look with `git diff` before you undo anything. New files that Git does not track are not named.
  A run that was killed prints no verdict, and `restore` names no other file, so look at `git status` after it.
- **The built program is still the mutant's** until the next build. Do not start it directly after a run.
- **One run at a time** in each worktree.

The programs that the command started can go on after a run that was stopped or killed, such as a test in an endless loop. Stop them yourself. After Ctrl-C in a
terminal they have usually ended too. If the command deletes the file, it comes back with default permissions.

## Which file do I name?

Paths start at the root of the project, from any directory in it. That is the nearest directory with a knowledge-architect.toml, or the top of the Git
worktree if there is none. The command starts there too.

- `--replace` needs a text that occurs once. If it occurs more often, the refusal prints the lines on which it starts. Name one with `--line`, take in
  some of what surrounds the text, or write a patch.
- `--patch` takes the output of `git diff`, for a change in several places. It has to change the file that `--file` names and no other. In a project below the
  top of the repository use `git diff --relative`. Names without `a/` and `b/`, or with other prefixes, are refused.
- The file has to exist, be text and be reached without a symbolic link. A patch cannot create or delete it, and a change of its mode is ignored.

The tool also refuses a patch that removes a line beginning with `-- ` or adds one beginning with `++ `, and it misreads one that replaces the file by a
symbolic link.

## Could the mutation change the experiment itself?

**Cargo configuration.** Cargo also reads the .cargo/config.toml of enclosing directories. In a worktree inside another checkout, a setting you
remove can still come from there. Run such an experiment outside, and check what the build really uses.

**A build script.** Cargo runs it again only when a file it names has changed. A mutation of another file it reads survives, because nothing is built.

**The tool itself.** `cargo x mutate` is built from the project. If the mutation breaks that build, `restore` cannot start. Keep a copy of the program outside the
build directory first, and try that it starts.

## Exit codes

They say whether the run worked. They are never the verdict.

| Code | Meaning |
| --- | --- |
| `0` | The run completed. Read the verdict. |
| `1` | There is no verdict, or the file could not be put back. The output says which. |
| `2` | It never started, and changed no file. |

A run that Ctrl-C or SIGTERM ends restores the file and then ends by that signal, so that a loop around it stops too.

## The library

A maintenance crate takes `MutateCommand` into its own command line and passes it to `knowledge_architect_mutate::run` with the root of the project. The
documentation of the crate, on docs.rs, describes it.
