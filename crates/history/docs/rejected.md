# Rejected designs

The designs history did not keep, and why.

### The base always required on the command line `##base-always-required`

`live`. Every command would take its base as an argument, as `commits` takes its range, and read no
key of the manifest. It meets no criterion the manifest's key fails, and costs an argument at every
run, while the project's own files are where a tool reads what a project declares. It would change an
interface others consume, the command line and the manifest's grammar.

### `origin/HEAD` as the default base `##origin-head-as-the-default-base`

`live`. With no `--base` and no key, the run would take `origin/HEAD`. It is a guess a project cannot
correct: a clone may have no such ref, or one that names another branch than the one the project
merges into, and the range would then be wrong with no refusal. It would change an interface others
consume, what a command does with no base given.

### A rewrite applied by default, with a dry run on request `##apply-by-default`

`live`. A rewriting command would write and move the branch unless asked for a dry run. It saves one
call and loses the moment where the agent reads the plan before it acts. It would change an interface
others consume, the command line's default.

### A JSON output `##json-output`

`live`. Each command would print a JSON document beside or in place of its text. No reader asks for
one: the agent that runs a command reads its text, and the installed text instructs no agent to
read and act on any form of a command's output, so
`design@knowledge-architect@printed-output-internal-unless-named` names none.

### A backup ref dropped by age or by name whatever it holds `##a-backup-dropped-whatever-it-holds`

`live`. `backups` would drop every backup ref older than an age, or every one named, whether or not
another ref holds its commits. For a branch never pushed, or after a rewrite that changes trees, no
other ref holds the old head, so the drop loses commits no other ref holds. It would change an
interface others consume, what `--older-than` and `--drop` select.
