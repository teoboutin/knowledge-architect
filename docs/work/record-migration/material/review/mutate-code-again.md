# Second look: commit 3c748413c (binary built in slot 3 at c768346f1, which contains it)

Asked: replay findings 1 to 5, then try to break the write mark, the 1 s and 10 s limits, a stalled reader and the no-test rule.

## Replay
| Earlier finding | Result |
| --- | --- |
| 1 printed reverse silently does nothing | Repaired for a --patch from `git diff --relative`, also with a space in the path (n1) |
| 2 failed restoring write | Repaired: file cut to 1000 bytes by a size limit, `restore` gave back the whole file (d1) |
| 3 background process that keeps printing | Repaired: the run ended in 1.0 s (t1) |
| 4 memory, stalled reader | Memory 12 MB against 5.1 GB. SIGTERM while the command runs restores at once. One window remains, below |
| 5 `cargo test -q` with an own harness | Repaired for a package without unit tests. A nearby case remains, below |

## Remaining
### A. Defect: a stalled reader can still hold the mutant in place, and SIGTERM does not help (t1)
The tool itself prints between writing the mutant and starting the next command: "mutation applied" (run.rs), "build probe:", "running:". If an earlier command
filled the pipe, that `say!` blocks. Baseline prints 100 kB, the reader stalls: after 13 s FIVE is in the file; 4 s after SIGTERM it still is. It came
back only when the reader ended. The build probe over the mutant opens the same window; its result is in the hand-back. The design's
"Nobody who reads the output can hold the mutant in place" and "the part that restores never waits for a reader" are false there.

### B. Defect: `cargo test -q <name>` is still refused when an own harness ran and unit tests were filtered out (c2)
One unit test `other`, one `harness = false` test. `cargo test -q --tests sums`: "the command runs no test". Without -q it is caught.
README says the tool "refuses only if tests exist and the name left them all out"; the own harness was run. Rare, and dropping -q avoids it.

### C. Defect, loud: the printed reverse fails where the project directory and a directory in it share a name (n1/pkg)
Project pkg/ with pkg/pkg/m.py, a usual Python layout: "error: pkg/m.py: No such file or directory", exit 1, for --patch and --replace.
Git guesses how many leading directories to strip. `git apply -R -p1` worked in the same trial. The mutant and the record stay, so nothing is lost.

## The mark
I found no way to make `restore` overwrite text somebody added: the file must be a first part of the original or the mutant, byte for byte.
The one edit it undoes: a restore refused at opening (command made the file read-only) leaves the mark, the user deletes the end of the file, `restore` writes
the original back. Only that deletion is lost. Acceptable in my view.

## Limits
Eight runs with a slow reader (about 5 s of draining) kept the last line. The mutate tests pass (13, 32, 55). Linux only.

## Additions
- A, build probe: reproduced. 3 s after SIGTERM the file still held FIVE.
- D, risk: output given up after ten seconds is not mentioned in the verdict. A command printed 100 kB, then "test result: FAILED. 1 passed; 1 failed;", and exited 0,
  with a reader stalled for 13 s. The verdict was "SURVIVED, the command succeeded. Last line: aaaa...". `cut_short` is known at that point and only suppresses the no-test refusal.
