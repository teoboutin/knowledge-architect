---
kind: question
---
# Nothing compares a project's pins of the checker, the gates library and the mutation library, and whether a drift between them fails loudly is not established

This observation concerns the former installed suite. Recheck it against current guidance
and its implementation. Historical identifiers below, including in quotations,
use slashes between their parts.

A target project's maintenance crate pins three crates of this workspace exactly: the checker,
`knowledge-architect-gates` and `knowledge-architect-mutate`. The checker's version is compared with
the manifest's pin; the two libraries' versions are compared with nothing. Whether a project whose
three pins drift apart meets a failure, a compile error or a refused command, or runs silently with
a gates library or a mutation library of another version than its installed skills describe, is
not established.

## Context

- **What states the lockstep for the project.** skill / knowledge-architect-setup / moving-the-pin,
  step 1, says that the three versions in the maintenance crate's `Cargo.toml` "move together", with
  `[project] checker-version`, and that "Nothing compares the two libraries' versions, so they are
  edited in the same change". The scaffold's manifest,
  path / agent-skills / snippets/xtask-cargo.toml, pins all three at `=<version>`.
  `klarch init --rust` writes that file with the binary's own version in all three pins, per
  `design@create@rust-scaffold`; a session that copies the snippet from the setup skill fills in one
  value by hand.
- **What compares the checker's version alone.** `design@check@installed-binary-version-check`:
  every binary that dispatches a command of the checker refuses a manifest whose `checker-version`
  differs from the `check` library it links; a binary that dispatches none makes no call. The
  maintenance crate's binary dispatches the checker's commands under `cargo klarch`, so its checker
  pin is compared; its `gates` and `mutate` commands call the two libraries, whose versions nothing
  reads.
- **Measured, by reading the published sources of `knowledge-architect-gates` 0.8.0 and 0.10.0 and
  of `knowledge-architect-mutate` 0.10.0 in the local cargo registry, not by building a project:**
  - `gates` and `mutate` list `clap` as their only dependency, so Cargo resolves any version of
    either beside any version of the checker: no shared type makes a mismatch fail to resolve.
  - Both versions of `gates` export, from `lib.rs`, every item the scaffold's main,
    path / agent-skills / snippets/xtask-main.rs, uses: `project_root`, `rust_project`, `Checker`,
    `GatesArgs` and `run`, with `rust_project(checker: Checker, base: &str) -> Vec<Gate>` in both.
    0.10.0 adds `CI_VAR`.
  - Both versions run the checker as a child with the arguments `check` and `commits <range>`
    alone, so neither passes the pinned checker a flag it could refuse.
  - `rust_project`, the gate list, is byte-identical in the two versions.
  - `GatesArgs` differs only by the flag `--ci`, which 0.10.0 adds. The scaffold's CI command,
    path / agent-skills / snippets/ci.yml, passes `--locked --fail-fast --merge-ready --full --ci`;
    `--merge-ready` replaces `--require-rebased` in the version after 0.11.0, which held the latter,
    so the command parses under that version and later alone, and is refused under 0.11.0 and
    every earlier one.
- **From the version after 0.11.0, read in this repository's tree:** the gates library depends on
  the git library, pinned at the exact version as every crate of the workspace pins another, so a
  checker and a gates library of one minor whose patch versions differ fail to resolve, two exact
  versions of the git library in one compatible range; gates libraries of different minors resolve
  beside the checker, each with its own git library. Both follow from Cargo's rule that one
  compatible range of a crate resolves to one version (`not established` here by a build).
- **Tried on 24 December 2026:** Cargo resolves the checker at 0.12.0 beside `gates` at 0.10.0
  or 0.11.0. Nobody built that project.
- **Not established:** whether a maintenance crate pinning the checker at 0.10.0 and `gates` at
  0.8.0 builds and runs, which the reading above predicts it does (an assumption until built); how
  `run` behaves under each version; for every other pair of versions, which differences between
  their gate lists a project would meet, against what its installed skills, of the checker's
  version, say the gates run; and the same for `mutate`, of which only 0.10.0 is in the local
  registry.

## Why it matters

`design@knowledge-architect@version-lockstep` keeps one version so that a project writes one number
for all its tools. That rests on the three pins moving together, which only the edit of step 1 holds. A drift
that compiles and runs is silent: the project's gates or hand mutation then behave as another
version than the installed skills describe, and no check, test or refusal reports it. It bears on
`design@knowledge-architect@adopter-upgrades`, whose pin-and-move-when-it-chooses the version check
serves for the checker alone.

## Possible resolution

The experiment: in a scratch project made by `klarch init --rust`, whose three pins it writes at the
binary's version, edit the `gates` pin (then the `mutate` pin) to an older published version, and run
`cargo x gates` and `cargo x mutate`; record whether it fails to build, refuses, or runs, and what
differs from the installed text. Where a drift runs silently, a design discussion decides whether something compares the two libraries' versions
with the pin, such as the checker reading the maintenance crate's resolved versions, or the
libraries carrying the version they expect; where every drift fails loudly, the entry closes with
that measurement, and the setup skill's sentence says how the drift shows.
