# Harness adapters

This Component holds decisions shared by the adapter crates. It has no
library. Worker contracts live in `path@agents@src/lib.rs`.

| Adapter | Local worker | Transcript |
| --- | --- | --- |
| [Claude Code](claude/README.md) | Independent shell and file investigation in a leased checkout | Existing reader in `path@transcript@src/lib.rs` |
| [Codex](codex/README.md) | Independent shell and file investigation in a leased checkout | Local reader in `path@transcript@src/lib.rs` |

This inventory describes individual capabilities. An adapter alone does
not establish end-to-end support for a harness.
