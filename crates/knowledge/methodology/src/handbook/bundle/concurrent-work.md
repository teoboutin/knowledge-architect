Use the feature worktree assigned to this task. If you need a new one, run
`{{command}} worktree feature <branch> --at {{base}}` from the principal checkout.
If that names a branch of a remote, run `git fetch` first.

%% See `design@methodology@procedure-replacement`.
Edit, commit, run checks and launch agents in the directory it prints first. Set
that directory in each call, since a call sent beside a `cd` can still run in the
old one.
