---
kind: question
---
# Could a versioned installation of klarch replace embedding it for most projects?

## Summary

A project currently builds its own maintenance binary to pin klarch and
register Rust extensions. The owner identifies Thaum's verbatim citation
checks as the current reason for needing extensions. Could built-in checks
and manifest customization cover that use while letting projects select
a locally installed executable independently of their own builds?

## Details

### What

Compare the existing Cargo integration with a version-specific installation
selected by the project. Investigate how a clean checkout, CI and an agent
in a linked worktree would obtain and verify the intended version. Include
two worktrees using different pins, a broken project build, an upgrade
and concurrent operations. An installed executable can still be replaced.
Check how an upgrade affects active operations and later invocations.

### Why it matters

A reusable installation could avoid rebuilding the orchestrator with
each project, make it available while the workspace fails to compile and
keep the running program independent of changes to the build directory.
Embedding already gives adopters Cargo's version selection and a way to
supply their own checks. Compare those benefits and the cost of installing
and managing additional versions from an adopter's perspective.

### What would close it

Establish which integration needs still require project Rust code and
decide which installation route to recommend. Preserve the consequences
for existing adopters, including how they could retain required checks.
Keeping the current arrangement is a possible outcome.

### Leads

- Examine Thaum's actual citation rules. Try declaring which destinations
  require a verbatim quotation and how to verify it. Coordinate with
  `issue@knowledge-architect@which-relations-should-guide-knowledge-selection`.
- Distinguish extending the checker from using the documentation model
  in a project's own Rust tools. The latter can remain useful independently.
- Compare version selection with the existing risk of drifting pins in
  `issue@knowledge-architect@nothing-compares-the-pins-of-the-checker-and-its-two-libraries`.
  Check which build concerns from
  `issue@knowledge-architect@a-cargo-run-rebuilds-or-replaces-a-binary-by-the-system`
  still apply to supported uses.
