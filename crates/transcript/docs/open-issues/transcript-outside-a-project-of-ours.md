---
kind: opportunity
---
# Let `transcript` work outside a project that uses our tools

On 5 December 2026 the owner said that "extending transcript to other projects would be fairly convenient too tbh". Run
elsewhere, it stops at "no knowledge-architect.toml at or above". `--all-projects` reads every project, but it has to be started
inside one of ours.

Nothing was decided or planned.

## Leads

- The reader needs the root of the project and its worktrees, and Git can give both. `history` already runs without our manifest.
- Decide what the project is when there is no repository either. The current directory may do.
- `--redact` needs the same roots.
