# knowledge-architect-local-state

This internal crate locates operation data in the principal checkout at
.knowledge-architect/state/operations/. Ignore /.knowledge-architect/state/
in that checkout's root `.gitignore`. Each project has the same prefix in all
linked checkouts. Moving a project changes its prefix.

Use `Location::existing` for inspection. Check `database_present` before
connecting to the execution database. Initialize that database before
publishing artifacts. Keep the database and its artifacts together when
recovering a damaged store. Bytes are private to the clone, unencrypted
and shared by its projects. A reference verifies content, not authority.
