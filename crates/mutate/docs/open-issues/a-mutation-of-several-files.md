---
kind: todo
---
# A mutation spanning several files cannot be applied in one run

## Summary

A wrong implementation can span several files, such as a trait's declaration and its implementation
in two modules. The crate applies a mutation to the one file `--file` names, and refuses a `--patch`
that names any other file, per `design@mutate@one-file-per-run`, which states that limit as the
current state of the tool and not as its scope.

## Details

### What

`run` takes one `--file`; its record holds one pre-image, one mutant and one patch; `restore`
compares and writes back one file. A wrong implementation across two files can be checked today
only by mutating one of them, which may not build, or not at all.

A case met: in the branch that made `path@knowledge-architect@.github/workflows/platforms.yml` pass
no `--require-rebased`, a first version of the test `platforms_runs_the_gates_on_windows_and_macos`
of `path@xtask@tests/workflows.rs` compared the workflow whole with an expected text, then asserted
that the workflow's `flags:` line held no `--require-rebased`. A change to the workflow alone fails
the whole-file comparison first, so only a change to the workflow and to the test's expected text
together reached the assertion: two files. The session recorded the assertion as not shown to
discriminate. The branch's adversarial reviewer reached it with one run on the test file whose
command applied the workflow's patch and reverted it itself, outside the tool's record. A run
cannot be nested to hold the second file: a `cargo x mutate run` started as the command of another
exits with `cannot claim the mutation record at <git dir>/knowledge-architect-mutate: File exists
(os error 17)`, reproduced in that branch with

```sh
cargo x mutate run --file .github/workflows/platforms.yml --replace 'name: platforms' \
  --with 'name: platformz' --no-baseline -- \
  cargo x mutate run --file .github/workflows/ci.yml --replace 'name: ci' --with 'name: cj' \
  --no-baseline -- true
```

Two more cases, from the retrospective files received at the intake of seventy-nine files, both in
projects that use the workflow:

- a recorded mutation of a limit a dependency imposes would span a manifest's feature and the call
  that relies on it, two files, so it could not be run; the session recorded why the claim is not
  shown to discriminate, as the development skill allows (the answer on rules too strict of
  2026-12-01-ventus-protocol-slice-1-klarch-workflow, checker 0.10.0);
- a repair agent found that `run` requires `--file` even with `--patch`, so a patch that touches
  another file, or several, still names one; the file proposes `--file` optional with `--patch` (C3
  of 2026-11-27-thaum-cost-parts-klarch-workflow, checker 0.10.0). A `--patch` naming several files
  is one shape of the closing below.

### Why it matters

A crate that applies a mutation of several files, over one limited to one file, which no goal
ranks, is the owner's ranking, per `design@mutate@one-file-per-run`. Until this is built, a claim whose wrong implementation spans
files has no mutation check by the tool, and a session falls back to a hand procedure, which
`design@mutate@one-command-owns-the-interval` argues against.

### What would close it

A run that takes several files, or a `--patch` naming several, records the pre-image and the
mutant of each before touching any, restores each by comparison, and is tested by a mutation of
several files applied and restored; `design@mutate@one-file-per-run` is then rewritten.
