---
kind: question
---
# When can the checker retire legacy record support?

Keep compatibility available to other projects after our migration.
Reconsider after Thaum also upgrades. No retirement date is set.
Check how callers will examine historical commits that still opt in,
and what an adopter upgrading across several releases would need.

Separate the installed Claude reader from other migration support.
A review here found that the version 0.12.0 tag stopped on the manifest
and five later historical samples stopped on layout before checking
document citations. The legacy installation tests instead start with
a current layout. Does any adopter actually keep the old installation
after converting the layout? Also test whether reading the parent of
the first migrated commit still needs the old definitions to check
its message.
