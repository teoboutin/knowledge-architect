---
kind: opportunity
---
# Where should a contributor look for shared Git and agent behaviour?

The owner suggested two more possible component groups after nesting
the consumers of the knowledge design. Test each against a question a
contributor would struggle to place with one child.

## Context

- Git, worktree-pool and history all depend on how Git behaves. For
  example, which operations affect another checkout of the same clone?
  Separate what Git does, what the project assumes and what the wrapper
  offers callers.
- Transcript, harnesses, agents and orchestration all depend on what
  a harness can do and what evidence survives a worker invocation.
  Consider execution too. It records attempts and checkpoints and
  supervises processes on Linux. Its README says it launches no
  process, which needs reconciling with the launch in
  `path@execution@src/supervision.rs`.

## Why it matters

As described in `design@knowledge@project-map`, a shared home can lead a
contributor to constraints outside the component they came to change.
A grouping based only on tools in common could send them through
unrelated material.

## Possible resolution

Try following one question across each proposed group. Identify the
shared explanation that would belong with a parent and what remains
local. Consider whether existing design already gives readers a good
route before moving directories. Retain the distinction between the
Git wrapper crate and any shared design above it.
