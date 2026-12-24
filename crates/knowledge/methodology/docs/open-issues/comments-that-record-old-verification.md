---
kind: opportunity
---
# Many comments beside our code record old checks rather than reasons

Under earlier rules, tests here carry comments that say which edit of the source once made
them fail. A reason for an unusual input helps the next editor keep what the
test observes. A record of last month's experiment can go stale, and teaches a
later agent that every test nearby needs the same. The owner considers
cleaning this up important and wants to discuss it first.

## What to settle with the owner

- Which part of such comments helps someone who edits the code? Compare a few real ones.
- When is a procedure worth keeping so that someone can repeat it?
- Do we clean up in one pass, or as files are touched? The second
  leaves many misleading examples in place for long.

Since 0.13 an agent asks what a reader will learn from a comment when its change
makes that comment outdated, see `design@knowledge@preserving-understanding`. That settles nothing
for the comments nobody touches.

`design@methodology@reasoning-behind-tests` holds the current advice for new comments. In
December 2026 the parts of the record we migrated also removed the comments and tests
that only served an old text, so look at what is left.
