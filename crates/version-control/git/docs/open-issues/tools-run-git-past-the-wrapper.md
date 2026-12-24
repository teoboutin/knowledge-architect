---
kind: opportunity
---
# Some of our code still starts Git without the library

`git grep -l 'Command::new("git")' -- '*.rs'` lists the files. Beside the library itself, all are tests but two. Those two
are `path@mutate@src/run.rs` and `path@mutate@src/harness.rs`.

What the library does for every call is then missing or copied. `mutate` keeps its own
list of the variables to remove, which it uses for its own calls and for the command it tests, after a mutation run once damaged a real
repository, per `design@git@one-tested-way-to-use-git`.

## What stands in the way

`Invocation` keeps its environment, its input and its exit code to
itself. A test that commits needs an identity in the environment. `git init` and `git apply` in
a scratch directory have no function in the library. `rev-parse --git-path` has one,
`git_path`, which refuses to run while `GIT_INDEX_FILE` is set.

`component_dir` and `CRATE_DIR` in `path@git@src/lib.rs` serve the checker and have nothing to
do with Git.

## Leads

- Move the two calls of `mutate` first. They are the ones that ran in a real
  repository. Its list of variables goes with them. Importing only the list, which the library
  now exports for the gates, would add the dependency and leave the second wrapper.
- A test that checks the library or a command built on it is better off without it. For the others, ask what a test needs before
  opening more of `Invocation`.
