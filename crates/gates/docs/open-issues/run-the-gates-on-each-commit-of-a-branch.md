---
kind: opportunity
---
# A command could run the gates on each commit of a branch

The gates judge the tip of a branch. A commit before it that does not build is found by whoever builds it later.

In November 2026 a branch of the project thaum moved code in fifteen commits, and each was meant to build. Its author wrote a script that built and
tested every one. The script ran for hours and stopped three times on a test that fails at random. The author proposed
`cargo x gates --each <range>`.

We know of no second branch that needed it. The proposal to the owner is to wait for one.

## Leads

- A build of each commit without the tests, such as `cargo check --workspace --all-targets`, would find most broken commits. Nobody has
  measured what it costs.
- A run has to happen in a checkout of its own. The worktree pool has some.
- `cargo klarch commits` already goes through a range, and judges little more than the messages, except for the newest commit. See `design@xtask@checking-contribution-history`.
