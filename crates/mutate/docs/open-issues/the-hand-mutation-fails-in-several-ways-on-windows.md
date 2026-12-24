---
kind: defect
---
# `mutate` can refuse or misread a mutation on Windows

Nobody has developed with it there. The line endings and one printed path were observed. The rest was read in the code or in documentation.
`design@knowledge-architect@platforms-served` covers projects developed on Windows, and the owner left development there for later.

| What | Effect |
| --- | --- |
| A file with Windows line endings, which Git writes by default | A `--replace` over several lines, or a patch, written with Unix endings is refused. Seen on Linux with such a file. |
| `/src/f.rs` without a drive as `--file` | It is not recognised as an absolute path. |
| `.GIT/HEAD`, on a disk that ignores case. macOS too. | The refusal of files inside Git's directory misses it. |
| `cargo.cmd` or `bash` as the command | Windows does not find a `.cmd` by its bare name, and finds the `bash` of WSL before that of Git |
| The printed command that reverses a mutation | Its path mixes `\` and `/`, which a Unix shell misreads. Seen on GitHub's machine. |
| `--with '/ 2'` in Git Bash | The shell may rewrite it into a path before we see it |
| A process that the command leaves in the background | It inherits our own output too. The run ends in time, and a program that reads our output through a pipe waits until that process ends. Deduced from a test on GitHub's machine that took longer than 15 seconds. |
| Ctrl-C | The run should restore the file and end, as on Linux. Compiled for Windows and never tried. |

## Tests

Most tests in `path@mutate@tests/modes.rs` start `sh` and other Unix programs, which Git for Windows provides on GitHub's machine. These do not run there:

- `a_run_killed_while_planning_its_patch_leaves_its_scratch_in_the_claim_alone`, where a shell script stands for Git
- `the_restore_writes_through_no_symlink_the_command_left`, since `ln -s` copies the file there
- those in its module `unix`, on signals and on a script that stands for Cargo

How a live run is recognised is in `issue@mutate@a-run-s-liveness-is-read-wrongly-outside-linux`.
