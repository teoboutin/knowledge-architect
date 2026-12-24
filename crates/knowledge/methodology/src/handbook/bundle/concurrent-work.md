Use the feature worktree assigned to this task. If you need a new one,
run `{{command}} worktree feature <branch> --at {{base}}` from the principal
checkout. If that names a branch of a remote, run `git fetch` first. This
requires an initial commit. For a new repository, follow
[setup](handbook:references/setup.md) first.

%% See `design@methodology@procedure-replacement`.
Make edits and commits, run checks and dispatch workers in the directory
printed on the first line. A separate call sent alongside a directory
change can still run in the original checkout. For example, set the
working directory on the call itself or change into it within the
same command.
