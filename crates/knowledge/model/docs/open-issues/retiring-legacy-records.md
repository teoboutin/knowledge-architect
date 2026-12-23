---
kind: task
---
# Remove legacy record support around the release of 0.13

The owner plans to remove `legacy-records` completely once 0.13 is out, and
doubts how useful the mode is even now. This repository still declares it.
Without it, 562 of our design subjects lacked an internal heading when last
counted at PR 172. Thaum has yet to upgrade.

The owner is also considering its removal before that release. They will
migrate other projects on a long-lived branch that recovers past knowledge
and brings the record into good shape, and may recommend the same in the
changelog. Such a migration needs no mode. Two questions come first. `commits`
judges every commit of a branch, so how would those in the middle of a long
migration pass? What lists the remaining work, since `migration` answers only
with the mode on and `check` stops at the first phase that fails?

Move our mock projects first, as described in
`issue@testing@mocks-stay-on-the-old-record-format`, so that 0.13 itself is
tested in the format that stays. Check how callers will examine historical
commits that still opt in, and what an adopter upgrading across several
releases would need.

Separate the installed Claude reader from other migration support.
A review here found that the version 0.12.0 tag stopped on the manifest
and five later historical samples stopped on layout before checking
document citations. The legacy installation tests instead start with
a current layout. Does any adopter actually keep the old installation
after converting the layout? Also test whether reading the parent of
the first migrated commit still needs the old definitions to check
its message.
