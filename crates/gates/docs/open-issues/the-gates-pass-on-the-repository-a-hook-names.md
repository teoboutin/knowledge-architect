---
kind: defect
---
# Tests run by the gates can write into the contributor's repository

In a pre-push hook of a linked worktree, and below `git rebase -x`, Git puts the location of that worktree in `GIT_DIR`, per
`grounding@version-control@variables-git-sets-for-commands`. The gates hand their environment on to what they run. If a project's tests make
repositories of their own, they then write into the contributor's.

It happened to our own suite in a trial on 24 December 2026, started by `cargo test`. Ours is protected now by
`design@knowledge-architect@tests-apart-from-the-callers-git`. A project that uses the gates is not. We know of none that met it.

## Leads

- Remove the variables from the environment of every gate, as `RUSTC_BOOTSTRAP` already is, per `design@gates@gates-scrub-rustc-bootstrap`. A gate
  works on the project in its directory and has no use for them. We recommend this.
- `GIT_INDEX_FILE` needs a decision. Tests can damage the index it names, and the gate `clean` refuses while it is set. A project could have a gate of its own that
  runs `check --staged` in a pre-commit hook. It could set the variable for that gate.
- Refusing to start is the alternative. The contributor then has to find out how to unset the variables.
