---
kind: defect
---
# A project whose gates library is older than its checker can pass with a gate missing

xtask/Cargo.toml pins three crates of ours, the checker, `knowledge-architect-gates` and `knowledge-architect-mutate`. `klarch` compares its own version with
`checker-version`. Nothing looks at the other two.

## What happens

Tried on 24 December 2026 with projects made by `init`, the checker at 0.12.0 and one library older.

| Library | Result |
| --- | --- |
| `gates` 0.11.0 | Builds and passes |
| `gates` 0.10.0 | Builds and passes without the gate `doc`, which that version does not have. `--merge-ready` is refused as unknown, so CI fails with our example command. |
| `mutate` 0.10.0 | Builds, and `check` passes |

A local run therefore stays green while a check is absent. Nobody has reported a drift. `design@knowledge-architect@version-lockstep` rests on the
three moving together, and the setup reference asks for it.

## Leads

- `gates` and `mutate` could each compare their own version with `checker-version`, as the checker does. They read no manifest today, and
  `gates` has to run when it is broken.
- `check` could read the versions that Cargo resolved for the maintenance crate, through `cargo-reader`.
- One dependency that brings the other two would leave one pin to move.
- `issue@knowledge-architect@distribution-without-rust-extensions` could remove the problem.
