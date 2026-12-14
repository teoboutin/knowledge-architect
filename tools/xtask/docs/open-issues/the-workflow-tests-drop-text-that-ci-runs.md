---
kind: defect
---
# The workflow tests compare a workflow without text that CI still runs

## Summary

The whole-file tests of `path@xtask@tests/workflows.rs` compare each workflow through the function
`lines`, which cuts every line at ` #` and trims trailing whitespace with `trim_end`. Inside a
`run: |` block YAML keeps ` #` as text, and bash reads it as a comment only at the start of a word,
and YAML keeps a trailing no-break space that `trim_end` removes. So a change of what a step runs
can pass every test. The function `jobs` also reads a quoted job key without decoding its escapes.

## Details

### What

Reproduced by the adversarial review of the branch that adds `cache.yml`, in a pool slot at that
branch's head, each with `cargo x mutate run --build "cargo test -p xtask --test workflows --no-run"
-- cargo test -p xtask --test workflows`, every test passing on the mutant (`SURVIVED`):

- `path@knowledge-architect@.github/workflows/release.yml`, job `verify`, step "the tag is the version of every published
  crate", the line `v=$(cargo metadata --no-deps --format-version 1 --locked \` given, after its
  `\`, the text ` #x 2>/dev/null; printf '{"packages":[{"name":"%s","version":"%s"}]}' "$c" "${GITHUB_REF_NAME#v}" \`.
  `lines` cuts it at ` #`; bash reads `\ #x` as an escaped space and a word, so `cargo metadata`
  fails silently and `printf` supplies the tag's version. The step's script, taken from the file
  with PyYAML and run with `GITHUB_REF_NAME=v99.0.0`, exits 1 on the original and 0 on the mutant,
  under `bash -e` and `bash -e -o pipefail`. A tag whose crates carry another version then reaches
  the owner's approval.
- `path@knowledge-architect@.github/workflows/ci.yml`, step `gates`: a U+00A0 added after `--ci`. `trim_end` removes it;
  PyYAML keeps it in the value, and `cargo x gates --ci<U+00A0>` exits 2 with
  "unexpected argument". That GitHub's parser keeps it too is an assumption, not checked.
- A new file `extra.yml` in the workflows directory, started by `pull_request`, whose job key is
  `"\x63heck":`, which PyYAML reads as `check`: `no_workflow_but_ci_names_a_job_check` passes; with
  the key written `check:` it fails. Applied by hand, since `cargo x mutate` refuses a file that
  does not exist.

Ruled out by the same review: ` #` in a plain or flow scalar, which YAML reads as a comment as the
test does; a comment line or a blank line inside a `run: |` block, which bash reads as a comment.

### Why it matters

The tests are the guard of `design@knowledge-architect@release-platform-check`,
`design@knowledge-architect@one-required-context` and the commands of
`design@xtask@ci-differs-by-flags`: their doc comments claim the whole file is compared, and a change
that disables the release's version check passes them.

### What would close it

`lines` keeps every line of a block scalar whole and trims ASCII whitespace alone, and `jobs`
decodes a quoted key or refuses an escape in it; each of the three mutations above caught, the
third by a test that writes its file in a scratch directory.
