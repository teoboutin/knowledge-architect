# Harness adapters

This Component holds decisions shared by the adapter crates. It has no
library. Worker contracts live in `path@agents@src/lib.rs`.

| Adapter | Local worker | Transcript |
| --- | --- | --- |
| [Claude Code](claude/README.md) | Independent read through the installed CLI | Existing reader in `path@transcript@src/lib.rs` |
| [Codex](codex/README.md) | Independent read through the installed CLI | Local reader in `path@transcript@src/lib.rs` |

This inventory describes individual capabilities. An adapter alone does
not establish end-to-end support for a harness.
