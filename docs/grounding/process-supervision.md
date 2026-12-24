# Processes on Linux: memory, termination and shared files

Learnt while supervising workers in December 2026, on one machine with 30 GB of
memory, Ubuntu and systemd 259. The worktree pool, the gates, mutation runs
and anyone who runs agents in parallel meet the same questions. Nothing here
was tried on macOS or Windows. For what a harness adds, see
`grounding-area@harnesses@agent-commands`.

## Running out of memory can end the whole terminal `subject:memory-exhaustion`

### A terminal tab is one unit for systemd

The harness, its agents and every build they start run in the scope of the
terminal. When the kernel kills one process of a scope for memory, systemd
stops all the others, because `OOMPolicy` defaults to `stop`. The main
session ends with the build that caused it.

The service `systemd-oomd` can act too. It picks a whole scope when memory
runs short and ends everything in it.

| When | What happened |
| --- | --- |
| 16 November 2026 | Builds of several agents exhausted memory. Two terminals ended, a main session among them. |
| 21 December 2026 | A worker of ours had a scope of its own. `systemd-oomd` ended it alone, by the system journal, and the session that had launched it resumed it 18 seconds later. |
| 23 December 2026 | Two `klarch` processes held 14.8 and 11.4 GB. The terminal ended, a day-old session with it. |

We reproduced it with a scope limited to 150 MB. One process exceeded the
limit and its shell and siblings were terminated too. With `-p
OOMPolicy=continue` they carried on. We tried that against the kernel alone and
expect no help from it against `systemd-oomd`.

### Give a heavy command its own scope

```sh
systemd-run --user --scope --expand-environment=no -p MemoryMax=8G -- cargo test
```

A command that exceeds the limit then dies alone. Across 76 workers that
read, reviewed and built here, the median peak was 1 GB. Three passed 4 GB
and the highest reached 6.5 GB. Inside the sandbox of Codex 0.179.0
`systemd-run --user` failed.

### Traps when using a scope

- `systemd-run` expands `$VARIABLES` in its arguments, even in single quotes,
  unless given `--expand-environment=no`.
- Stopping a scope kills everything in it, including a process saving the
  output. What was written stays.
- Write to files from inside the scope if the launcher may die. A pipe to it
  breaks.
- A scope needs the systemd user manager, reached through the session bus.

## Has the work really stopped? `subject:termination-evidence`

### Signs that can mislead

| Sign | What it can miss |
| --- | --- |
| The process exited with success | Its background children |
| Its process group is empty | A child that called `setsid` |
| The PID still exists | PIDs are reused. Compare the start time too. |
| `pgrep -af <directory>` finds nothing | A process that never names the directory |

### What answers better

```sh
find /proc -maxdepth 2 -name cwd \( -lname '<directory>' -o -lname '<directory>/*' \) 2>/dev/null
```

This lists the processes of yours working there. Run it from elsewhere, or
it finds itself. An empty answer can still be wrong.

- A process can use the directory from outside.
- An agent the harness runs is no process there. On 23 December 2026 the
  command printed nothing for a checkout where an agent of Claude Code was
  reading files. Ask the harness whether the agent has ended.
- Inside the sandbox of Codex 0.179.0, with `sandbox_mode=workspace-write`, it
  printed nothing and exited 0 while a command started outside was running
  there. Outside, it listed that command.

### Recognising a sandbox that hides processes

Linux gives its first namespaces fixed numbers. Outside a sandbox `readlink
/proc/self/ns/pid` printed `pid:[4026531836]` and `/proc/self/ns/user` printed
`user:[4026531837]`. On 24 December 2026, on Linux 7.0, the first differed inside the sandbox of
Codex 0.179.0 and under `bwrap --unshare-pid`. Under `bwrap --unshare-user`
every process was listed, and the working directory of none outside could be
read. There the second number differed and the first did not. A sandbox that restricts such reads
without a namespace of its own would not show. We have not met one.

### Descendants and locks

A systemd scope accounts for every descendant, since a process cannot leave
its control group by forking. `systemctl --user is-active <name>.scope` stays
`active` until the last one ends. It also says `inactive` for a name that never
existed, so check the spelling.

`flock FILE command` hands its lock to background children. With `-o` the lock
ends with the command.

## SQLite shared by several processes `subject:sqlite-between-processes`

### Measured with SQLite 3.46.1 on ext4 `tag:applicability`

Nothing here uses SQLite any more. These took time to establish.

- **A journal can be seen with no link.** In rollback mode SQLite deletes it at
  each commit. A process that examined it at that moment read a link count
  of zero in 4,514 of 4.9 million tries with full synchronisation. A check
  for hard links has to accept zero as a file being deleted.
- **A new database deletes an orphaned journal.** Creating a table beside a
  `-journal` or `-wal` file that had outlived its database removed it. Look for
  such files first and stop if one stands alone.
- **A read-only connection accepts `BEGIN IMMEDIATE`.** Only the write fails.

For worked code see `git show 3073f9161:crates/execution/src/database.rs`.
