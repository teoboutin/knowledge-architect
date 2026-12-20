# Design

## Storage within a clone `group:storage-within-a-clone`

### Find the same project from any linked checkout `##shared-location`

Use Git's principal checkout and the project's relative prefix. A feature
checkout can disappear before a worker finishes. The repository alone cannot
distinguish nested projects. Reject a prefix that cannot be represented in
UTF-8 because lossy conversion can identify two projects as one. A project
move needs explicit reconciliation.

Keep operations below the anchored ignored state directory. Reserve case
variants against tracked files so that a checkout on a case-insensitive
host cannot alias a tracked path. Check path components for redirection
and SQLite files including sidecars for hard links. These checks catch
misplacement on a trusted local filesystem. They assume nobody swaps paths
during use. Inspection stops at a missing directory without creating it.

### Publish bytes before references `##immutable-publication`

A reader can recover after a failed transaction if the failure leaves
unreferenced data. It cannot reconstruct bytes that a committed reference
promised but the writer never published. Write and sync a temporary file
beside its destination, publish without replacement and verify any existing
copy. Check size and digest on every read so a damaged copy cannot support
a claim. Preserve it for investigation. Sidecars or artifacts without their
database can be the only trace of a paid launch. Require recovery before
initialization in that case.

Keep these artifacts under operations. Older Work cleanup knows only its
own references and could offer shared bytes for deletion. Execution and
the journal can share a content address. Neither can infer from its own
references that deleting the file is safe.
