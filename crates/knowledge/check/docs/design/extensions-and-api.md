# Check design: Extensions and the library API

A project can add checks that no other project would want. It writes them
in Rust as an **extension** and builds its own executable, which runs
every command of `klarch` with the added checks. These subjects explain
when that is worth doing, what an extension may rely on and what we owe
its author when the checker changes. The programming guide is the crate
documentation in `path@cli@src/lib.rs`.

## When does a project need an extension? `subject:extensions-compiled-into-the-binary`

thaum implements a large external rulebook. Its developers quote the rules
beside the code, and a misquoted rule can justify wrong behaviour. They
want every quotation compared with a pinned copy of the text. Our checker
cannot include that comparison without making every other project carry
the parser of one particular rulebook. Yet
`goal@project-specific-capabilities` asks that thaum can have it.

### Its findings join the ordinary commands

An extension supplies checks, the manifest tables that configure them and
any files it generates. Its findings appear beside ours in `check`, for
the staged tree and in `commits`, which judges each message of a branch
and the files of the newest commit. Its files are written by
`generate` and kept current when history is rewritten. Contributors have
one command to run and one verdict to read.

A separate program is the main alternative. When the rules were first
separated from the checker, it would have duplicated the walk and the
parsing, and the two programs could have come to read different sets of
files. Such a program can now use the public library to read the same
documents. It still has to arrange its own runs over the staged tree and
over past commits, and contributors have to remember it. That can be a
good exchange for a tool that answers questions and judges nothing.

### Most customisation needs no Rust

Adding documents of a new kind, changing the shared methods or giving
reviewers further instructions works through declarations and handbook
sources. Try those first. A custom register gives a project's knowledge
stable names that every tool understands, which an extension cannot do.
See `design@knowledge@custom-registers`.

The check of quotations in thaum is the only use of extensions we know of.
`issue@check@verify-quotes-against-a-pinned-external-text` considers what part of
it could serve others.

### Why the extension is compiled in

Rust offers no stable binary interface for loading a separately compiled
library. An extension is therefore linked into the project's executable
and checked against our types by the compiler. This has a price. The
project must be able to build before it can check its documents, and it
maintains one more executable.
`issue@knowledge-architect@distribution-without-rust-extensions` examines
what depends on that arrangement.

The lack of a stable interface rules out loading Rust code at run time. It
does not rule out talking to another process. Such a design would need a
format for exchanging documents and findings, which nobody has worked out
here.

`klarch` itself registers no extension. Running it over thaum stops at the
unknown table, as explained in
`design@model@an-extension-claims-its-manifest-tables`.

## Call an extension when its answer can be used `subject:an-extension-plugs-in-through-phased-hooks`

thaum's extension may download an edition of the rulebook. Doing so before
the manifest has been validated wastes the download when a typing mistake
stops the run. The same extension also generates a file, and Model must
know its path before reading any document. One call at one moment cannot
serve both.

### What each call contributes

| Call | When | What it provides |
| --- | --- | --- |
| `resolve` | Before the documents are read | Complaints about its own tables, paths that must exist and the paths of files it generates |
| `prepare` | After the first three phases find nothing | The external material its checks need for this tree, or the reason the run cannot continue |
| `check` | In the last phase | Its findings, the names of checks that did not run and its lines of the summary |
| `check_message` | For each commit under `commits` | Findings about the message, judged against that commit's tree, or the newest one if that tree cannot be read |
| `generated` | When files are written, and in the last phase to compare them | The contents of its generated files |
| `dump` | For the `model` command | Its own observations, even when the project does not pass |

The first three phases establish that the manifest, the files and the
definitions can be read without ambiguity. The last one judges the
content. An extension prepared after them can trust the structure it
receives. See `design@check@phases-gate-the-report`. Model receives the
answers of `resolve` as a value, for the reasons in
`design@model@extensions-reach-the-model-as-data`.

### The checker keeps control of the sequence

An extension could have received the project and driven the whole run.
Every author would then have to reproduce the order of the phases, and
each new command would need work in every extension. With separate calls a
new command can use existing extensions unchanged when it needs only these
answers.

### Prepare again for every tree

`commits` examines several revisions in one run. A message must be judged
against the tree of its own commit, so what an extension prepared belongs
to that tree. Configuration belongs to a manifest, and each revision has
its own. One run can therefore configure the same extension several times.
Keep nothing from one configuration to the next.

A cache keyed by content is safe. thaum's extension keeps parsed editions
of the rulebook by the identity of the file that holds them.

A tree read only to look up what a message cites prepares no extension,
since nothing there will be judged. An earlier commit of a range does prepare it, for its message alone.

- `relies-on` `design@check@phases-gate-the-report`

## Which files is an extension looking at? `subject:an-extension-reads-a-snapshot`

A contributor stages half of an edit and runs `check --staged`. An
extension that opens the file on disk examines the whole edit. It can pass
a commit that is broken, or reject one that is sound. The extension must
read the tree the rest of the run is judging.

### Working files or Git objects

`prepare` receives one of two trees. For a checkout, the extension may
read files below the root, including material outside the walk such as a
downloaded corpus. For a snapshot it reads through the methods provided
and ignores the disk. A snapshot can be a past commit or the tree that the
index would commit now. `revision` tells which, and the purpose passed
alongside says whether the caller is checking, judging a commit or
generating files.

| Command | Tree | Purpose |
| --- | --- | --- |
| `check` | Checkout | `Check` |
| `check --staged` | Snapshot of the index | `Check` |
| `commits` | Snapshot of a commit | `Commit` |
| `generate`, output preparation for `check --fix` and the working copy comparison for `generate --staged` | Checkout | `Index` |
| `generate --staged`, and the staged comparison of `check --fix` | Snapshot of the index | `Index` |
| Generated files of a rewritten commit | Snapshot of a commit | `Index` |

### Read a snapshot through the methods provided

Running Git directly can answer about different files. After
`git add --intent-to-add`, Git shows the new file as empty in the index
although a commit would leave it out. A snapshot says that it holds no
such path. The run may also be using a temporary index supplied by a
commit hook, or the project may sit below the root of its repository. The
snapshot already accounts for both.

It also identifies each file's content by its Git object id. An extension
can parse a large file once and reuse the result for every commit that
holds the same bytes.

`read` returns only what exists and is valid text. A missing file and a
binary one are both absent from the result. Call `holds` when the
difference matters to the verdict.

### Why the index is not a third kind of tree

The index and a commit are read in the same way, so a third variant would
have made every extension repeat its code for a commit. Reporting the
index as a checkout would have been false, since the files on disk can
differ from it. The shared variant cost thaum two edits.

The compiler gives less help as a result. A new kind of tree would have
stopped the build of any extension that lists the kinds it handles. An
extension that treats every snapshot as a commit goes on compiling and
skips, for the staged tree, whatever it skips for commits.

#### A skipped check can look as if it ran `tag:warning`

An extension must name the checks it left out. thaum's does so for the two
that need files on disk. If an extension returns nothing instead, the
summary lists its checks as performed and the run passes. A trial
extension that ignored its snapshot under `check --staged` produced
exactly that. The checker cannot tell an omission from a check that found
nothing. If authors make this mistake in practice, the choice of a shared
variant deserves another look. See
`design@check@extension-leaves-out-checks-not-about-the-tree` for checks
that have no meaning over a commit.

## Extensions interpret the parsed documents for themselves `subject:an-extension-builds-its-own-model`

Our scanner recognises headings and citations. thaum's extension also has
to find quotations of rules in the same paragraphs. It would be convenient
to collect both in one pass and store them together. The shared model
would then need a place for the concepts of each project.

### Share the parse and scan again

An extension receives each document already divided into prose, code,
sections and Rust items. It looks through that result for its own concepts
and keeps what it finds. Both sides agree on what counts as prose without
the checker knowing anything about quotations.

Two ways of storing the extra observations in our model were considered.

| Alternative | What it would have cost |
| --- | --- |
| A model with a type parameter for the extension's observations | The parameter reaches most signatures of the checker, and two extensions in one executable would need a type combining theirs |
| An untyped slot on each document | A mistake about its contents appears when the program runs, where the present design lets the compiler find it |

The price is a second pass over text that is already in memory. In thaum's
repository this added 0.07 seconds to a check when the two were separated,
measured by running it three times with and without the separation on one
machine. If those passes come to rival the reading and parsing of the
documents, first try caching inside the extension.

### What an extension cannot learn or add today

- It cannot ask which component owns a document, whether the document is an
  entry of a register or what a citation resolves to. An author can only
  recognise paths, and the answer becomes wrong when a manifest puts a
  register elsewhere.
  `issue@check@an-extension-cannot-see-which-register-a-document-belongs-to`
  describes an extension that met this.
- It cannot introduce a new kind of citation. The set of kinds is fixed so that
  every tool interprets the same text alike. A project that needs its own
  citable entries can declare a register.
- It reads its manifest table as a value of the `toml` crate and must use the
  same major version of that crate as we do. If we move to another one, count
  it as a breaking change under `design@knowledge-architect@versioning-policy`.
  thaum's extension converts the value into a type of its own with `try_into`,
  so any other signature would break it. Re-exporting the crate would save an
  author from matching the version, which has troubled nobody so far. A change
  in the crate's interface would still reach them.
- It gives one fixed text for each file it generates. The checker puts the command in front, since a stale
  file in the index needs a different one from a file on disk.

These are limits an author meets today. They are no promise that the
interface will stay this narrow.

- `relies-on` `design@check@model-then-checks`

## What does the library owe someone writing an extension? `subject:the-facade-publishes-what-a-consumer-needs`

An author needs to write the checks, register them in an executable and
test them on a small project. They should be able to do all three from
documented interfaces, without learning how the checker is organised
inside.

### Start from the use, then find the path

Check is an internal crate. Extension authors meet its types through
`knowledge-architect` and `knowledge-architect-testing`, as set out in
`design@knowledge-architect@this-repository-s-consumer-interface`. Inside
Check, one public module serves each use.

| Module | Who needs it |
| --- | --- |
| `extension` | The author of the checks |
| `document` | The same author, to read the parsed text |
| `run` | Tests that run the phases on a mock project |
| `commands` | The command line, and Create when it finishes a new project |

The first two are re-exported by `knowledge-architect` and the third by
the testing crate. The executable that registers an extension uses the
`cli` module of `knowledge-architect`. For why the modules follow uses,
see `design@knowledge-architect@api-facade`.

### Running a check on a mock project is part of the promise

A project has to establish that its own checks catch mistakes. Without the
means to run them as the executable does, each author would rebuild the
sequence of phases and might test a different one. We therefore publish
what our own integrated tests use.

### A public item can have users we cannot see

The one extension we know never calls `Manifest::command`. It is public
because a finding that suggests a command has to name the one the project
actually uses, as explained in `design@check@declared-command`. Finding no
caller here or in one adopting project cannot show that an item is unused.
Before narrowing it, find out through which path an author could reach it
and what they would use instead.

The reverse also holds. Adding a method to `Model` or `Manifest` for
Check's convenience offers it to every extension.

### Decide who may create each value

A snapshot has meaning only when the checker read it from Git, so its
fields are private and no constructor is offered. A manifest, a model or a
finding can be a starting point for an author or a test, so those can be
constructed. The report of a run is there to be read. Its fields are
public, however, so a caller can also build one by hand and a new field
would break that caller. An extension builds its findings in one form that
is independent of ours, for the reasons in
`design@knowledge-architect@a-finding-is-an-enum-of-kinds`.

### Do not publish for our own tests

A test of an internal distinction belongs inside the crate. Hiding a
public item from the documentation would leave a second interface that
nothing describes. A feature enabled only for tests would add a
configuration to maintain for something a unit test can already reach.

- `relies-on` `design@knowledge-architect@this-repository-s-consumer-interface`
- `relies-on` `design@check@declared-command`

## Adding an input should not break every caller `subject:a-new-run-input-breaks-no-caller`

A new check needs to know something more about the tree. Early extension
tests assembled the inputs of a run field by field. Preparing the first
release added two fields, and all five places that built the value in
thaum's tests stopped compiling. Each repeated the same assembly.

### Ask for the inputs of a tree

`Gathered` reads everything the checks of a working tree need. Checks,
writers and an extension's tests all start from it. It builds on what
Model gathers for every reader, described in
`design@model@tree-inputs-gathered-here`, and adds what only the last
phase uses, such as the committed text of generated files. A new field
then changes the code that reads it, and the unit tests inside this crate that
build the value by hand. Outside this crate
the compiler refuses a hand-built value, because the type may gain fields.

Checks of the index and of commits gather theirs from Git objects, under
`design@check@staged-tree-source`.

### Tests change the project instead

A test that needs a missing file removes it from a copy of a mock project.
That takes a little more work than setting a field. In return the test
cannot describe a combination of facts that no real tree would produce,
and it exercises the reading as well as the judgement.

- `relies-on` `design@knowledge-architect@few-public-types-are-non-exhaustive`

## When may a new hook do nothing by default? `subject:a-hook-behind-a-verdict-has-no-default`

Suppose we add a way to judge a tree and give extensions a new method for
it. A default that returns no findings lets every existing extension
compile. Its checks then do nothing in the new mode, and the run reports
success. The convenient default has turned missing work into a pass.

### Ask whether silence would be true

Give a hook a default only if an extension that has never heard of it is
still correct. An extra listing for diagnosis may be empty without
misleading anyone. A method whose answer contributes to a verdict gets no
default. Adding it breaks the build of each extension, and its author then
decides what the new situation means for their checks.

None of the methods has a default today. The reasoning applies to any
setting whose absence could be read as a result.

### A new situation can arrive without a new hook

`check --staged` needed no method, because extensions already knew how to
read a snapshot. The compiler had nothing to report, and the silent
omission described in `design@check@an-extension-reads-a-snapshot` became
possible. When extending what an existing call can mean, ask the same
question about the implementations that will not change.

- `relies-on` `design@knowledge-architect@few-public-types-are-non-exhaustive`
