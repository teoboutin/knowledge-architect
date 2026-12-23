---
kind: observation
---
# A run that only fills a build cache runs the whole gates, tests included

A project that refills its CI build cache on a schedule, as this repository's `cache.yml` does,
runs `cargo x gates` whole, the test run included, though only the builds fill the cache. In this
repository the runner time is free, the repository being public; a project whose CI is private pays
every minute of that test run. The owner proposed a flag of the gates library that tells each gate
it runs only to fill a cache, each gate deciding what it skips.

## Context

`path@knowledge-architect@.github/workflows/cache.yml` calls `gates.yml`, whose one step runs
`cargo --locked x gates --locked --fail-fast --full --ci`, per
`design@knowledge-architect@weekly-cache-fill-on-main`. The cache that `Swatinem/rust-cache` saves
holds `~/.cargo` and the dependencies' build artifacts alone, per
`grounding@knowledge-architect@cache-reuse`, so of a gates run only its builds
fill it: the build of `cargo x` itself, clippy, clippy for the Windows target, the documentation
build and the build of the tests. The test run fills nothing more, unless a build a test starts
compiles a dependency the build of the tests does not, which is not established below; it is the
larger part of a job on Windows, per `issue@knowledge-architect@the-windows-ci-job-is-spent-in-two-test-binaries-that-start-processes`.

The shape the owner proposed: a flag, such as `--cache`, that the library passes to each gate, and
each gate decides what it skips under it: the test gate builds the test binaries,
`cargo test --no-run`, and the binary its tests build, without running them. A part of the
dependency build that only the test run reaches, such as a build a test starts, would be missed
unless its gate builds it under the flag; a cache missing it is still correct, and a later run
builds the rest. Whether this repository's test run reaches any dependency artifact the test build
does not is not established.

In this repository the test run now has a purpose of its own. No pull request runs
macOS, so the weekly run is the only routine test there, per
`design@knowledge-architect@other-systems-on-each-pull-request`. A flag that skips the tests
would suit other projects, or our Linux and Windows jobs.

## Why it matters

The gates library is published, `design@gates@the-library-owns-the-flags`, and its consumers run
their own CI. A consumer whose CI is private pays the runner time of the test run each time it
refills its cache, which a build-only run would save; this repository pays nothing, and so runs the
whole gates. `design@knowledge-architect@shared-product-scope` reserves the take-in of a generic tool
to the owner.

## Possible resolution

The flag built in the gates library, each gate's behaviour under it tested, and a cache filled by a
run under it measured against one filled by a whole run: a pull request's run after either compiles
the same dependencies. Or a decision that the whole run is enough for every consumer.
