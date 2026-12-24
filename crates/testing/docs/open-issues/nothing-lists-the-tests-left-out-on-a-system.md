---
kind: opportunity
---
# Nothing lists the tests left out on a system with the reason

`design@knowledge-architect@platform-skips` names two good reasons to leave a test out on a system. Only a reviewer can notice a third.
In November 2026 a test of ordinary behaviour carried `#[cfg(unix)]` with no reason beside it. It passed every gate and one review, and
was found by a later review of the whole branch. A month later 23 of 31 such marks named no reason.

The mark is one line, which a reader of the test takes for setup.

## Leads

- Write the reason beside each of today's marks. `git grep -nwE 'unix|windows|target_os' -- '*.rs'` finds them among other uses.
- A test could list the marks and refuse one without a reason. It would only see that a text is there. Weigh that against another
  rule to satisfy, per `principle@rules-serve-quality`.
