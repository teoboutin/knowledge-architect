---
kind: defect
---
# A reading copy cut short by a full disk stops the next `check --fix`

`check --fix` writes docs/principles.md and docs/assumptions.md. If the disk is full at that moment, the file stays
behind empty or cut short. The next run takes it for something the project wrote, because its first line is missing, and
asks to move it aside. Deleting the file is enough, and the message does not say so.

We found it on 24 December 2026 by making each write of `klarch init` fail in turn. Nobody is known to have met it, and no
text of the project is lost.

## Lead

Remove a file whose write failed, or write it under another name and rename it, as `init` does for its own files.
