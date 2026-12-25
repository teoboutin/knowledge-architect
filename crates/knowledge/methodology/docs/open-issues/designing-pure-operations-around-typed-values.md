---
kind: question
---
# Where does separating pure logic from effects help in practice?

Design and the architecture reference teach the method, with Model, Input, Logic, Outcome and Render, and with actions and events where an
effect needs them. See `design@methodology@separating-responsibilities`. Compare its use in real implementations, including
cases where an extra boundary makes the design harder to follow or materially slower. Evaluate the costs before extending the
shared guidance.

`design@knowledge-architect@a-typed-command-returns-its-outcome` applies it to our own commands, and some have been
changed that way. They are a place to start.

## A builder of small projects for tests

To test a validator, we thought of a builder that makes small projects in code, by adding a component, a register and an entry while it keeps identities
and derived indexes right. It would also have to describe a project that is wrong. Compare small examples with what the
real reader constructs.

On 19 December 2026 the owner thought of merging two such projects, to test whether what holds in each still holds in both, or stops
holding, without writing many separate projects. They were unsure of that idea: "I am not certain of the applicablity of this endeavour and of its feasibility. It does feel useful right now. Otherwise I think
there is little purpose of this builder over a mock project in the tree." So look for a test that a mock cannot serve before building one. A merge may be
one.
