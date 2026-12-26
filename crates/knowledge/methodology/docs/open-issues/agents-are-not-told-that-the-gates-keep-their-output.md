---
kind: opportunity
---
# Agents in other projects are not told that the gates keep their output

`cargo x gates` writes everything a gate printed to `target/gates/<gate>.log`. Its report shows the useful part of each failure, names the log, and ends with a line
that names what failed. The owner designed it so because agents lose output, for example by reading only the end of it. They noticed on 27 December 2026 that
agents of a project that uses knowledge-architect are probably never told, and asked for this issue.

The handbook names the command in Contribute and in the reference on tools, without a word on the logs. A new project's xtask/README.md does not explain them either.
`--help` says that full logs are kept, and not where. The README of the gates library explains all of it, but an agent has no reason to open the README of a dependency. This repository tells its own agents in
.knowledge-architect/guide.md, which other projects do not receive.

## What an agent needs to know

- The last line says whether the gates passed and what failed. Without it, the run was stopped.
- The complete output of each gate is in target/gates/.
- The next run removes these logs, so read them before you run the gates again. On 26 December 2026 a session here ran the gates again after a surprising failure, and so
  lost the only trace of it, per `issue@testing@a-test-can-run-a-file-that-is-still-held-open`. It had been told where the logs are, and the guide does not say that a run removes them.

Contribute already warns that a pipe hides the exit code, per `design@gates@a-pipe-on-the-report`.

## Leads

- Say it where agents learn to run the gates, in Contribute and in the README that `init` writes for xtask. Not every project uses our gates, so the shared text has to allow for that.
- The report could say it at the moment it matters, on the line that names the log of a failed gate. That reaches every project, whatever it documents.
- A run could keep the log of the last failure beside the new ones. Then nobody has to know. Today a log that exists is always from the latest run, per
  `design@gates@distill-over-full-logs`, so the kept one would need a place and a name that cannot be mistaken for it.
