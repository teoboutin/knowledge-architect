---
kind: defect
---
# Whether a run is still going is judged wrongly outside Linux

`mutate restore` refuses while the run that holds the record is alive. It looks for the process number in the record, in `/proc` on Linux and with
`kill -0` elsewhere. A wrong "alive" blocks the recovery. A wrong "gone" lets it change the file under a run that is still going.

## What we know

| System | What happens |
| --- | --- |
| macOS | The process of another user reads as gone. Seen in our tests on GitHub's machines. |
| Windows | `kill` comes from Git for Windows, whose process numbers are probably others than those of Windows. A live run would then read as gone. Not tried. |
| Linux in the sandbox of Codex | Processes from outside are invisible, so a live run would read as gone. Not tried with `mutate`. |
| Everywhere | A number that the system has given to another process since, or a process that ended and was never collected, reads as alive. A reviewer constructed the first by editing the record. |

No live run was ever misjudged in use. When the recovery is blocked wrongly, the original can still be copied from the record.

Two tests are left out on Windows for this, `a_record_a_live_process_claimed_reads_as_owned_by_a_live_run` in
`path@mutate@tests/harness.rs` and `restore_refuses_while_the_owning_run_is_alive` in `path@mutate@tests/modes.rs`.

## Lead

Hold a lock on a file of the record during the run and try it in `restore`, with `std::fs::File::try_lock`. The system frees it when the process
ends. A prototype on Linux kept it while the owner ran, and found it free after `kill -9` while a child of the
owner went on. On Windows the lock has to be released before the record can be deleted. `Record` is public, so holding a file in it changes the library.
