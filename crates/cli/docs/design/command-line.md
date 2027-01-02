# The command line

How a person, an agent or a script runs our commands, and what each can rely on.
`design-area@knowledge-architect@components` explains why there is one program, what a command's
function returns and what happens when nobody reads the output.
`design-area@knowledge-architect@naming-and-packaging` says what we promise.

## How does a project offer our commands in a program of its own? `subject:the-commands-are-a-library-module`

A Rust project often runs klarch as `cargo klarch`, from a maintenance program that it compiles itself. Cargo then
supplies the version the project chose. One project also has checks of its own, about quotations. It adds them
to the same program.

Rust cannot depend on a program, only on a library. So the declarations and the code that runs
them are in the library, in the module `cli`, and `klarch` is a small program around it. The instructions we
install tell agents what to type. They change only the beginning of a command, such as `cargo klarch` for `klarch`, so
every program has to offer the same commands with the same options and exit codes. See `design@check@declared-command`.

### One function decides what happens before a command

A program parses its arguments and hands the command to `Embedding::dispatch` with its extensions. That function
finds the project, refuses a wrong build or version and runs the command. The crate documentation in
`path@cli@src/lib.rs` has a complete program.

Until version 0.12 each program contained this code. `init` and later `history` need no project, so each
came with a changelog entry that asked every project to add a case. Of three projects we looked at in December 2026,
one had neither case, one had the first, and one had left the second out on purpose. We know of nobody who met a
failure. A program without the case would still compile and refuse the command. With the order in the
library, a new case reaches every program with the upgrade, and no project has to edit its own.

### Commands of the project's own

A program may have commands that we know nothing about. For those it calls `cli::locate`, then
`refuse_a_foreign_build` where the command judges the project or writes into it, and `refuse_another_version`. That is what `dispatch` does for ours. One project does
this today. Nobody has asked for a single call that does all three.

### This may serve less one day

The owner would "in the long term" prefer "getting rid of the Rust extension capability", see
`issue@knowledge-architect@distribution-without-rust-extensions`. The library would then be there only to let Cargo choose the
version. In December 2026 we saw no clearly better shape for that use.

- `relies-on` `design@check@declared-command`

## Which project does a command act on, and which commands need none? `subject:a-manifest-above-the-work-tree-is-another-repository-s`

The one whose manifest is nearest, in the working directory or above it. The files that
command then reads are those of the same checkout, so each worktree gets its own answers.

### A repository inside a project is not that project

People make a trial repository inside the project, and our own advice puts scratch directories there. Such a repository
usually has no manifest, so the search goes past it and finds the project around it. In trials,
`commits` answered `PASSED` about the newest commit of the outer project. `check --fix`, `generate`, `setup --apply` and
`new-component` wrote there. `worktree prune` deleted reports, as
`design@worktree-pool@the-pool-is-the-repository-s-own` describes.

The commands in this table now refuse and name both places. The comparison is made once, before any of them runs.

| Command | What has to match |
| --- | --- |
| `worktree` | The repository. Its slots are shared by all worktrees, and one can hold a commit from before the project had a manifest. |
| All others that need a manifest | The work tree. In that same slot, `check` would read the files of the principal checkout. |

A submodule without a manifest is refused too. For Git it is a repository of its own. If someone wants
to read the record of a project from its submodule, reconsider. A project without Git
passes, and each command says what it needs.

### `history` also works in any repository

The owner asked for it. "I'd like for it to allow running in a repository that has not adopted klarch.
There is little reason to require this for this specific command." They install `klarch` for their user account, to start new projects,
and wanted "to also be able to use the history part elsewhere through the same command".

So `history` goes on where the others refuse. With no manifest, or with that of an outer project, it takes the base from
`--base` alone and regenerates no files. The outer manifest would name a branch of another repository and a version
chosen for another record. The session that built this decided that part, after a reviewer had met it.

The work trees are compared before the manifest is read. An outer manifest that this version cannot read therefore stops
nothing here. If the manifest belongs to this repository, `history` refuses, as it does when a directory on the way
up cannot be searched. See `design@model@manifest-search-stops-where-it-cannot-look`.

### `transcript` takes what Git gives, or the current directory

On 5 December 2026 the owner said that "extending transcript to other projects would be fairly convenient too tbh". The
command needs only a directory and its worktrees, to compare them with the one that a session recorded.

| Where you are | The project |
| --- | --- |
| In a project with a manifest | That project |
| In a Git work tree without a manifest of its own | The repository, with its worktrees |
| Outside Git and without a manifest | The current directory, and what is below it |

The last row is a choice of the session that built this, and so is taking a repository inside a project for a project of its own, as `history` does.
Someone there may have wanted the sessions of the outer project, and an empty answer would not tell them. So where no manifest decides, the header
names the directory that was taken.

A submodule and a worktree of a bare repository are refused, because our Git library cannot confirm their worktrees. Leaving
these out without a word could hide sessions. `--all-projects` works there, without `--redact` and `--branch`. Nobody has asked for more.

### `mutate` and `init` need none

`mutate` works in any Git work tree and takes everything it needs from its arguments. It only looks where the nearest
manifest of this work tree is, because its paths start there. It does not read it. `init` creates the manifest.
`init` still refuses a program that was built from another checkout of the tool, per `design@check@a-foreign-build-is-refused`.

### The version is compared before the rest of the manifest is judged

A later version can add a key. An older program then stopped with "unknown field", which sends people to
repair a correct manifest. This happened with an installed 0.10 in this repository. If the text
can be read as TOML and pins another version, the message now begins with the two versions. See
`design@check@installed-binary-version-check`.

- `relies-on` `design@worktree-pool@the-pool-is-the-repository-s-own`
- `relies-on` `design@check@installed-binary-version-check`

## Why are arguments declared with clap, and what does it miss? `subject:arguments-parse-through-clap`

In August 2026 the tool read its arguments by hand. `outstanding --issues --tripwires` printed "0 open issue(s), 0
tripwire(s)" and succeeded, with 60 issues open. `check --bogus` ignored the option. Sessions began with
the first of these commands. We know of no session that was misled.

### An argument that is not declared is refused before anything runs

clap refuses an unknown argument, a missing one, a value of the wrong form and a combination the declaration
rules out. The exit code is 2 and nothing has been written, so the caller can correct the line and try again. That
holds for these refusals alone. A command can also refuse later because of what it finds, and
`design@cli@exit-code-ladder` says what a caller knows then.

`--help` works in any directory, because parsing comes before the search for a project.
Which checks belong to the parse is in `design@knowledge-architect@an-invalid-invocation-is-refused-while-parsing`.

### What clap cannot see

- **An option that nobody reads.** On the day we changed to clap, a reviewer found a filter that was declared, parsed and
  ignored. When you add an option, test that it changes the answer.
- **A mistake in a declaration** that no command line has reached. Each program has a test that asks clap to
  check all of its declaration.
- **A rule between two values**, such as `--to` above `--from`. We check it when the values are converted. The
  error then has to be given the subcommand, or its usage line names the whole program.
- **`requires` beside a conflict.** See `grounding@knowledge-architect@clap-waives-requires`.

Once clap refuses a value, no test through the program reaches a second check inside the tool. One such check could be
removed with every test passing. Test it directly, or drop it.

### One test covers every command

It gives each command, future ones included, an argument that does not exist, and compares the project before and after.
The owner declined to test the other kinds of refusal over every command, because a test of every breach would cost
more effort than is reasonable.

### The declarations are together, in this crate

The owner found it "more convenient" to group the parsing here, while the work itself comes from other crates. They
called the opposite, where each crate declares its own commands, "quite a good shape too". It costs a second
crate to edit for each new command. It keeps the version of clap out of the other interfaces. That mattered more when we promised
those interfaces to users.

`gates` and `mutate` declare their own arguments, because projects use them without klarch. `klarch mutate`
includes that declaration as it is, so the other shape works here as well.

clap is part of our own public interface, since a project's program includes `cli::Command` in its own
declaration. A new major version of clap would be a breaking change for it.

- `relies-on` `design@cli@the-commands-are-a-library-module`

## What do the exit codes tell a caller? `subject:exit-code-ladder`

| Code | Meaning |
| --- | --- |
| 0 | The command ran. |
| 1 | It ran, and the answer is negative. Or it stopped after it had begun to write. |
| 2 | It could not run, or could not finish printing. |

A script has to tell a check that found something from one that never started. Twice ours could
not. A mistyped `mutate` gave the same code as a mutation still left in the file, and a `gates` run that had not
started looked like a failed gate.

### After a 2, look before you repeat a command that writes

Nothing was written if the arguments were refused, or the command says so. Two other cases also end with 2. The
command had finished and nobody read its output, as `design@knowledge-architect@output-nobody-reads` describes. Or its first
write failed. `generate` and `check --fix` then leave the old file whole, as `design@check@fix-exit-code-after-a-write` explains.
A failure after completed changes gives 1.

`worktree take` departs from this. If it fails after it has leased slots, it ends the leases again and gives 2, also when one of them stays. We have
not weighed whether 1 would serve better.

A command that writes in several steps prints only after the last one. `new-component ... | true` once added the component and
ended at the first line it printed, with AGENTS.md out of date.

We once moved failures from 1 to 2 in bulk. `mutate restore` then ended with 2 while the mutation was still in the file.
Ask of each failure what the caller should look at next.

### Finding nothing is not always a negative answer

`path@cli@README.md` has the rule and the code of each command. Read it before you call one from a script or add a
command. A search that finds nothing gives 1, as people know it from `grep`. An empty list and a job
with nothing to do give 0, as in the list of issues, `partition` and
`history squash-scattered --fixups`. Before, each command had its own answer. The list gave 1 and `show` gave 0 for
the same empty register.

That 0 has to mean that the register was read and is empty. A reader found that both the list and `partition` called a
register empty when its only file could not be read. Every command that answers from the record now gives 2 while the first
three phases of the check find something. See `design@query@reverse-lookup`.

A selection by kind or by words turns a list into a search. `list issue` gives 0 for an empty project and 1 for a kind without issues. One component is
no such selection. Its issues are a collection that `show` lists too, so an empty one gives 0. A register, component, kind or group that does not exist gives 2 with the names that do, since a
typing mistake otherwise looks like an answer.

A misspelled citation still looks like one. `show` gives 1 for a well-formed reference to nothing.

`history move-commits` gives 0 when the commits are already in place, so a script can bring a branch up to date without asking first
whether it is. `split-by-path` and `prune-dead-paths` give 0 with nothing to do for the same reason. `move-commits` still refuses in the middle of a rebase, where HEAD already sits on the new base and the branch does not.

Two commands stay at 1 with nothing to show or do.

- `transcript list`, because a 0 would hide that part of the history could not be read. See
  `issue@transcript@an-unreadable-store-leaves-a-success-exit`.
- `history reword` when the new message equals the old one. Three scripted rewords once changed nothing and nobody was told, per
  `design@history@changing-past-commits`.

`history list-large-paths` is a search, so it gives 1 for a branch with no large file, which is the good case in a gate. Turning
it round would break whoever reads it as a search.

`mutate` does not use the 1 for a negative answer. It returns 0 for a mutation that no test noticed, as
`design@mutate@a-verdict-shows-its-evidence` explains.

### Many callers never see the code

Agents often send the output through `tail` or `head`, and the shell then returns the code of that program. We counted 409 such
runs among 1,179 of `check` in two weeks of December 2026. So the last line of `check` and `commits` gives the
result too, and a refusal goes to stderr and says so. The plans of `history` are an exception. When
`--apply` would fail, the plan says so on stdout and the code is 1.

`cargo klarch` can also end with 101. That comes from Cargo, before our program starts, for instance outside the project or when the
code does not compile.

- `relies-on` `design@knowledge-architect@output-nobody-reads`

## How much belongs in the help? `subject:what-belongs-in-the-help`

Someone who types `--help` wants to know which command to use and what to type. Half of our pages had lines of more than 200
characters, up to 677, and the list of commands contained whole paragraphs.

### One sentence for the list, then what a user needs

The first paragraph of a command's description appears in the list above it, so it is one sentence. After an empty line comes
what the page of that command shows. If a command discards something, the first paragraph says it. Limits,
formats and longer examples belong in `path@cli@README.md`. The end of `klarch --help` gives its address.

Lines are broken between words at the width of the terminal, and at 100 columns when there is none. `klarch` also stops at
100 in a wider terminal. A project's program gets the first part with our commands and can set the limit itself. See `grounding@knowledge-architect@clap-help-layout`.

### There are many commands

A single program has the cost that its list grows. The owner wrote in December 2026, "I think we have accumulated two many direct
subcommands of klarch". They thought of two commands, `list` and `show`, and added that a redesign "might be out of scope today".
`list` has taken the place of `issues` and `anchors`, per `design@query@list-finds-what-show-reads`.
`issue@cli@can-fewer-commands-read-the-record` keeps the rest of the idea.
