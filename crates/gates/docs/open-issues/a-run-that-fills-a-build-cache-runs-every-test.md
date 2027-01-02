---
kind: opportunity
---
# A run that only fills a build cache also runs every test

`path@knowledge-architect@.github/workflows/cache.yml` runs all the gates each week so that pull requests find a cache. Only the builds
fill it. A project with a private repository would pay for the minutes of the tests as well.

The owner had the idea of an option of the library that tells each gate it runs only to fill a cache. The test gate could then build its
binaries with `cargo test --no-run`. The owner wanted to defer it "rather than drop in full", and called it "Just an idea though".

## Leads

- Here the minutes are free, and the weekly run is also our only regular test on macOS. See
  `design@knowledge-architect@blocking-jobs`. The option would serve other projects.
- The cache holds the dependencies, per `grounding@knowledge-architect@which-ci-runs-can-restore-a-build-cache`. A test that starts a build of its own might need one that
  `--no-run` does not build. Nobody has checked.
- Compare how much a pull request still has to build after each kind of run.
