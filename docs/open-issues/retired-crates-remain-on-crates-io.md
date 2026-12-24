---
kind: task
---
# Placeholders of eight crates we removed are still on crates.io

They hold the names of crates removed on 23 December 2026. Each says that the next release will
publish it, which is no longer true.

## Context

The names, after `knowledge-architect-`, are `agents`, `claude`, `codex`, `execution`, `journal`, `local-state` and
`orchestration`. All have only version 0.0.0. `knowledge-architect-work` is an eighth. Cargo's copy of the index on the owner's
machine lists it at 0.0.0, which was true when Cargo fetched it.

Only the owner can delete a crate. They were told about the seven on 24 December 2026. Their script,
kept outside this repository, still lists them, so running it after the deletion would publish them again. See
`design@knowledge-architect@new-crate-placeholder`, which also says what became of the crates that had real versions.

## Why it matters

Nothing is developed behind these names any more, which is what the policy of crates.io is about
(`grounding@knowledge-architect@name-policy`). Someone who finds one of these pages is told to expect something that will not
come.

## Possible resolution

The owner removes them from the script, then deletes them.
