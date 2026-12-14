---
kind: todo
---
# The workspace at opt-level 1 measured the shorter development iteration at the release of 0.12.0

## Summary

The re-check that `skill@klarch-release@release-branch` runs at each release found the iteration of
`design@knowledge-architect@dev-deps-opt-level` shorter with the workspace's own crates at
opt-level 1 than with the profile as it stands, which reopens
`rejected@knowledge-architect@dev-profile-opt-level` under `skill@knowledge-architect-design`. The
owner chose to release 0.12.0 with the profile unchanged and to take the discussion after the
release, on a branch of its own.

## Details

### What

Measured on the owner's machine, in a pool slot at the release branch's first commit, sccache off
(`CARGO_BUILD_RUSTC_WRAPPER=`), one `CARGO_TARGET_DIR` per configuration, by the head's iteration: a
`std::hint::black_box(<n>);` added inside fn `reference` of `path@model@src/resolver.rs`, then
`cargo test --workspace --no-run`, then `cargo test --workspace --no-fail-fast`. The workspace at 1
is `CARGO_PROFILE_DEV_OPT_LEVEL=1` in the environment.

| configuration | clean build | build after the edit | suite | iteration |
| --- | --- | --- | --- | --- |
| profile as it stands, first run | 11.36 s | 1.75 s | 33.93 s | 35.68 s |
| workspace at 1, first run | 19.92 s | 4.12 s | 30.81 s | 34.93 s |
| profile as it stands, 3 repetitions interleaved | | 1.80 to 1.90 s | 31.56 to 31.73 s | mean 33.48 s |
| workspace at 1, 3 repetitions interleaved | | 3.93 to 3.99 s | 25.80 to 26.32 s | mean 30.02 s |

The build after an edit is longer at 1, by about 2 s, and the suite shorter, by about 5.5 s, so
the iteration is shorter at 1. Not measured: the CI ground of the `rejected` entry, the test build
of every CI run with the workspace's crates at 1.

### Why it matters

The `rejected` entry's local ground no longer holds on this machine: the owner observed that the
suite has grown enough for the workspace at 1 to give the shorter iteration. Until the discussion
runs, every development iteration here, and in a project that follows the workspace the setup skill
shows, keeps the longer configuration. The profile is a development setting: it changes no
published crate's code.

### What would close it

The discussion under `skill@knowledge-architect-design` on
`design@knowledge-architect@dev-deps-opt-level` and `rejected@knowledge-architect@dev-profile-opt-level`,
with the CI ground measured: the head kept with an argument that defeats the measurement, or the
profile moved to the workspace at 1, the head and the `rejected` entry rewritten, and the setup
skill's workspace changed if the decision reaches it.
