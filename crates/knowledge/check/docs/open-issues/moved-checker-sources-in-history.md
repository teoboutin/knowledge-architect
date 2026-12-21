---
kind: defect
---
# Moving checker crates makes earlier Rust fixtures look like project records

Checking an earlier tree should still recognise the checker's own test
strings as data. After moving check, model, query and methodology under
knowledge, the checker built at their new paths read earlier test
strings as prose. It reported definitions and references that belong
to example projects.

## Context

Take the commit titled “Explain the component array format in the repair
diagnostic” immediately before the move. With the new layout in the
working tree, running the commits command for that one commit stopped
at phase three with 174 findings. The first treated a design slug in
a fixture string in crates/check/src/check/references/tests/entities.rs
as an attempted definition. Checking the same commit from a detached
worktree built at that revision passed.

## Why it matters

The branch checker uses the directories built into its binary, per
`design@check@checker-directories-are-compiled-in`. A historical
snapshot may have the very same components under different paths.
That makes an ordinary directory move interfere with the policy in
`design@check@every-commit-judged-by-the-tip-checker`.

## Possible resolution

One lead is to match linked libraries to earlier declarations through
component and package identity. Check how that would distinguish an
unrelated package and preserve coverage of ordinary source. Another
is to handle moves during branch integration. Consider how often
projects move the checker or their extension crates before adding
machinery for this case.
