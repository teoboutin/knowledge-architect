---
kind: task
---
# Placeholders of seven crates we removed are still on crates.io

They hold the names of crates removed on 23 December 2026. After `knowledge-architect-` the names are `agents`, `claude`, `codex`,
`execution`, `journal`, `local-state` and `orchestration`. All have only version 0.0.0.

Each says that the next release will publish it, so someone who finds one of these pages is told to expect something that will not
come. Nothing is developed behind these names any more, which is what the policy of crates.io is about
(`grounding@knowledge-architect@crates-io-policy-on-reserving-a-name`).

Only the owner can delete a crate. They were told about the seven on 24 December 2026. They first have to remove them from their
script, kept outside this repository, since running it after the deletion would publish them again. See
`design@knowledge-architect@new-crate-placeholder`, which also says what became of the crates that had real versions.
