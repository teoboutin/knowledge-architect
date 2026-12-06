# Rejected designs

The designs the command line did not keep, and why.

### The binary named knowledge-architect, after its package `##binary-named-after-package`

`live`. The binary's name is the default of the declared command, which a project types at every
run, and the owner wanted it short to type. Renaming the binary is a change to the command-line
surface every installing project scripts against, so the alternative will be raised again whenever
the name is questioned.

### Each domain crate parsing its own commands, flattened by this crate `##each-crate-parses-its-commands`

`live`. Each crate would derive clap's types for what it provides, so clap's major version would be part of each one's
interface, the decisions about the whole interface would be restated in each, and a frontend of this project that is no
command line, should one be written, would meet a clap struct. It would change an interface others consume. It stays the shape of `gates` and `mutate`, whose
commands no shared crate sits above.

### `Manifest::find` and `cli::locate` changed to answer the typed error `##locate-answers-the-typed-error`

`live`. Every extension binary writes `cli::locate().and_then(...)` with a closure that answers a `String` error, so
changing the two functions' error type breaks its build, while typed forms added beside them cost two functions and
break nothing. It would change an interface others consume.

### Each binary calling the history crate where no manifest is found `##each-binary-calls-the-history-crate`

`live`. Each binary, the setup skill's maintenance crate among them, would depend on the history crate and repeat the
build-origin refusal before calling it, so a project's maintenance crate would gain a dependency and the refusal three
copies. It would change an interface others consume: the dependencies of the snippet the setup skill ships.

