---
kind: question
---
# Which guidance helps design testing infrastructure?

## Summary

Consider which testing strategies deserve guidance beyond the planned
initial reference, especially when working with interacting systems.

## Details

### What

The owner supplied an agent-assisted overview titled “Software Testing:
Methods & Glossary” and expanded it with experience from several projects.
Ask the owner for the overview if revisiting its examples. It offers leads
for investigation. The owner has more experience with reusable oracles
than with continuously running services coordinating concurrent work
across several protocols.

The initial reference is to cover drivers, oracles, invariants, verification
scopes, testable interfaces and targeted mutation. Revisit broader topics
when an actual project gives us experience to examine. Candidates include
checking expectations across service boundaries, reproducing failures
under concurrency and observing behaviour under sustained load. Examine
how fixtures, state construction and external resources differ between
individual components and complete systems. Compare using real files and
repositories with isolating expensive or unavailable operations.

### Why it matters

An implementation can be easy to test in isolation and still leave callers unable to exercise interactions or reproduce failures.

### What would close it

Identify consequential design choices missed by the architecture reference. Decide which examples or methods merit independent retrieval and where a required step belongs.
