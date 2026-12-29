---
kind: opportunity
---
# Agents in other projects are not told that the gates keep their output

`cargo x gates` writes everything a gate printed to `target/gates/<gate>.log`. Its report shows the useful part of each failure, names the log, and ends with a line
that names what failed. The owner designed it so because agents lose output, for example by reading only the end of it. They noticed on 27 December 2026 that
agents of a project that uses knowledge-architect are probably never told, and asked for this issue.

The handbook names the command in Contribute and in the reference on tools. Contribute says where the output of a failed gate stays, for a check that fails and then passes, and nothing on the other logs or the last line. A new project's xtask/README.md does not explain them either.
`--help` says that full logs are kept, and not where. The README of the gates library explains all of it, but an agent has no reason to open the README of a dependency. This repository tells its own agents in
.knowledge-architect/guide.md, which other projects do not receive.

## What an agent needs to know

- The last line says whether the gates passed and what failed. Without it, the run was stopped.
- The complete output of each gate is in target/gates/.
- The next run removes these logs. What failed gates printed stays in target/gates/failed/, for the last five failures of each gate. We added this after a session here ran the gates again
  after a surprising failure on 26 December 2026, and so lost the only trace of it, per `issue@testing@a-test-can-run-a-file-that-is-still-held-open`.
  It had been told where the logs are.

Contribute already warns that a pipe hides the exit code, per `design@gates@a-pipe-on-the-report`.

## Leads

- Say it where agents learn to run the gates, in Contribute and in the README that `init` writes for xtask. Not every project uses our gates, so the shared text has to allow for that.
- The report already names the kept file, on the line of a failed gate and above what it shows of it, per `design@gates@distill-over-full-logs`. Whoever reads only the last line of the
  report sees neither. The last line could name the directory when something failed.
