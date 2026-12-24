# Reviews of the repairs before 0.13.0

Six readers examined three commits on 24 December 2026, each with one question. Two shared the code between them. The commits repaired what two earlier
readers had found and settled 19 older issues.

| Reader | What they found | What became of it |
| --- | --- | --- |
| Fitness | A project with the binary that 0.12 scaffolded does not compile once the pin moves. The note that explains the repair is in the changelog that binary would print. | The note moved to step 3. It and Setup say where to read the file without the tool. |
| Fitness | `commits` can newly fail a CI, and the entry stood under New features. The design said that `init` works in scratch, and only `--docs-only` does. Trials in one scratch directory share its repository. | Corrected and added |
| Record | Why a retired setting must stay readable was only in a comment. The grounding on shallow clones argued against the new refusal. | Both are in the record |
| Record | Five passages described the old scratch directories, variables or scaffold. | Corrected |
| Architecture | The advice on links to a working document repeated a rule the model already has. | One function |
| Architecture | `git init` in a take repeats `init_repository`. | Kept. The library's form copies sample hooks that nobody uses there. |
| Architecture | A list of commits cut short is returned as if whole, and each caller must ask. | Kept. `commits` is the only caller that does not start from a merge base. |
| Instructions | "This page adds no essential responsibility. Those in AGENTS.md apply" left out the ones in other methods. `&&` does not help after a pipe. | Reworded |
| Correctness, Git | A shallow clone can hold a whole range that `commits` refuses. | Kept, since nobody is known to meet it. The message says "may be missing". |
| Correctness, checker | Nothing would notice if `issues` padded its long columns again. | Asserted |

One reader ran a trial script with `cd $Z || exit 1` and an empty variable. It went to the owner's home and created four directories there. The reader
checked that they were its own and deleted them. Its report quotes the command with quotes, which would have failed. The transcript shows none.

Afterwards the owner agreed to the remaining exit codes (Q1539), closed the question on surveying prior art (Q1540) and proposed to remove the date
column of `issues`. Three fresh readers examined that and how the whole branch fits together.

| Reader | What they found | What became of it |
| --- | --- | --- |
| Record | Three texts on `move-commits`, and later the command's own help for `issues`, still gave the old codes. `issues --group` can no longer give 1. | Corrected |
| Record | What an adopter had built for surveys, and the owner's reason for having no procedure, left with the closed issue. | Kept in `design@methodology@learning-from-other-systems` |
| General | The upgrade note for a project's own binary fits our documented example. The one that 0.12 scaffolded has another shape. | It gets a sentence of its own |
| General | The warning about `cd` with an empty variable stood only in this file. | In the instructions of every worker |
| Correctness | `move-commits` could say "already in place" in the middle of a rebase, where the branch has not moved, and in a range with a merge. No test noticed if a refused plan exited 0. | Refused as before, and tested |
| Correctness | A group declared in register.toml without an issue gives 2 as if it did not exist. | Kept. The README says that a group exists while an issue is in it. |

A transcript reader compared all this with the owner's words. The design had said that the owner agreed to the exit code of `history reword`, and nobody had
asked them. Two statements to the owner were untrue, on what `git add -A` had staged and on the date column. They had also not heard which quick repairs
were left out. Corrected, and told to them.
