---
kind: task
---
# Eight crates we no longer develop are still on crates.io

Seven are placeholders of crates removed on 23 December 2026. Each says that the next release will
publish it, which is no longer true. The eighth, `agent-skills`, has real versions and nothing says what
should become of it.

## Context

| Crate, after `knowledge-architect-` | On crates.io |
| --- | --- |
| `agents`, `claude`, `codex`, `execution`, `journal`, `local-state`, `orchestration` | Only 0.0.0 |
| `agent-skills` | Real versions up to 0.12.0. Its code became `methodology`. |

A placeholder of `knowledge-architect-work` may exist too. An agent said so on 19 December, and we have not looked.

Only the owner can delete a crate. They were told about the seven on 24 December 2026. Their script,
kept outside this repository, still lists them, so running it after the deletion would publish them again. See
`design@knowledge-architect@new-crate-placeholder`.

## Why it matters

Nothing is developed behind these names any more, which is what the policy of crates.io is about
(`grounding@knowledge-architect@name-policy`). Someone who finds one of these pages is told to expect something that will not
come. Someone who finds `agent-skills` sees no sign that it moved.

## Possible resolution

- The owner removes the seven from the script, then deletes them.
- Decide what a reader of `agent-skills` should find. Leaving it alone, or one last version whose page names
  `methodology`, are two possibilities. Write the answer in the design for the next crate we retire.
