---
kind: todo
---
# The Windows CI job takes about ten minutes, most of it in two test binaries, one of which no profile setting reaches

## Summary

The gates take about ten minutes on Windows in CI, against about four on Linux. Most of the test
run's time is in `path@testing@tests/scaffold.rs`, which the dev profile does not reach, and in
`path@testing@tests/binary.rs`, which starts the `klarch` binary many times. The owner reported that
the length of the Windows job, with the wait for a macOS runner, slowed the merges a little. Nothing
schedules work that would shorten it.

## Details

### What

**The job's length.** Over the 18 runs of `path@knowledge-architect@.github/workflows/ci.yml` that
ran Linux, Windows and macOS, 2026-11-25 to 2026-12-01, the Windows job took a median of 10.2
minutes (6.0 to 13.3, 17 successful jobs), macOS 7.4 (2.8 to 9.3) and Linux 3.9 (2.7 to 5.2), each
from the job's start to its end. Command that re-takes the job times of a run:
`gh api 'repos/{owner}/{repo}/actions/runs/<run id>/jobs' --jq '.jobs[] | [.name, .started_at, .completed_at] | @tsv'`.

**Where the time goes**, in the two runs that measured the dev profile's opt-level, each running
`cargo --locked x gates --locked --full --ci` on the three systems; per test binary, libtest's
"finished in" time:

- run 46714859812, one sample per cell: on Windows, the test gate took 479 s cold and 427 s warm
  with the profile then on main, of which the build of the tests took 66 s and 51 s; the rest is the
  test run. `scaffold.rs` took 68 to 103 s across the Windows jobs.
- run 46727147769, one cold sample and three warm ones per cell, with the profile then on main and
  with the dependencies at opt-level 1: on Windows, `scaffold.rs` took 63.5 to 120.9 s and `binary.rs`
  117.0 to 173.0 s over the eight Windows samples; the test run took 270 to 461 s, and the job 394 to
  649 s. On Linux, `scaffold.rs` took 38.6 to 59.1 s and `binary.rs` 13.4 to 36.4 s.

The job logs of both runs hold the timings: `gh run view <run id> --log` prints each binary's
"finished in" line, and the `##[group]` lines bound each gate.

**What reaches each binary.**

- `scaffold.rs`'s test `a_project_written_by_init_rust_builds_and_checks` removes every `CARGO_*`
  variable but `CARGO_HOME`, and builds `cargo x` and `cargo klarch` in release in a target directory
  of its own, so no dev-profile setting changes its time. Its comment states a cap: "It runs in the
  default suite while it takes at most 60 seconds on the owner's workstation, a threshold the owner
  accepted; past it, it is marked ignored and where it runs goes to the owner." On the Windows
  runners it takes up to about twice that; the cap is stated for the owner's workstation, not for
  CI.
- `binary.rs` runs the `klarch` binary that `klarch()` of `path@testing@tests/support/mod.rs`
  builds with the dev profile, so the profile does reach it: with the dependencies at opt-level 1,
  its Linux time fell from 23.3 to 36.4 s to 13.4 to 21.6 s in run 46727147769. On Windows the
  difference stayed inside the spread between samples. Its time there is mostly process starts.

**Ruled out:** the dev profile's opt-level as the lever for Windows, by the two runs above; the
measurement and the decision are in the message of the commit on main "[agent-skills, cli, create,
knowledge-architect] The dev profile builds the dependencies at opt-level 1, here and in the
workspace the setup guidance shows".

A merge does not wait for the Windows job, per `design@knowledge-architect@blocking-jobs`; a release
does, per `design@knowledge-architect@release-platform-check`, and every pull request still runs it.

**Leads, not measured.** `scaffold.rs` builds into a fresh target directory, a
`tempfile::TempDir` under `CARGO_TARGET_TMPDIR` removed when the test ends, so each run compiles the
scaffolded workspace and its dependencies in release from nothing: a target directory kept between
runs would make every run after the first an incremental build, at the cost of no longer showing a
build from nothing, and would gain nothing in CI unless a cache held it. The owner proposed running
`scaffold.rs` at a release alone. For `binary.rs`, the process starts are
`issue@testing@a-test-of-what-klarch-does-runs-the-built-binary`.

### Why it matters

Every pull request runs the Windows job, and a release waits for it before the owner's approval.
The owner reported, during the design discussion of `design@knowledge-architect@blocking-jobs`, that
the length of the Windows job, while it blocked the merges, slowed them a little. `design@knowledge-architect@platforms-served` keeps Windows among the
systems the gates run on, so the cost recurs on every run.

### What would close it

A change that shortens the Windows job's test run, measured on the runners against the figures
above with the same commands, such as fewer process starts in `binary.rs`, or `scaffold.rs` run
where its cost is paid once; or a decision that the length is accepted, recorded with its
argument.
