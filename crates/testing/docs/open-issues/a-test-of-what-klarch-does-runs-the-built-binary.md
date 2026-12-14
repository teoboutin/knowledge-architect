---
kind: design
---
# A test of what `klarch` does runs the built binary, since its parsing and its rendering sit in the binary

## Summary

The tests of `path@testing@tests/binary.rs` and the other suites that call `klarch()` of
`path@testing@tests/support/mod.rs` build the real binary through a cargo they start, then start it
once per case, because argument parsing sits in the binary's `main` and the outcome is printed to
the real stdout, per `design@testing@nested-cargo-builds-the-binary`. The owner proposed the
reverse: the parsing a callable function, the run returning its outcome with no print, the binary a
thin wrapper over the two, and the tests calling them in process, with a few smoke tests of the
built binary, as a gate of `cargo x gates` or in the suite.

## Details

### What

Instances, from the CI runs of the comparison recorded in the commit "[knowledge-architect,
agent-skills] The workspace's crates stay at opt-level 0 in the dev profile, for the CI run their
optimised build lengthens": `binary.rs` took 14.0 s on Linux with the workspace's crates at
opt-level 0 and 29.2 s with them at 1, the nested build of `klarch` then compiling with
optimisation; and, in the runs `issue@knowledge-architect@the-windows-ci-job-is-spent-in-two-test-binaries-that-start-processes`
records, 117 to 173 s on Windows, mostly process starts.

The suspected mechanism: a test of what a command does can only observe it through a process,
because `Cli::parse` runs in `main` and `cli::run` renders to the real stdout and ends the process
on a closed one, so every case pays a process start and the suite pays one nested build.

`issue@knowledge-architect@a-typed-command-prints-and-exits-rather-than-returning-data` covers the
commands that still print as they work; it does not move the parsing out of `main`, nor the tests
off the binary.

### Why it matters

It strains `design@testing@nested-cargo-builds-the-binary`, whose argument rests on a run in
process not replacing the binary, and `principle@integrated-test-through-public-api`, since a test
then reads printed text where it could read a value. The cost recurs on every run of the suite, the
Windows job's included.

### What would close it

The design discussion, under `skill@knowledge-architect-design`, of where parsing and rendering sit
and what the tests call, with `design@testing@nested-cargo-builds-the-binary` and
`design@knowledge-architect@a-typed-command-returns-its-outcome` among its grounding: the shape
built and the head rewritten, or the head kept with an argument that defeats the proposal.

### Re-entry point

The design discussion that closes
`issue@knowledge-architect@a-typed-command-prints-and-exits-rather-than-returning-data`, or the
next change to how the tests run `klarch`.
