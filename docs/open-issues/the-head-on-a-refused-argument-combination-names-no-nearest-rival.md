---
kind: observation
---
# Why exclude invalid argument combinations from domain types?

`design@knowledge-architect@a-refused-argument-combination-is-a-domain-type`
explains why public arguments need validation even when callers bypass
the parser. Should the domain exclude invalid combinations through
its types or reject them when a domain function runs?

## Context

Commit 830a8e2f2 separated this choice from
`design@cli@command-parsing-home`. Its message explains why parser
checks alone are insufficient and explicitly reports finding no recorded
comparison with rejection by a domain function. The review tracked that
gap in 2e2167907. For an example, `design@check@fix-with-staged` discusses
why combining two modes is problematic. The same concern could motivate
either representation.

## Why it matters

A contributor extending a command could mistake the need to handle
callers bypassing the parser for an argument that settles the domain
representation too.

## When to revisit

When changing or auditing this boundary, compare both representations against
actual callers and the timing of failures. Distinguish the grounds for
the present choice from any explanation recovered about its origin.
Reconsider the design if another approach serves the callers better.
