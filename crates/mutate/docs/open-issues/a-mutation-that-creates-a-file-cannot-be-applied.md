---
kind: todo
---
# A mutation that creates a file cannot be applied

## Summary

`cargo x mutate run` mutates a file that exists. A mutation whose wrong implementation is a file
added, such as a second workflow under `path@knowledge-architect@.github/workflows/` that names a job `check`, is refused
before the baseline, so a test that reads every file of a directory cannot be shown to catch a new
file there.

## Details

### What

Reproduced on 2026-12-02, in this repository, with a patch that creates
`path@elsewhere@.github/workflows/extra.yml`:

```sh
printf -- '--- /dev/null\n+++ b/.github/workflows/extra.yml\n@@ -0,0 +1,1 @@\n+name: extra\n' > m-new.diff
cargo x mutate run --file .github/workflows/extra.yml --patch m-new.diff -- true
```

It exits 2 and prints `cannot stat .github/workflows/extra.yml: No such file or directory (os error
2)`. `--replace` on the same absent file prints the same refusal. The refusal comes from the
function of `path@mutate@src/harness.rs` that reads the target's metadata before the run records its
pre-image: the record, its comparison and its restore are per existing file, per
`design@mutate@one-file-per-run`, and an absent file has no pre-image to restore.

The case met: the adversarial reviewer of the branch on CI for ready pull requests could not add a
workflow to show that `no_workflow_but_ci_names_a_job_check` of `path@xtask@tests/workflows.rs`
judges a file added later, and showed the defect it found on an existing file instead.

### Why it matters

A claim over every file of a directory, a file added later included, has no mutation check by the
tool, and a session falls back to creating and deleting the file by hand, which
`design@mutate@one-command-owns-the-interval` argues against.

### What would close it

A run that takes an absent `--file` as an empty pre-image, creates it from `--with` or from a patch
whose old side is `/dev/null`, and whose restore deletes it, refusing a target that exists then; or
the limit stated in `design@mutate@one-file-per-run`, with the reason.
