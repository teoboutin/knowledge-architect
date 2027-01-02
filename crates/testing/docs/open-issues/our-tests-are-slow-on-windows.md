---
kind: opportunity
---
# Our tests take several times as long on Windows as on Linux

A merge does not wait for Windows, per `design@knowledge-architect@blocking-jobs`. A release does. Our
tests start thousands of programs, nearly all of them `git`, and write many small files. Both cost much more there.

## Measurements

GitHub's Windows machines differ in speed by up to a factor of two, so compare ranges and not two runs. The time that the gate `check` takes tells
roughly how fast one is, since it mostly compiles. These are the seconds that all test programs took together, in 40 successful runs on 24 and 25 December 2026. Six
failed runs of the first day took 909 to 1303 s.

| Time of the gate `check` | At first | Git without flushes | Fewer starts of `git` and fewer flushes of our own too |
| --- | --- | --- | --- |
| Under 65 s | 843 and 849 | 532 to 693 | 469 and 492 |
| 65 to 110 s | 1061 to 1187 | 626 to 1115 | 484 to 794 |

- **Flushes by Git.** Git for Windows writes each object to the disk at once, by a default of its own. The workflow now switches that off.
- **Starts of `git`, and our own flushes.** `path@cli@tests/init.rs` went from about 105 s to 30 s on the faster machines, the largest gain. Both changes
  below came with the same run, so we cannot say how much each of them gave. What one start costs there has not been measured.

The next table compares the machines before any of this, at one commit, in run 51612805845 for Linux and run 51612819099 for Windows.

| | Linux | Windows |
| --- | --- | --- |
| Compiling the tests | 30 s | 68 s |
| Running the tests | 112 s | 849 s |
| The whole step of the gates | 3 min 20 s | 17 min 10 s |
| `path@testing@tests/transcript.rs` | 3 s | 98 s |
| `path@testing@tests/binary.rs` | 6 s | 90 s |
| `path@testing@tests/check_outcome.rs` | 10 s | 129 s |
| `path@cli@tests/init.rs` | 11 s | 113 s |
| `path@testing@tests/scaffold.rs` | 27 s | 24 s |

The slowest on a fast machine are now `check_outcome.rs` with about 70 s, the tests of `worktree-pool` with 60 s and `transcript.rs` with 40 to 56 s.

On Linux, the four slow programs started `git` about 27,000 times, against 962 starts of `klarch`. About 16,500 of them were `git check-ignore`,
often for a single path, so we now ask about all paths at once.
The starts of `git` on Linux, on 25 December 2026, before that change, after it, and once `git rev-parse` also gave in one start the paths of a repository that we had asked for one by one:

| | Before | Ignored paths at once | Repository paths at once |
| --- | --- | --- | --- |
| `klarch init --docs-only` in an existing repository | 191 | 27 | 27 |
| `klarch init --docs-only` that creates the repository | 85 | 17 | 17 |
| `klarch check` of the new project | 12 | 7 | 6 |
| `path@cli@tests/init.rs` | 13,314 | 2,881 | 2,822 |
| `path@cli@tests/setup.rs`, with one more test after | 2,296 | 751 | 685 |
| `path@testing@tests/check_outcome.rs` | 8,588 | 5,938 | 5,733 |
| `path@testing@tests/binary.rs` | 2,879 | 2,284 | 1,999 |
| `path@testing@tests/transcript.rs` | 2,213 | 2,213 | 1,299 |
| The tests of `worktree-pool` | not counted | 13,792 | 9,712 |

Build the tests first, then run `strace -ff -e trace=execve -o <dir>/x <command>`. Over all files in `<dir>`, count the lines `execve("…/git"` that end in `= 0`,
since a failed lookup in `PATH` has a line too. `-ff` writes a file for each process. With `-f` alone, `strace` cuts lines in two when programs run at once, and we
missed more than half of the starts that way.

`init` and `setup` also flushed each file of the handbook to disk. They now flush only what could hold the project's text, per `design@cli@adoption-keeps-what-the-project-wrote`. That took
`path@cli@tests/init.rs` from 4,908 flushes to 330 and `path@cli@tests/setup.rs` from 660 to 68.

The archive of a run's logs, `gh api repos/{owner}/{repo}/actions/runs/<run id>/logs`, holds a "finished in" line for each test program.

## Leads

The virus scanner is not one of them. Its real-time protection is off on these machines, as run 51724385365 showed.

1. Put the temporary directory of the tests on the disk of the checkout, by setting `TEMP` and `TMP` to `runner.temp`. Eight slow programs, run in turn on both disks of one machine,
   took 388 and 382 s on C: and 346 and 326 s on D:, in run 51724385365. We left it out. The present directory has a shortened name in its path, `RUNNER~1`, and
   lies on another disk than the checkout. The tests cover both by accident, and nothing else does.
2. Start fewer programs, for the transcript reader as well as for `klarch`, as the owner asked. Since the count above, most tests in `transcript.rs` run inside the
   test process, so count again first. At that count, 683 of the 1,299 starts of `git` in `transcript.rs` are
   `git rev-parse`, since nearly every run of `klarch` there listed the worktrees and checked the main one. Running `klarch` inside the test process removes few starts by itself, since `check_outcome.rs` does so already and is among the slowest. See `issue@testing@run-most-klarch-tests-in-process`.
3. The owner suggests to "consider generating all file fixtures at once that provide enough to cover the whole suite, or something like that". Tests that write, or
   need an unusual environment, would keep their own copy.
4. They believe the transcript tests can be simplified, and that this "can make use of a generalized driver with oracles over a corpus of inputs". Nobody has yet looked
   at how far these tests would fit.
5. Split the Windows tests over several machines. That hides the cost and does not lower it.

## What we think such a driver has to keep

- **An oracle that does not come from our reader.** Comparing with saved output shows only that something changed, and an agent will tend to update the
  saved file. The generator knows which messages it wrote and who sent them. Some properties hold for every input, such as that redacted output never contains a
  private path that was planted.
- **The odd formats met in real sessions,** each with the reason it is there. A generator produces only what we thought of.
- **A failure that names its case and what it protects.**
- **A few tests that start the real `klarch`,** for its arguments, its output and its exit codes.

We proposed to discuss the design with the owner before rewriting any test.
