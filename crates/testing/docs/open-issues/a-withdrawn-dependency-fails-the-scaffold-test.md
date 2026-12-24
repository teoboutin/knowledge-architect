---
kind: observation
---
# A dependency withdrawn from crates.io makes a test fail on every branch

On 10 December 2026 CI began to refuse every pull request. crates.io had just yanked
`serde` 1.0.229, which our Cargo.lock named. Nothing in the refused change was wrong.

## Context

The test `a_project_written_by_init_rust_builds_and_checks` of `path@testing@tests/scaffold.rs`
writes a new project and builds it offline, without our Cargo.lock. Cargo does not choose a yanked
version for a project that has no lock, and the newer one was not on the machine. The repair was to move our
Cargo.lock to the newer `serde` (pull request 137). The message of the failure does not mention that.

Someone who ran `init` that day would have received the newer version. So the test had found no problem
of theirs. This last point is inferred, not tried.

## Why it matters

It stops every merge, and whoever meets it looks for the cause in their own change.

## Leads

- Give the project of the test our Cargo.lock.
- Say in the failure that a yanked dependency is a likely cause, and that `cargo update -p` repairs it.
