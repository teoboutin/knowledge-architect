---
kind: observation
---
# High memory use during investigation of a long session

During a review of implementation gaps the kernel killed a klarch
process using about 6.6 GiB of anonymous resident memory. The worker's
recent commands included transcript listing. The system was also under
pressure from other work, including large project files on tmpfs.
We have yet to establish which invocation held that memory or how
much of it any particular transcript accounted for.

On 23 December 2026 a reviewer measured 12.9 GB of resident memory for one
`transcript list --json` on this project, over about 4,000 files. The
reader keeps every parsed line of every file until the command ends, and
listing needs only what it extracts from them. Under a limit of 12 GB the
command reported "unavailable history" for Claude Code and exited 0, so a
script could take the remaining Codex sessions for the whole answer. The
methods now send every session to this command.

## Leads

Try building the sessions of one file and dropping its parsed lines before
reading the next. Links between files, such as a fork, need only what was
extracted. Decide what the exit code should say when a store is unavailable.

Trace whether listing sessions retains full conversations or parsed
tool results when it only needs metadata. Measure peak usage under
a memory limit with synthetic long sessions, varying the largest
event and total size separately. Keep the fixtures on disk.
