---
kind: opportunity
---
# Our tests take about eight times as long on Windows as on Linux

A merge does not wait for Windows, per `design@knowledge-architect@blocking-jobs`. A release does, for about 20 minutes. The likely causes are that our
tests start many short programs and write many small files. The owner wants to try both on the transcript tests as well as on those of `klarch`.

## Measurements

The same commit on GitHub's machines, on 24 December 2026, in run 51612805845 for Linux and run 51612819099 for Windows.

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

Another Windows run of the commit needed 988 s for the tests. `scaffold.rs` mostly compiles a new project and takes as long on both, so the machine is not slower in
general. That programs and small files are what is slow is deduced from this. Nobody has measured how much each costs.

The Windows job took 10.2 minutes at the median between 25 November and 1 December 2026, and 18 on this day. Two test programs accounted for much of it
then, and now the time is spread over many. The optimisation level of the development profile did not help.

The archive of a run's logs, `gh api repos/{owner}/{repo}/actions/runs/<run id>/logs`, holds a "finished in" line for each test program.

## Leads

1. Leave the directories of the tests out of the antivirus scan on GitHub's machine. It is cheap to try and shows how much of the time that explains.
2. Measure what starting programs costs and what creating files costs, since that decides which half matters more.
3. Start fewer programs, for the transcript reader as well as for `klarch`. The owner agreed to run most `klarch` tests inside the test process. See
   `issue@testing@a-test-of-what-klarch-does-runs-the-built-binary`.
4. Generate the fixtures once, enough for the whole suite. The owner proposed this. Tests that write, or need an unusual environment, would keep their own copy.
5. Use one general driver with oracles over a corpus of inputs, for the transcript reader first. The owner proposed this too. Nobody has yet looked at how
   far its tests would fit.
6. Split the Windows tests over several machines. That hides the cost and does not lower it.

## What such a driver has to keep

- **An oracle that does not come from our reader.** Comparing with saved output shows only that something changed, and an agent will tend to update the
  saved file. The generator knows which messages it wrote and who sent them. Some properties hold for every input, such as that redacted output never contains a
  private path that was planted.
- **The odd formats met in real sessions,** each with the reason it is there. A generator produces only what we thought of.
- **A failure that names its case and what it protects.**
- **A few tests that start the real `klarch`,** for its arguments, its output and its exit codes.

The owner wants to discuss the design before any test is rewritten.
