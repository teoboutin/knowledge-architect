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

One reader ran a trial script with an empty variable in `cd "$Z"`. It created four directories in the owner's home. The reader checked that they were its own and deleted
them. `cd` with an empty argument succeeds, so `|| exit 1` does not catch this.

Afterwards the owner agreed to the remaining exit codes (Q1539), closed the question on surveying prior art (Q1540) and proposed to remove the date
column of `issues`. A general reader looks at the whole result.
