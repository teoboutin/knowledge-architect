# Knowledge-architect

We develop methods and Rust tools for maintaining substantial software
projects with agents. We use them here too. Treat defects in the checker,
handbook or workflow as project findings.

Keep the principal checkout available for concurrent sessions.
Before the first edit, use this task's existing feature worktree or
create one with `{{command}} worktree feature <branch>`. Change to
the directory printed on the first line and work there. This keeps
each session's branch, index and uncommitted changes separate.

Read [the repository guide](.knowledge-architect/guide.md) for Git,
verification and where project knowledge lives. Use `{{command}}` from
the active feature checkout. For Rust changes also read
[development](.knowledge-architect/development.md).

Before working on a release, a new published crate or a placeholder
removal, read [release instructions](.knowledge-architect/release.md).
Publication requires separate authorization from the owner.
