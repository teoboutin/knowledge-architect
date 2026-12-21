# Knowledge-architect

We develop methods and Rust tools for maintaining substantial software
projects with agents. We use them here too. Treat defects in the checker,
handbook or workflow as project findings.

Read [the repository guide](.knowledge-architect/guide.md) for Git,
verification and where project knowledge lives. Use `{{command}}` from
the active feature checkout. For Rust changes also read
[development](.knowledge-architect/development.md).

GitHub integrates this project's changes. Before creating a new feature
worktree, refresh the clean principal checkout on main with
`git fetch origin main` followed by `git merge --ff-only origin/main`.
If local main differs from origin/main afterwards, investigate before
starting. A completed merge elsewhere can change both code and records.

Before working on a release, a new published crate or a placeholder
removal, read [release instructions](.knowledge-architect/release.md).
Publication requires separate authorization from the owner.
