---
kind: question
---
# What would improve supervision of many concurrent operations?

After a lost response, inspect operations before repeating a paid launch.
If distinguishing concurrent identical requests becomes a problem,
investigate caller-supplied request identifiers and their reuse rules.
A background wait currently covers completion. Compare native notifications
only if polling or partial results repeatedly delay real work.

Shared prefix caching is a separate possible economy. Measure the actual
shared prefix, cost and available provider support under ordinary subscriptions
before introducing dependencies. Never assume a cache hit on continuation.
