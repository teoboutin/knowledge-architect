---
kind: question
---
# Could a versioned installation of klarch replace embedding it for most projects?

A project currently builds its own maintenance binary to pin klarch and
register Rust extensions. The owner identifies Thaum's verbatim citation
checks as the current reason for needing extensions. Could built-in checks
and manifest customization cover that use while letting projects select
a locally installed executable independently of their own builds?

The owner would prefer to retire Rust extensions eventually if manifest
options can meet those needs. This would also let users keep the same
executable across edits to their workspace. The replacement and the
decision to retire extensions remain open.

## Context

Compare the existing Cargo integration with a version-specific installation
selected by the project. Investigate how a clean checkout, CI and an agent
in a linked worktree would obtain and verify the intended version. Include
two worktrees using different pins, a broken project build, an upgrade
and concurrent operations. An installed executable can still be replaced.
Check how an upgrade affects active operations and later invocations.

## Why it matters

A reusable installation could avoid rebuilding the tools with
each project, make it available while the workspace fails to compile and
keep the running program independent of changes to the build directory.
Embedding already gives adopters Cargo's version selection and a way to
supply their own checks. Compare those benefits and the cost of installing
and managing additional versions from an adopter's perspective.

## Possible resolution

Establish which integration needs still require project Rust code and
decide which installation route to recommend. Preserve the consequences
for existing adopters, including how they could retain required checks.
Keeping the current arrangement is a possible outcome.

## Leads

- Examine Thaum's actual citation rules. Try declaring which destinations
  require a verbatim quotation and how to verify it. Coordinate with
  `issue@knowledge@which-relations-should-guide-knowledge-selection`.
- Distinguish extending the checker from using the documentation model
  in a project's own Rust tools. The latter can remain useful independently.
- Today a project pins at least two crates of ours and has to move them together. `check` reports one left behind, per
  `design@check@library-versions-compared`.
- The first `cargo klarch check` of a new project took 68 seconds in December 2026, nearly all of it to build the tools.
- Running through Cargo has effects of its own on macOS and Windows, per
  `grounding@knowledge-architect@cargo-run-elsewhere-than-linux`.
