# How the code is divided

The project map in AGENTS.md lists every component with its purpose. These subjects
explain why the lines run where they do, what a crate costs and what we still doubt.

## When is something worth a crate of its own? `subject:when-to-make-a-crate`

A crate gives the code a boundary that Cargo enforces. Here it usually comes with a component too, whose record
collects what we know about one domain. The owner sees that as the main point of splitting, "more than about implementation
itself".

A crate also has to be published, since crates.io accepts no dependency that is not. Each one is a placeholder the owner
publishes by hand, a changelog, a page, a line in several inventories and a new version at every release. We went from 3
published crates at 0.9 to 14 at 0.12.

### What has justified one

| Ground | Where it holds |
| --- | --- |
| Several components use the code and have no need for the rest of its crate. | `git`, used by the checker, the history commands, the pool and `gates` |
| It is about a domain of its own. | `transcript`, which follows the formats of the harnesses. `cargo-reader`, which follows those of Cargo. |
| Some dependency has to be impossible. | `query`, which must be unable to run a check |

That the code has "a second reason to change" is not enough. In the owner's words, "Read too widely, everything is a second reason to
change." They did not call the idea wrong. It speaks for a split, and the question is then whether a module would do. A few shared lines are none either. The owner called a crate around a temporary directory "far overkill" and asked for something
"meaningful and reusable". Being usable alone can speak for a crate. Not being usable alone does not speak against one.

### What the boundaries have been worth

`git` has no dependency of its own. A tool that needs Git and does not read a project's documents avoids about 37
packages. `transcript` was the one part kept when we removed the worker manager, and half of its changes touch no
other crate.

Build time is no argument for the division. After an edit in any crate `klarch` rebuilds in about a second for
development, and in at most ten for a release.

### Is it divided too finely?

The owner has wondered whether one crate with modules for `klarch`, beside `gates` and `mutate`, "would be easier to
manage", and called merging everything back "too large of a change right now". In December 2026 `create` went into `cli`, since
nobody could name a problem the separation solved. The owner now finds the other divisions "a bit
more justified", though we never went through them one by one. The table above gives a ground for
`git`, `transcript`, `cargo-reader` and `query`, and later subjects explain `gates`, `mutate` and `testing`. The boundary between
`model` and `check` is the most doubtful, see `design@knowledge-architect@model-crate`.

Agreement to a boundary does not show that the thing is needed. We added seven crates in one week for launching
workers, all approved, and removed them the week after.

`design@methodology@component-cut-grounds` has the advice we give other projects on the same question. The files to touch for a new
crate are in `path@agent-config@handbook/references/project/published-crate.md`.

### Which of these rules a gate would notice

Tests notice a dependency of `query` on `check`, or of anything on `testing`, and a crate missing from the release or without
a file list. Nothing notices a Git tool that comes to depend on the model, an inexact version between our crates, a crate that does
not take the lints of the workspace, or a `println!`.

## Why can a tool read the record without the checker? `subject:model-crate`

Someone who looks up a subject wants to know what a contributor wrote and what a citation points to. That answer should not wait
for every project policy to pass. The owner planned other tools that would only read, such as one that
renders the record or lets a person explore it, and wanted them to need no check.

So `model` reads the manifest and the documents and resolves citations. `check` judges the result.
`query` holds the commands that look things up, and a test keeps it from depending on `check`.

### What to do with a new rule

A change to what identifies a subject goes in `model` and reaches both. A new policy over subjects goes in `check`. Where a tool needs
the same judgement as the checker, move it into `model`, so that the two cannot disagree.

### Whether these should be two crates is open

The owner doubts it. Once the model is seen as one implementation of a specification, "fusing check and model in one crate
start to look more natural to me. They already share a lot." More than half of the commits that change `model` also change `check`.

The boundary saves a reader no external dependency, only our own checks. Of the planned readers, `query` is the only one that
exists. An explorer without editing, perhaps in a browser, is still wanted, and building it would show whether the
boundary helps. In December 2026 we looked at a merge and left the two apart until 0.13 had been tried in real work. The strongest
argument we found for two crates was that `query` reads a project without depending on `check` or on the handbook that `check` carries.
Whether `check` should be part of `cli` is open too. What kept them apart was a cycle that went away with `create`.

`klarch changelog` is in `query` although it reads no record. Nobody weighed that.

- `relies-on` `principle@validate-before-exploration`

## When does knowledge need a component without code? `subject:component-without-a-crate`

Three of ours have no crate. Each holds an answer that several components had recorded separately, or that belonged to
none of them.

| Component | What it holds | What showed the need |
| --- | --- | --- |
| `knowledge` | What a reader should be able to recover from a record | The model, the checks, the queries and the methods each explained a part. Someone who replaced one could not know which others to read. |
| `version-control` | How Git behaves, and problems its tools share | `git` and `history` had the same page, written from the same manuals. The pool had measurements inside design arguments. |
| `harnesses` | How Claude Code and Codex behave | We removed the programs that launched them. The transcript reader, the pool, setup and the methods still depended on what we had learned. |

We kept the third for its knowledge alone, because an earlier removal of crates had "lost a great deal of knowledge in the process".

### What goes in the parent

What two or more children have in common. A choice that concerns one child stays there. Check and Gates use Git too and are not under
`version-control`, since Git is not their subject. They cite its findings. The parent never holds Rust code.

## Where does a new tool go? `subject:one-program-for-the-tools`

Usually it becomes a command of `klarch`.

### One program is easier to find and to update

The owner gave the first three reasons. A single `--help` lists everything, so a person or an agent finds a tool again.
Separate programs have to be remembered, crowd the path and can collide with others. A prefix on their names avoids the
collision and ends up as subcommands without the common help.

A new command also reaches every project when it moves its pin. A separate tool needs a change in each project. And `klarch`
refuses to run with another version or from another checkout, in one place. In a Rust project `cargo x --help`
already lists the tools side by side, so the first reasons matter most elsewhere.

### `gates` is a library because the list belongs to the project

A project's gates are its own choice, written in Rust in its maintenance crate. Composing the checks in code is much of what the
library gives, and most projects need gates of their own. That is why we added no configuration language when we looked at it
again in December 2026. The first reason, that a list in TOML could not carry the code that shortens a gate's output, had fallen in
October, since projects no longer write such code.

What the owner wants from the gates is in `goal@common-verification-gates`. In earlier projects "only the agents
knew how to launch the test suite with all the correct requirements". The same checks should also run on every machine, locally and in CI.

The owner also argued that someone can use it without `klarch`. As a library it runs even when the manifest is broken, which is
something the gates have to report.

### `mutate` is both

It is useful to people who use nothing else of ours, so it stays a library. Since December 2026 it is also `klarch mutate`,
because it takes everything it needs from the command line. A manifest only shows it where paths start, so it runs without one and skips the version check.

Earlier we kept every tool that builds or tests out of `klarch`. The owner had suspected that having it build something
"seems prone to failure", and thought the argument not very strong. The present rule is narrower. A tool that needs a project's own
code to be useful is a library.

### Commands for this repository alone go in tools/xtask

It is never published. The owner keeps only published crates under crates/. See
`design@xtask@a-local-task-is-the-maintenance-tool-s`.

### The guidance ships with the program

The methods describe commands, so they have to match them. `klarch` carries both under one pin, and `check` can tell when the
installed text differs. We once designed the workflow as a Claude Code plugin. It would have needed a second release in
step, and could only have warned about a mismatch.

- `relies-on` `design@knowledge-architect@version-lockstep`

## Where do tests that need a whole project go? `subject:testing-crate`

A check is judged on a project, with a manifest, documents and history. The tests of several crates need the same
mock projects and the same way to run over them. The owner wanted them in one place, so that no crate copies another's or reaches into it.

They are in the `tests/` directory of crates/testing. Its small library is what the author of an extension uses to test their own
checks, since a framework should come with the means to test what is built on it. The author adds it as a dev-dependency. Offering it
through `knowledge-architect` would have saved them that line. The owner found a separate package "more natural".

A crate's own test may keep a small project of its own. For a test that drives the built program see
`design@testing@binary-tests-in-testing`.

### No crate depends on it

Its tests depend on `cli`, `model` and others by path alone, which Cargo drops when publishing. If one of those depended on `testing`,
even for its own tests, Cargo would build two copies of a library whose types do not match. A test of the workspace forbids it.

- `relies-on` `design@testing@binary-tests-in-testing`

## How do our tools read Cargo? `subject:tools-read-cargo-through-the-crate`

### One crate answers questions about packages

Through `cargo-reader`, which reads `Cargo.toml` and the output of `cargo metadata`. The checker, the model and the queries
each needed a few facts, and would each have decided what a failing Cargo means and which defaults to apply. Nobody
has seen two readers disagree. It is a precaution, taken together with the crate.

### Who does not need it

`gates` and `mutate` run Cargo as a command and read no facts about packages. Tests, `xtask` and the release workflow can
read it themselves.

## What does a command's function return? `subject:a-typed-command-returns-its-outcome`

The owner asked that commands return data, so that a check can be a pure function and another frontend could show the
same result. A function that prints as it goes can only be tested by reading its text.

The commands of the checker, of `query`, of the worktree pool and of `transcript` do it. They return what they found, wrote and refused, and a module `render`
in the same crate prints that and chooses the exit code. In the checker and in `query` an `Err` means that nothing was done. Keep the order of the
reported changes when you separate the two, since a writer can stop part way.

How something is shown, such as `--json` or `partition --bodies`, is an argument of the renderer. `show` is the exception. It returns text for
each reference, so its options are arguments of the lookup. A command that can fail after it has something to
say returns the two side by side. `take` returns its warnings also when it fails, since one of them can be the reason.
`prune` and `release` do not do this yet for what they had already removed or freed when they fail part way, per
`issue@worktree-pool@a-prune-that-fails-part-way-hides-what-it-removed`.

What a command reads of the environment can be an argument too. Variables are shared by all tests of a process, so a test that
sets one would disturb the others. `transcript` takes an `Environment`, which the program fills from its own variables. Under
`show --redact` its answer still holds the private data, and the renderer replaces it, since the closing line counts what was replaced in the
lines that were printed.

Other crates can read only little of the answer of `transcript`: whether something was found, and the text or the JSON that the renderer makes
of it. A test that compares what was found has to live in that crate. The worktree pool exports the types of its results. Those of
`transcript` stay inside because nobody outside needs them yet. A frontend that wants them has to export them first, and then
redact what it shows under `--redact` itself.

If nobody receives the output of `worktree take` or `worktree feature`, the renderer undoes the command. The caller could
not, since it never learned the take id or the path.

### Why it matters to the owner

A test of a command that prints has to start the real program. Tests of what the checker finds call the library instead, per
`design@testing@binary-tests-in-testing`. On 14 December 2026, when the arguments were still parsed in `main`, the owner asked
about the build this requires and wrote:

> The fact that we can't test in process and are forced to use the real binary IMO is a significant architectural
> issue from the way I see it. I'd consider improving on that. By having Cli::parse be a function, and cli::run pure.

The program would then be a thin layer around those functions, with "a few smoke tests" of its own if we do not simply trust it. They
added, "This is more work though, not for this session." Most tests are to run inside the test process once 0.13 is
released. A test can now parse given words and run the command over a given directory, with the functions in
`path@cli@src/klarch.rs`. `design@testing@nested-cargo-builds-the-binary` says what will still need the program.

Two days later they described the division they have in mind. "Logic takes Model and Input and returns something to
Render." These are Rust types, and "every one of these concepts is testable on its own by feeding made up inputs".

### The other commands still print as they work `tag:implementation-gap`

`history` and project creation do.
`issue@knowledge-architect@a-typed-command-prints-and-exits-rather-than-returning-data` describes what is in the way.

- `relies-on` `design@cli@exit-code-ladder`

## Which mistakes does the command line refuse itself? `subject:a-value-alone-is-checked-while-parsing`

An invalid invocation is the parser's business and an invalid request is the tool's. A date that is no
date, two options that contradict each other and a name with a forbidden character are refused before
anything runs. Whether a branch exists or a citation resolves is for the tool to say.

The rule itself can live with the tool. The declaration then calls it, as `--since` calls the transcript reader's own check.

### A combination is judged once

The declaration refuses contradicting options, and the code after it relies on that. It turns them into a type that cannot
hold both, such as `CheckMode`. We used to refuse them again, for programs that build the argument values themselves. We
knew of no such program, and `design@knowledge-architect@this-repository-s-consumer-interface` no longer promises those types.

A declaration that lost its rule would now silently ignore one of two options. Tests in `path@cli@src/klarch.rs` try the
combinations.

## What happens when nobody reads the output? `subject:output-nobody-reads`

`klarch show … | head` once ended in a panic with a backtrace. The reader had closed the pipe.

Rust programs ignore the signal that would normally end them there. The write returns an error instead, and
`println!` turns that error into a panic and exit code 101, which means nothing to a caller. See
`grounding@knowledge-architect@writing-to-a-closed-pipe`.

| Stream | What we do | Why |
| --- | --- | --- |
| Output of the other commands | Write through a function that ends the run with code 2 | The caller has not received the answer. |
| Output of `gates` and `mutate` | Ignore the failure and go on | The work matters more than the report. Stopping `mutate` before it restores would leave the mutated file behind. |
| Errors | `writeln!`, ignoring its result. A lint refuses `eprintln!`. | Nobody is reading. The exit code still counts, and a panic would change it. |

A command that had already changed something also ends with 2 here. So 2 does not always mean that nothing happened.

Restoring the signal would be simpler. It would also kill us when Git exits before it has read our input, and lose Git's explanation.

### The function exists five times

`check`, `query`, `transcript`, `worktree-pool` and `history` each have a copy of about 40 lines, with its test. A crate
for one function would cost more, see `design@knowledge-architect@when-to-make-a-crate`. They all depend on `git`, which would be an odd home for it. When commands return their outcome,
only renderers will need it.

- `relies-on` `grounding@knowledge-architect@writing-to-a-closed-pipe`
- `relies-on` `design@cli@exit-code-ladder`

## How can `xtask` use code that a crate does not export? `subject:internals-included-not-exported`

### It includes the source files

`cargo x transcript-kinds` lists the kinds of lines a harness writes. It has to read and label them exactly as
`klarch transcript` does. It includes source files of the transcript crate with `#[path]`. Exporting them would offer a maintenance task
in a library that exists for the commands.

### What that costs

The files compile twice, their tests run twice, and `xtask` repeats their dependencies. Unused code in them is
allowed there, and still reported in the crate itself.
