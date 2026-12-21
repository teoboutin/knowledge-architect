---
kind: opportunity
---
# Deliver unusual precautions when a contributor chooses a mutation target

A contributor running a routine test has little reason to remember how to
mutate Cargo configuration. By the time the target is known, the tool
can recognise some risks before even the baseline command runs.

## Cases to distinguish

- A manifest change can leave a changed lock file after restoration.
  See `issue@mutate@a-mutation-of-a-manifest-leaves-the-lock-file-rewritten`.
  Preserve the initial state, including local edits, and compare afterwards.
- Removing a setting from .cargo/config.toml can leave it in effect in a
  nested worktree. Explain how to choose an outside directory and check
  the effective setting.
- Breaking the runner's build can obstruct recovery. Even an ordinary
  Rust file can do this. See `path@xtask@README.md` for a tested example.
  A filename alone cannot identify every dependency of the launcher.

## Lead

Consider refusing a manifest mutation before any work and explaining
how to prepare, check the results and retry with an explicit opt-in.
Compare a warning for cases where the risk depends on the environment.
Would the pause let a contributor take a useful precaution, or teach
them to add a flag by habit? Acknowledgement cannot establish safety.

If the command reaches the relevant users in time, revisit how much
detail belongs in Implementation. Keep guidance for risks the tool
cannot recognise and for people working without it.
