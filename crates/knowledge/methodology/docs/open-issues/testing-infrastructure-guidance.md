---
kind: question
---
# Which guidance would help test systems of interacting services?

The references on test oracles and on architecture cover drivers, oracles, testable interfaces
and targeted mutation. A project can follow them, test each component well in isolation, and
still leave callers unable to exercise interactions or reproduce a failure.

The owner has more experience with reusable oracles than with continuously running services that
coordinate concurrent work across several protocols. Wait until a project gives us experience to
examine. Candidates are

- checking expectations across service boundaries,
- reproducing failures under concurrency,
- observing behaviour under sustained load,
- how fixtures, state construction and external resources differ between a component and a
  complete system, and
- when to use real files and repositories, and when to isolate an expensive or unavailable
  operation.

The owner has an overview titled “Software Testing: Methods & Glossary”, written with an agent
and expanded from several projects. Ask them for it. It offers leads and no established
findings.
