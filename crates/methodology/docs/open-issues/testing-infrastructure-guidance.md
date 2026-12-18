---
kind: question
---
# Which guidance helps design testing infrastructure?

## Summary

The owner has additional material on testing infrastructure to consider separately from the first two methodological references.

## Details

### What

Recover that material with the owner. Examine actual projects where unit, integration and whole-system tests require different fixtures, state construction, or external resources. Compare repeatable use of real files and repositories with separating expensive or unavailable operations.

### Why it matters

An implementation can be easy to test in isolation and still leave callers unable to exercise interactions or reproduce failures.

### What would close it

Identify consequential design choices missed by the architecture reference. Decide which examples or methods merit independent retrieval and where a required step belongs.
