---
kind: observation
---
# The Windows job spends most of its time in two test programs

The gates took about ten minutes there against four on Linux. In November 2026 the owner said that this slowed merges a little. Since then a merge does not wait for
Windows, per `design@knowledge-architect@blocking-jobs`. A release does.

## Measurements

Over 18 runs of CI from 25 November to 1 December 2026, the median job took 10.2 minutes on Windows, 7.4 on macOS and 3.9 on Linux.
Two of the test programs account for much of it. These are the ranges of runs 46714859812 and 46727147769.

| Program | Windows | Linux | Where the time goes |
| --- | --- | --- | --- |
| `path@testing@tests/scaffold.rs` | 64 to 121 s | 39 to 59 s | Built a new project in release from nothing, then still optimised |
| `path@testing@tests/binary.rs` | 117 to 173 s | 13 to 36 s | Starts `klarch` many times |

`gh run view <run id> --log` prints a "finished in" line for each program.

Since 24 December 2026 `scaffold.rs` builds that project without optimisation. On a Linux workstation this more than halved its time, per
`design@testing@new-project-built-by-a-test`. Windows has not been measured since.

The optimisation level of the development profile does not help. It cannot reach the first, and changed the second on Linux alone.

## Leads

- Run `scaffold.rs` at a release only, as the owner proposed. Its comment holds the limit they accepted, 60 seconds on their workstation.
- Start fewer processes in `binary.rs`. See `issue@testing@a-test-of-what-klarch-does-runs-the-built-binary`.
