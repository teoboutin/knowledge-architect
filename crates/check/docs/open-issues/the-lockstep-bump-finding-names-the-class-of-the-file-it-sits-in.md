---
kind: defect
---
# Under the lockstep, the bump finding says "the highest class of its entries" at a file whose entries there are of a lower class

## Summary

Under the lockstep, where every changelog crate inherits its version from the workspace, the bump
check, fn `check` of `path@check@src/check/changelog/bump.rs`, judges each version over every
crate's changelog together, and places a finding at the version's heading in the first crate of
the manifest's order that holds it. Its message reads "`<version>` follows `<previous>`, and the
highest class of its entries, <class>, gives ...", where the class is the highest over every crate.
At a file whose entries under that heading are all of a lower class, the message states a class
that the file does not hold.

## Details

### What

- Reproduced by the adversarial reviewer of the review before the merge of slice 5 of the
  per-crate changelogs, on the slice's tip: a section `## 0.10.1` above `## 0.10.0` in
  crates/mutate/CHANGELOG.md holding one entry `New features, patch`, and in
  crates/git/CHANGELOG.md holding one entry `New features, minor`. `cargo klarch check` reports one
  finding, at crates/mutate/CHANGELOG.md, the heading of `0.10.1`: "`0.10.1` follows `0.10.0`, and
  the highest class of its entries, minor, gives `0.11.0`". The minor entry is git's.
- The repair line under the lockstep does say "the version its highest class over every changelog
  crate implies".
- The test `a_lockstep_finding_sits_in_the_first_crate_that_holds_the_version` gives both crates
  the same entries, so it cannot tell the two readings apart.

### Why it matters

`design@check@changelog-bump-check` judges a version by the highest class among its entries, over
every crate under the lockstep. A reader of the finding looks for the class in the file the finding
names, finds none, and may lower a class that is right or look for an error in the wrong crate.

### What would close it

Under the lockstep, the message names the class over every changelog crate and the crate whose
entry carries it, for example "the highest class of its entries over every changelog crate,
minor, in `git`", with a test whose crates hold different classes under one version.
