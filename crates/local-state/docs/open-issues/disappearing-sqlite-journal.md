---
kind: observation
---
# Opening worker storage can report a hard-linked SQLite journal during concurrent use

In the first [Linux run on PR 176](https://github.com/teoboutin/knowledge-architect/actions/runs/51080068679/attempts/1),
a child in `preparation_serializes_only_the_builds` failed at
`Store::open` in `path@orchestration@src/investigations/tests/processes.rs`.
The diagnostic named execution.sqlite-journal as hard-linked. The parent
timed out waiting for the batch. We do not know the link count on CI.

## Lead

On Unix, `check_database_file` in `path@local-state@src/lib.rs`
reports this error for any link count other than one. SQLite can
remove a rollback journal while another process inspects it. A zero
count during removal would produce the same message as multiple links.

In a five-second Linux experiment one process repeatedly updated
a single row and committed using Python sqlite3 in DELETE journal
mode with synchronous off. A second process repeatedly called lstat
on the journal, skipping missing files. It observed 39,249 zero counts
and 2,800,493 counts of one. This demonstrates a possible observation
on a local filesystem. The experiment did not reproduce the worker
failure or establish its frequency under ordinary durability settings.

Capture the count on failure. Distinguish a disappearing sidecar
from a missing database and a file with multiple links. Check what
concurrent workers can safely do while preserving the protections
in `design@local-state@shared-location`.
