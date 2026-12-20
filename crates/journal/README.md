# knowledge-architect-journal

A passive record of information gathered during development. An observation
can help reconstruct an investigation. It does not certify that a report
is true, that its recipient read it or that a task is complete.

The internal library opens one SQLite journal under the principal
checkout's ignored operations directory. Each project in the clone has
its own view. Linked worktrees of that project share observations.
Worker reports refer to the immutable bytes written by execution.
Preserve those files with the journal.

See [the storage design](docs/design/general.md) for publication and recovery.

## Investigating an observation

Use the project's pinned command in place of `klarch`.

- `klarch journal list` shows observations in the current session family.
  Select a different population with `--family`, `--operation`, `--worker`
  or `--manual`. If both providers' identifiers are present, select explicitly.
- `klarch journal search 'pool' --kind report` searches original answers.
  Use `--regex` for a pattern. Missing bytes appear as gaps.
- `klarch journal show 12` gives the original and links to related observations.
- `klarch journal transcript --from 30 --to 45` reads native messages.
  Select a tool by adding `--tool CALL_ID`. A review normally sees the
  prefix available at dispatch. Use `--latest` to investigate later material.
- `klarch journal note 'Check the timeout premise' --source 'discussion L34'`
  leaves a tentative lead. Verify it against the current project before relying on it.

## Keeping selected evidence

For example, preserve a worker report and the exchange that prompted it.

```sh
klarch journal export 2026-12-19-timeouts --subject 'Timeout investigation' \
  --circumstances 'The first trial stopped before receipt' \
  --record 12 --transcript --from 30 --to 45
```

The command creates a new directory under `path@elsewhere@example-project/.knowledge-architect/history/`.
It applies the transcript redaction rules. Screen the result under the
project's publication policy. Check attribution and keep any corrections
or qualifications needed to understand the excerpt. Commit the directory,
then remove it in a later commit. Preserve both commits through integration.

Find a selection with `git log --diff-filter=A -- .knowledge-architect/history/`
and read it with `git show COMMIT:PATH`. Historical quotations may name
records that have since changed or disappeared.
