# knowledge-architect — design

Recorded intent for the project as a whole: how the repository is laid out, how its parts are
versioned and released, how work reaches main, how the workspace builds and is tested, and what the
tools and the workflow hold to together. Present tense, each decision carrying a slug,
cited as `design@knowledge-architect@<slug>`. The designs the project did not keep are
`register@knowledge-architect@rejected`, each cited by the heads whose argument covers it. The goals
these decisions serve are `register@goal`.

**What belongs here:** a decision that survives deleting any one component. How the checker works is
`register@check@design`; how the gates run is `register@gates@design`, and this repository's own
gates `register@xtask@design`; how the agent skills are shaped is `register@agent-skills@design`.

## 1. The Components and how they depend on each other

### The installed text lives in its own crate, which the crate holding the installed-file check depends on `##installed-text-crate`

The skills, subagent definitions and primer that the checker installs are a separate package,
`knowledge-architect-agent-skills`, in crates/agent-skills. The crate holding the check of the
installed files depends on it by path and by exact version. A package ships only the files under
its own directory, so text embedded with `include_str!` must sit inside a package; giving the text
a crate of its own keeps it a component of its own, with its own design home, rather than a part
of the checker, as `goal@projects-are-split-into-modular-units` directs: a unit serves one purpose,
here the text a project installs, apart from the checks that judge its documents.

A user names only `knowledge-architect`, and cargo fetches every other crate it depends on, this
one included. All of them are published together, at one version, per
`design@knowledge-architect@version-lockstep`.

The design this decision did not keep: `rejected@knowledge-architect@single-published-package`.

Against the default criteria of a Component, `skill@knowledge-architect-component-creation@component-criteria`: its one purpose, the text a project installs,
pays here because every adopting project's sessions read that text, which changes with each
instruction the workflow gains, while the code that installs it does not. Its interface, the list of
install paths and texts that `path@agent-skills@src/lib.rs` exposes, changes on its own when a skill
gains a section or an agent is added, and stays as it is when a check changes its logic. Its own
tests hold the build's passes and the hosts of each fragment, which pays because a text edited is
judged by building this crate alone, which depends on no crate, and the shipped set is held to the
entity table by `design@knowledge-architect@shipped-set-tests-in-the-model`. It takes the decisions
of one domain, how the workflow's text is shaped, in `register@agent-skills@design`, which pays
because a session that edits a skill reads what the text tells every adopting project apart from
the checker's rules. Of the signals
of `skill@knowledge-architect-component-creation@split-signals`: `check`, `create` and `cli` depend
on it, and `model` and `testing` by path as dev-dependencies, with no cycle, since it depends on
nothing; the many-dependencies signal does not prevail, since `create` and `cli` depend on `check`
already, so the text kept inside `check` would reach their builds all the same, while `model`'s
tests would then dev-depend on `check`, which depends on `model`; a change crosses its boundary where a rule of the checker and the text that teaches it
change together, as a new kind of reference does, but a skill reworded or an agent added changes
the text alone, so the boundary separates two reasons to change. That the build's bundling passes
are tied to this project's own skills is
`issue@knowledge-architect@the-skill-bundling-passes-are-tied-to-this-project-s-skills`.

### The tests that hold the shipped text to the entity table reach it from `model` by a path-only dev-dependency `##shipped-set-tests-in-the-model`

They read private items of the table, its harness kinds among them, so they stay beside it. A dev-dependency
builds into no consumer, and cargo strips a path-only one at packaging, per
`path@agent-skills@docs/grounding/crate-boundaries.md`, so `model` depends on nothing of `agent-skills` for a
consumer, and no consumer runs these tests. The cost is that `cargo test` on the packaged crate no longer
compiles. The rival, publishing that vocabulary so the
tests could leave, falls to `design@model@model-facade`, under which nothing becomes public for a test.

### The library code of the checker's tools asks git only through the `git` crate `##checker-asks-git-through-the-crate`

The library code of `check`, of `model`, of `query`, of `transcript` and of `create` starts no git process of its own: every
question one asks git is a function of the `git` crate, called by the code that gathers what a run reads or prints a
listing, never by a check, per `design@check@model-then-checks`. So the set of things the checker's tools
ask git is the crate's, auditable in one read per `design@git@git-is-asked-through-one-module`,
and the environment the crate sets, `design@git@repository-variables-dropped` and
`design@git@index-file-variable-kept`, reaches every question the checker's verdict depends on,
which `goal@documentation-stays-consistent` needs. `transcript`'s one question moves no verdict: it holds to the same crate, which
`design@knowledge-architect@git-crate` makes the wrapper of git for these crates, so the one read covers its question too; that no tool needs a wrapper of git of its own is argued by no head, which
`issue@git@whom-the-git-library-serves-and-why-no-tool-wraps-git-have-no-argued-head` holds. A test of the checker may run git itself to build
its fixture.

### What a run reads of a project is a crate of its own, which the checks depend on `##model-crate`

`knowledge-architect-model`, in crates/model, holds the manifest, the walk, the parse, the entity table,
phases 1 to 3 and the resolver, and `check` depends on it by path and by exact version, per
`design@knowledge-architect@version-lockstep`. A tool over the record needs the model and at most
phases 1 to 3, never the last phase: `id` and `worklist` run them and no check, and `show` runs no phase and
reads the resolver. A writer's gate is these phases; `create`, which also ends as `check --fix` does, sits above `check`, per
`design@knowledge-architect@create-crate`. Phases 1 to 3 say whether the model can be trusted, not whether the content
conforms. Every check can be argued to bear on the
answers a tool reads, and the line between them is how far: a slug defined twice makes the entity table
wrong, so it is the model's, where a reference to something missing or a bare id has little effect on
them, so it is a check.

The boundary is crossed by some changes and not by all: of the commits that changed the checker's
source while it was one crate, crates/core/src, some touched the model's files alone and some the
checks alone, as this command counts on any revision whose history holds that directory, printing the
commits that touched the model alone, the checks alone, both, and neither:

```sh
git log --format=%H <revision> -- crates/core/src | while read h; do
  f=$(git show --name-only --format= "$h" -- crates/core/src)
  m=$(echo "$f" | grep -cE 'src/(manifest|walk|survey|scan|document|entity|records|model|index|finding|git)\.rs|src/source/')
  c=$(echo "$f" | grep -c 'src/check/')
  echo "$m $c"
done | awk '{ if ($1 && $2) b++; else if ($1) m++; else if ($2) c++; else n++ } END { print m, c, b, n }'
```

**A changelog is read by the model and judged by the checks.** Where the manifest declares
`[changelog]`, `model` reads which Components hold a changelog, through `cargo-reader`, parses each
crate's changelog, per `design@model@changelog-entry-categories`, and renders the preamble, per
`design@check@category-order-in-preamble`, and the assembled changelog, per
`design@model@assembled-changelog-layout`, and raises no finding over any of it: a line its parse
cannot read, and a `Cargo.toml` it cannot use, refused by `cargo-reader` or kept out by a `[walk]`
row, are recorded with their reason, never a failure of the model's build, so a parent tree of
`commits` assembles over them, where a parent that fails to assemble serves as no parent, per
`issue@check@a-parent-tree-that-cannot-be-assembled-serves-as-no-parent`. Nothing else in the model
depends on a changelog's content, so every changelog finding is a check of `check`'s last phase,
except a declaration of the table that the model refuses, where the manifest is resolved or where
it lists the generated paths, as for any declaration, per
`design@model@assembled-path-taken-by-no-other-file`. The nearest rival, a changelog's structural findings
raised in phases 1 to 3, would stop `id` and `worklist` of `query`, which need those phases to pass,
over one misspelt category.

It serves
`goal@documentation-has-a-structure-and-a-model`, which asks for a model that
reports no breach of a rule on what a document says and lets a tool tell whether what it read is complete and
right, and `goal@documents-render-as-a-linked-site`, whose site is built from
what each reference names. The nearest rival
is `rejected@knowledge-architect@model-inside-the-checker`.

Against the default criteria of a Component, `skill@knowledge-architect-component-creation@component-criteria`: its one purpose, what a run reads of a project,
pays because every tool over the record needs it and none of them needs the checks. Its interface,
the facade of `design@model@model-facade`, changes on its own when the manifest, the walk or the
entity table changes, and stays as it is when a check is added or reworded, as the command above
counts. Its own tests are the unit tests beside the parse, the walk and the resolver, which pays because a
change of how a form is read is judged with no check built. It takes the
decisions of one domain, what a document of the record is and how it is read, in
`register@model@design`, which pays because every tool over the record reads one definition of a
document there, and a tool that wants a form read otherwise meets the decision it would change. Of the signals of `skill@knowledge-architect-component-creation@split-signals`: it depends on `git` and `cargo-reader`; `check`, `query`,
`create` and `cli` depend on it; and `testing` dev-depends on it, with no cycle; a change that crosses its boundary, a form the model
reads and a check judges, is one of the four classes the command counts, and the commits that
touched one side alone are the reason the boundary is there.

### The checks, and the commands that run the checker, are a crate of their own, between the model and the binary `##check-crate`

`knowledge-architect-check`, in crates/check, reports each breach of the rules it holds for every
project and of those a project declares, and keeps what it generates current. It holds every check
of the last phase, the logic of the commands that run the checker or install the workflow behind a
typed API, and what an extension is written against, per
`design@check@an-extension-plugs-in-through-phased-hooks`. Why the install sits here is
`design@knowledge-architect@install-beside-the-installed-file-check`. It depends on `model`, `git`,
`cargo-reader` and `agent-skills` by path and by exact version, per `design@knowledge-architect@version-lockstep`;
`create` and `testing` depend on it, and `cli` re-exports what a consumer needs of it, per
`design@knowledge-architect@the-binary-crate-keeps-the-package-name`. It serves
`goal@documentation-stays-consistent`, under which conformance is established
by running the checker, so every command that judges a tree, `check`, `commits` and the end of `init` and of `new-component`, runs these checks from one library; and
`goal@projects-add-their-own-checks`, under which a project's own checks run
and report with the checker's own, so the checks are a library that a binary registering an
extension links.

Two rivals lost. The checks inside the binary's crate, `cli`, form a cycle: `create` ends `init`
and `new-component` as `check --fix` ends, per `design@knowledge-architect@create-crate`, and `cli`
depends on `create`, as `rejected@knowledge-architect@single-crate` says of any library kept with
the binary once the commands span crates. The checks in one crate with the model put every check
into the build of a tool over the record, such as `query`, which depends on nothing of the checks,
per `design@knowledge-architect@model-crate` and `design@query@query-depends-on-no-check`.

Against the default criteria of a Component, `skill@knowledge-architect-component-creation@component-criteria`: its one purpose, judging a project's documents
against the rules, pays because every command that judges a tree runs one library, and the
install is the side domain that writes what that judgement compares. Its interface, the typed
commands and what an extension is written against, changes on its own when a rule or a hook of
an extension changes, and stays as it is when the parse of a form changes and the rule does not,
which the model absorbs. Its own tests are the unit tests beside each check, beside the mock
projects' tests in `testing`, which pays because a rule changed is judged at its own check, apart
from the run over a whole project that the mock projects judge. It takes the decisions of one
domain, the rules a document is held to, in `register@check@design`, which pays because a rule is
read beside the other rules it must not contradict, apart from how a form is parsed. Of the signals of `skill@knowledge-architect-component-creation@split-signals`: it depends on `model`, `git`,
`cargo-reader` and `agent-skills`, `create`, `testing` and `cli` depend on it, and no cycle forms; the
many-dependencies signal does not prevail, since each edge is one the checks need wherever they
sit: they judge what the model reads, ask git through its crate and compare the installed text, the
commands it holds refuse a foreign build by a package name read through the crate that reads Cargo,
and
`create`, `testing` and `cli` each run them; a split of the
checks from the commands that run them would have every new command cross the new boundary, and a
split of the install would add a crate that depends on `model` and `agent-skills` for a side domain.

### The install of the workflow sits in `check`, beside the check of the installed files `##install-beside-the-installed-file-check`

The logic of `install-agent-skills` sits in `check` because it writes exactly the files the last
phase compares byte for byte with what the build ships, per
`design@check@installed-files-compared-by-bytes`. Both take that set from one function,
`shipped(manifest)` in `path@check@src/agents.rs`, so the files written and the files compared
cannot differ. The rival, the install inside `agent-skills`, makes
that crate depend on `model` for the manifest, while `model` dev-depends on it, a cycle that
`design@agent-skills@shared-test-component` avoids even among dev-dependencies.

### Git is wrapped by a crate of its own rather than by a module of the checker `##git-crate`

`knowledge-architect-git`, in crates/git, wraps git for the checker's tools: `check`, `model`,
`query`, `transcript` and `create` depend on it by path and by exact version, per
`design@knowledge-architect@version-lockstep`, and ask git through it alone, per
`design@knowledge-architect@checker-asks-git-through-the-crate`; `cli` depends on it the same way,
for the crate's directory and package name, which it compiles in. The crate's interface changes for reasons of its
own: a git question or a git version that another tool needs and the checker does not, as a tool
that rewrites a branch's history would, which
`issue@knowledge-architect@no-published-command-rewrites-a-branch-s-history` holds as unbuilt. It
takes decisions of its own, `register@git@design`. It is one unit with one purpose, the
direction `goal@projects-are-split-into-modular-units` gives the parts of a
project. Whom the crate serves beyond these crates, and that no tool needs a wrapper of git of its
own, are argued by no head, which
`issue@git@whom-the-git-library-serves-and-why-no-tool-wraps-git-have-no-argued-head` holds. The nearest rival, the checker's git
module made public, puts the checker's own dependencies into the build of every tool that needs
git: `rejected@knowledge-architect@git-module-made-public`.

Against the default criteria of a Component, `skill@knowledge-architect-component-creation@component-criteria`: its one purpose, asking git in git's own terms
for the checker's tools, pays because the environment it sets reaches every question the checker's
verdict depends on, per `design@knowledge-architect@checker-asks-git-through-the-crate`. Its
interface changes with git, as a floor on git's version, `design@git@git-floor-for-commit-trees`,
or an operation in git's terms a tool needs, per
`design@git@an-operation-in-git-s-terms-is-the-library-s`, and stays as it is when a check or the
model changes. Its own tests sit beside its one module, `path@git@src/git.rs`, and the checker's
tests over scratch repositories exercise it too, which pays because a change of git's behaviour, or
of the floor on its version, is caught in the one crate that asks git. It takes the decisions of one
domain, how git is asked, in `register@git@design`, which pays because the environment and the
version floor every question needs are decided once, not by each tool that asks git. Of the signals
of `skill@knowledge-architect-component-creation@split-signals`: it depends on no crate of the
workspace, per `design@git@the-library-brings-no-parse-of-the-model-into-a-tool-s-build`,
and each crate of the checker's tools depends on it, so no cycle forms; a new question crosses its
boundary as a function on one side and its call on the other, and a change of git itself changes
this crate alone.

### Cargo is read by a crate of its own rather than by a module of the model `##cargo-reader-crate`

`knowledge-architect-cargo-reader`, in crates/cargo-reader, reads what the tools of
knowledge-architect need of Cargo: the facts of a `Cargo.toml`, and the run and the output of
`cargo metadata`. The tools read Cargo because the project serves Rust projects, whose packages
Cargo describes, per `goal@serves-one-kind-of-project`. `check` depends on it by path and by exact
version, per `design@knowledge-architect@version-lockstep`, for the package name that
`design@check@a-foreign-build-is-refused` compares, `model` depends on it the same way, for the
changelog crates a Component's `Cargo.toml` decides, per
`design@model@changelog-crates-are-listed-or-published`, and `cli` depends on it the same way, for
the crate's directory and package name, which it compiles in, and `query` depends on it the same
way, for the resolved graph of a consumer whose dependencies' changelogs `klarch changelog` reads. The other tools read Cargo through it, per
`design@knowledge-architect@tools-read-cargo-through-the-crate`. It is one unit with one purpose,
the direction `goal@projects-are-split-into-modular-units` gives the parts of a project. The
nearest rival, a module of `model`, gives the model a second reason to change, Cargo's formats
beside the forms of a project's documents: `rejected@knowledge-architect@cargo-read-in-model`.

Against the default criteria of a Component, `skill@knowledge-architect-component-creation@component-criteria`: its one purpose, reading
what the tools need of Cargo, pays because Cargo's formats then change in one crate, which the
tools call. Its interface, a typed read of a `Cargo.toml` and of `cargo metadata`'s output, changes
on its own when Cargo's formats or the facts the tools read change, and stays as it is when a check
or a command changes. Its own tests are its unit tests over fixture manifests and a fixture output,
beside `path@cargo-reader@tests/this_repository.rs` over this repository's own crates and
`path@cargo-reader@tests/cargo_variable.rs` over the Cargo the variable `CARGO` names, which pays
because a read of Cargo is judged with no check built. It takes the decisions of one domain, how
the tools read Cargo, in `register@cargo-reader@design`, which pays because what a failure of Cargo
gives and whether a default of Cargo's is applied are decided once, not by each tool that reads
Cargo. Of the signals of `skill@knowledge-architect-component-creation@split-signals`: it depends
on no crate of the workspace, and `check`, `model`, `cli` and `query` depend on it, so no cycle forms; the split
adds one dependency per crate that reads Cargo, on this crate, where the module of `model` adds
none, since `check`, `cli` and `query` already depend on `model`, and that signal does not prevail, since
every such edge ends at a crate that depends on no other crate of the workspace, so it adds no path
between two of them and a new reader adds one edge alone; a new fact a
check or a command reads crosses its boundary as a function on one side and its call on the other,
and a change of Cargo's formats changes this crate alone.

### The library code of the published crates reads a `Cargo.toml` and the output of `cargo metadata` only through `cargo-reader` `##tools-read-cargo-through-the-crate`

No published crate but `cargo-reader` parses a `Cargo.toml` or runs `cargo metadata` in its library
code: every fact a tool needs of either is a function of
`design@knowledge-architect@cargo-reader-crate`, so a change of either format, or of how a fact is
read from it, changes that crate alone, and `register@cargo-reader@design` decides once what a
failure of Cargo gives and whether a default of Cargo's is applied. The nearest rival, a crate
keeping its own read of the fact it needs, gives each format as many readers as there are tools, each deciding those two questions apart.

The rule names these two formats alone. `gates` and `mutate` run Cargo as the commands of a
project's gates and mutations, and `gates` reads the lines Cargo prints, which no tool needs as a
fact of a package; a test, the maintenance tool and the release workflow may read Cargo for their
own assertions.

### The commands that read a project's record, or the changelogs of its dependencies, and run no check are a crate of their own `##query-crate`

`knowledge-architect-query`, in crates/query, holds the logic of `show`, `issues`, `tripwires`, `anchors`, `id` and `worklist`,
which read the project's record, and of `changelog`, which reads the changelogs of the project's dependencies in the
sources cargo fetched, and depends on `model`, on `git` for the last column of `issues` and for what `worklist --since`
asks of a commit, and on `cargo-reader` for the resolved graph `changelog` reads, by path and by exact version, per
`design@knowledge-architect@version-lockstep`. They need the model and at most phases 1 to 3, per
`design@knowledge-architect@model-crate`, and the commands over the project's record share one design, the record, the graph and the exchange with agents, for
`goal@tasks-a-tool-does-better-are-the-tool-s`, which reaches searching what a project holds, and
`goal@records-reach-their-reader`, under which a session that changes a recorded item can list what to read again.
`changelog` serves `goal@generic-tools-and-procedures-are-shipped`, under which a pin move's reading of the versions it
crosses is done by a tool: it reads any dependency whose changelogs follow the model, with the parse and the rendering of
`model` and the run of Cargo of `cargo-reader`, so what it holds of its own is the selection of the crates, the range and
the run's flags, per `register@query@design`. It is a command of `klarch`, per
`design@knowledge-architect@one-program-for-the-tools`, and a pin move runs the binary the project pinned, which links
the model. `cli` depends on it. `model`, the command, stays in `check`, since it calls each extension's dump hook. The rule that this crate
depends on nothing of the checks is its own, `design@query@query-depends-on-no-check`. The nearest rival, these commands left in
`check`, puts every check into the build of a tool over the record.

Against the default criteria of a Component, `skill@knowledge-architect-component-creation@component-criteria`: its one purpose, answering a question about the
record without judging it, pays because those commands then build no check. Its interface, a typed
function per command, changes on its own when a listing or the record search changes, and stays
as it is when a check changes. Its own tests are the unit tests beside `show`, `id`, the record
search and `changelog`, and `issues`, `tripwires` and `anchors`, which have none, are tested through the binary, by
`path@testing@tests/binary.rs` and `path@cli@tests/fixture_pin.rs`, as `changelog` is by
`path@testing@tests/changelog_command.rs` over a consumer's graph: a command that reads the record
is judged with no check built, and the three listings without unit tests are a cost accepted, since
each prints rows the binary's tests read whole. It takes the decisions of one domain, what the
commands that read the record answer and how the record search packs its work, in
`register@query@design`, which pays because the reading of the record by its entries and their
references, which every command over it shares, is decided once; and a small side domain, which crates of a
consumer's graph `changelog` reads and how it runs Cargo, beside it. That side domain is a second reason to change, a
change of the selection or of the flags touching `changelog` alone, which this crate holds rather than a crate of its
own since the command is thin: the parse, the rendering and the run of Cargo are `model`'s and `cargo-reader`'s, and
a crate of its own would hold one function and the decisions of the subject of `register@query@design` on it. Of the signals of `skill@knowledge-architect-component-creation@split-signals`: it depends on
`model`, `git` and `cargo-reader`, `cli` depends on it, and no cycle forms; the listings and the record search
could be cut apart, but both read the record by its entries and their references, so a change of
that reading would cross the new boundary; `changelog` could be cut out with no new dependency between crates, and
is kept while it is the one command over a consumer's dependencies, a weighing a second such command reopens.

### The reader of the harness's transcripts is a crate of its own, which `cli` depends on `##transcript-crate`

`knowledge-architect-transcript`, in crates/transcript, depends on `git` alone, by path and by exact version, for the main
worktree's path, and takes the project's root from its caller. It changes when the harness's format does, a reason the checks do
not share, and imports nothing of them. `cli` depends on it, and offers the command, per `design@knowledge-architect@cli-crate` and `design@knowledge-architect@one-program-for-the-tools`. It serves `goal@tasks-a-tool-does-better-are-the-tool-s`, which reaches searching what a project's past sessions said.
The nearest rival, a module of `check`, ties a change of that format to the checker's crate for no shared design.

Against the default criteria of a Component, `skill@knowledge-architect-component-creation@component-criteria`: its one purpose, reading the harness's
transcripts, pays because the reader then changes with the harness's format alone. Its interface,
the command's function, which takes the project's root, per
`design@transcript@transcript-command-reads-any-project`, changes on its own when a harness's
format changes, a reason no other crate shares. Its own tests are the unit tests beside its reader, its command
and its kinds, which pays because a harness's new format is judged with none of the checker built.
It takes the decisions of one domain, how a transcript is read, in `register@transcript@design`,
which pays because what the reader assumes of a harness's format, which no other crate needs, is
read where that format changes. Of
the signals of `skill@knowledge-architect-component-creation@split-signals`: it depends on `git` alone and `cli` on it, with no cycle; an option the command
gains crosses into `cli`'s declaration, the cost every command pays under
`design@cli@command-parsing-home`, and a format change crosses nothing.

### Creating a project, or a Component in one, is a crate of its own, above the checks `##create-crate`

`knowledge-architect-create`, in crates/create, holds `init`, `new-component` and `init --rust`, and depends on `check`, since
each run inside a worktree ends as `check --fix` ends, on `model`, `git`, and `agent-skills` for the snippets it writes, by path and by exact
version. `cli` depends on it. It has a purpose and a design of its own, per `goal@projects-are-split-into-modular-units`, which directs a project into units that each serve one purpose: a project is created, or a Component added to one, by one command, per `design@create@init-command` and `design@create@component-command`. It serves `goal@every-target-project-can-adopt-it`, under which a new target project, which adopts knowledge-architect from its first commit, is served first. The cost is what `check` publishes for it, under
`design@check@the-facade-publishes-what-a-consumer-needs`. The nearest rival keeps it in `check`, whose interface then changes for
what a new project holds.

Against the default criteria of a Component, `skill@knowledge-architect-component-creation@component-criteria`: its one purpose, writing what a new project or a
new Component holds, pays because a new target project is served from its first commit by one
command. Its interface, the functions of `init`, `new-component` and `init --rust`, changes on its
own when what a new project holds changes, and stays as it is when a check's logic changes. Its own
tests are the unit tests beside its writer, and `path@cli@tests/init.rs` drives the binary over the
projects it writes, which pays because what a new project holds is judged by the check that ends
every `init`. It takes the decisions of one domain, what a project is created with, in
`register@create@design`, which pays because what every new project holds is decided in one home,
apart from the rules that later judge it. Of the signals of `skill@knowledge-architect-component-creation@split-signals`: it depends on `check`, `model`, `git` and
`agent-skills`, each for a part of what it writes or of how its run ends, and no crate below it
depends on it, so no cycle forms; a document every project comes to owe changes the checks and what
this crate writes together, the one change the goals predict that crosses, and the snippets and the
manifest it writes change alone.

### The binary and the parsing of its commands are a crate above every crate that contributes a command `##cli-crate`

`cli` holds the binary `klarch`, the declarations and the dispatch of its commands, and pulls each command's logic from
the crate that holds it, per `design@cli@command-parsing-home`; a project names this one package for what it builds, per
`design@knowledge-architect@the-binary-crate-keeps-the-package-name`. A commands module in a crate that contributes a command would form a cycle with every other
such crate that depends on it, so the module sits above them all, per
`design@agent-skills@top-level-binary-crate`. A frontend that is no command line depends on the crates below it, with no
parser in them. `cli` flattens no command of `gates`,
per `design@knowledge-architect@build-or-test-tools-outside-klarch` and
`rejected@knowledge-architect@gates-command-of-the-checker`. The rival, the library and the binary as one crate, saves no
dependency once the commands span crates: `rejected@knowledge-architect@single-crate`.

Against the default criteria of a Component, `skill@knowledge-architect-component-creation@component-criteria`: its one purpose, the program's command line, pays
because each frontend then pulls the logic from the crates below with no parser in them. Its
interface, the commands' declarations and their dispatch, per
`design@cli@the-commands-are-a-library-module`, changes on its own when a command's flags change,
and stays as it is when a command's logic changes in the crate that holds it. Its own tests are
`path@cli@tests/init.rs`, `path@cli@tests/fixture_pin.rs` and `path@cli@tests/public_paths.rs`,
with the unit tests of its parsing, which pays because a command line is judged by running the
binary, which this crate alone builds. It takes the decisions of one domain, how the command line is
built, in `register@cli@design`, which pays because the conventions every command's flags follow
are decided once, not in each crate that contributes a command. Of the signals of `skill@knowledge-architect-component-creation@split-signals`: it depends on
every crate that contributes a command, the many-dependencies signal, which a crate above them all
has by construction and which keeps the graph free of the cycle its rival forms; every new command
crosses its boundary, touching the crate of its logic and this one, the cost
`design@cli@command-parsing-home` accepts against `rejected@cli@each-crate-parses-its-commands`, and a
change of a command's logic alone crosses nothing.

### Every tool of knowledge-architect that a target project runs is a command of `klarch`, but one whose result needs the project's build or its tests `##one-program-for-the-tools`

`klarch` is the one program through which a target project runs the tools of knowledge-architect:
the checks, the listings of the record and its search, the reader of the transcripts and
`changelog` are its commands, and a tool added later is one more, but for
`design@knowledge-architect@build-or-test-tools-outside-klarch`. It serves
`goal@adoption-is-easy`, under which a person or an agent finds what to do where they already
look for it: one program's `--help` lists every tool, where a program per tool puts more
executables to find and to tell apart, a prefix on each name avoiding a collision only by becoming a
set of subcommands that no one `--help` lists.

The fact that defeats the nearest rival, one program per tool, such as a binary of its own for the
transcripts, `rejected@knowledge-architect@one-program-per-tool`: a command of `klarch` reaches every target project by its pin move alone. Every binary
that offers the checker flattens `cli::Command`, per `design@cli@the-commands-are-a-library-module`,
and a Rust project's maintenance crate offers it as one subcommand, `klarch`, as the main its setup
shows does, `path@agent-skills@snippets/xtask-main.rs`; a tool beside it reaches a project only once
that project adds a subcommand to the main of its maintenance crate, or installs a second program,
a change per tool in every project. The refusals a binary owes before any command, of a build from
another checkout and of a version other than the pin, per `design@check@a-foreign-build-is-refused`
and `design@check@installed-binary-version-check`, are then made once, in one program.

In a Rust project, `cargo klarch` runs `klarch` as a subcommand of the maintenance crate's one
binary, whose `--help` lists it beside the gates and the hand mutation, so the argument from
`goal@adoption-is-easy` holds there for those tools too, and the reach by the pin move is what
places a tool in `klarch` rather than beside it. Each tool adds to the build of `klarch`, which a
pin move rebuilds in release mode: a cost not measured.

### A tool whose result does not exist without running the project's build or its tests is no command of `klarch` `##build-or-test-tools-outside-klarch`

Such a tool is a library that a project's maintenance crate calls, as the gates runner and the hand
mutation are, per `design@knowledge-architect@gates-crate` and
`design@knowledge-architect@mutation-command-host`. A command that runs a command its caller names
on the invocation, whose result exists without that run, may be a command of `klarch`: a command
given its test command by its caller is one whose result exists without that run, over a reading
that counts it as running the tests, which no goal ranks: the owner's ranking. The criterion's
wording, a result that does not exist without the run, over a tool that runs the project's build or
its tests, which places every tool the same way and which no goal ranks: the session's ranking.
The owner reported being unsure of the criterion.

The fact that defeats the nearest rival, a `gates` command of `klarch`,
`rejected@knowledge-architect@gates-command-of-the-checker`: `klarch` locates the manifest and
refuses a version other than the pin before it dispatches any command but `init`, per
`design@check@installed-binary-version-check`, and a manifest that is no TOML refuses the locate
itself (`Manifest::find` in `path@model@src/manifest.rs`), each with exit 2. Hosted there, the gates
and the hand mutation would not run in a checkout in that state, where the gates are what report
it, beside the build, the lints and the tests. Neither tool needs the checker:
`cargo tree -e normal -p knowledge-architect-gates` and the same for `knowledge-architect-mutate`
list `clap` alone.

### The harness an extension's tests need is a published crate of its own `##testing-crate`

`knowledge-architect-testing`, in crates/testing, publishes what an extension's tests need, since a project tests its extension as `check` tests
its own checks, per `goal@projects-add-their-own-checks`. It depends on `check`, by path and by exact version. An extension's tests add it
to their dev-dependencies, and no crate of the workspace depends on it, per
`design@knowledge-architect@no-crate-depends-on-testing`.
The owner chose the published crate over `rejected@knowledge-architect@harness-kept-in-check`, which no goal ranks, holding, with a hedge,
that an extension's tests should pull the harness separately, which seemed more natural to the owner; it costs each extension's tests one more dependency, and the crate one first publish.

Against the default criteria of a Component, `skill@knowledge-architect-component-creation@component-criteria`: its one purpose, the means an extension's tests
and this repository's integrated tests share to run the checks over a project, pays because a
fixture is then written once, per `design@knowledge-architect@mock-projects-in-one-crate`. Its
interface, the harness that re-exports `check`'s module `run`, changes on its own when the means a
test uses change, and stays as it is when a check changes. Its own tests are those of its `tests/`,
the mock projects' among them, which pays because a run over a whole project, whose fixtures no
crate below holds, is judged in one place. It takes the decisions of one domain, where a test of the
program sits, in `register@testing@design`, which pays because a session that adds a test reads
there which crate the test belongs to. Of the signals of `skill@knowledge-architect-component-creation@split-signals`: it depends on `check` alone, and no crate
depends on it, per `design@knowledge-architect@no-crate-depends-on-testing`, so no cycle forms, its
dev-dependencies included; a split of the published harness from the unshipped tests would have the
tests depend on the harness, a dependency between the parts, for two parts that change together when
the means of running over a project changes.

### No crate of the workspace depends on `testing`, a dev-dependency included `##no-crate-depends-on-testing`

`path@testing@tests/dependency_rules.rs` holds that no crate of the workspace names `knowledge-architect-testing`.
The unshipped tests of `testing` dev-depend on `cli`, `model`, `agent-skills` and `gates`, by path alone, which publishing drops, per
`path@agent-skills@docs/grounding/crate-boundaries.md`, so the graph holds no cycle, dev-dependencies included, as `design@agent-skills@shared-test-component` asks. So where a test of
the binary sits, `design@testing@binary-tests-in-testing`, is what this direction rests on.
The nearest rival, `cli` depending on `testing` to offer the harness under its own paths, makes a cycle with the tests of `testing` that use `cli`.

### This repository's mock projects and the tests over them sit in one crate, not in the crates they test `##mock-projects-in-one-crate`

`testing`'s `tests/` holds the mock projects and the tests of `klarch`'s crates that need the shared means of running over a project, the mock projects themselves among those means, and no crate's test loads a project kept in another crate. A crate's own test may keep a small project of its own. The owner's argument, stated with a hedge, is that integrated tests moved out of
the unit tests, and sometimes out of the crates, test the public API, per `design@agent-skills@integrated-test-through-public-api`, and that one crate might keep others from duplicating fixtures or reaching into another's, the shape of `design@agent-skills@shared-test-component`. No package ships them, per
`design@knowledge-architect@package-include-whitelist`. The nearest rival, the mock tests kept as a unit-test module of each crate, reads internals a consumer cannot, and needs either a copy of each mock or a path into another crate.

### A typed command prints as it works and returns its exit code, rather than data for its caller to print `##a-typed-command-prints-and-returns-its-code`

Each command's function, in `commands` and in the crates `query`, `transcript` and `create`, takes the domain's types, prints, and returns `Result<ExitCode, String>`. The session chose
this over a function that returns data for `cli` to print and map to a code, which no goal ranks; the owner approved it.
Printing stays where the data is defined. The rival meets a frontend that is no command line whole, and costs a rewrite of
the printing sites, some inside a write loop, with the order of what `check --fix` lists at risk. The cost of the choice:
such a frontend names no clap type, and receives stdout, and a process that ends on a closed stdout. A command can return
data later, one at a time, which `issue@knowledge-architect@a-typed-command-prints-and-exits-rather-than-returning-data` records on the
owner's word.

### A crate of commands that may not depend on the checks holds a copy of the writer to stdout, rather than a crate of its own holding it `##a-copy-of-the-writer-per-crate`

A typed command prints, per `design@knowledge-architect@a-typed-command-prints-and-returns-its-code`, so each crate of commands needs what
ends a run with exit 2 on a closed stdout, per `design@cli@exit-code-ladder`. `query` and `transcript` may depend on nothing of the checks, per `design@query@query-depends-on-no-check` and `design@knowledge-architect@transcript-crate`, and the one crate
below both is `git`, which `design@git@an-operation-in-git-s-terms-is-the-library-s` keeps to operations stated in git's own terms. So `check`, `query` and `transcript` each hold the writer, and `create`, which
depends on `check`, a macro over `check`'s. The session chose this over a crate of its own for that one function, which no goal ranks; the owner approved it. The
rival holds one home at the fixed cost of a published crate, for a name no plan proposed; the component-creation skill's default, printing in the
Component that defines the data, leans against it by a default, not a rule. The cost of the choice is one reason at three sites, which a test per copy holds. The copies leave with the last command that returns data, per
`issue@knowledge-architect@a-typed-command-prints-and-exits-rather-than-returning-data`.

### The gates runner is a published library, and a project keeps a small binary of its own `##gates-crate`

The runner is the package knowledge-architect-gates. A project's maintenance crate, a crate named
xtask run through a cargo alias, which every Rust target project has, per
`design@agent-skills@maintenance-crate-ask`, hands it the project root, its gate list and the
flags it parsed. How the gates run is `register@gates@design`. The runner is, almost line for line, the gates code thaum holds at its commit e98e296, as a comparison of
`git -C <thaum checkout> show e98e296:tools/xtask/src/gates.rs` with this crate shows. It serves
`goal@generic-tools-and-procedures-are-shipped`, under which the generic part
of a tool that knowledge-architect's owner has taken in is shipped so that it serves each target
project that carries out its activity: the runner is the generic part of a project's gates, and a project
adopting the workflow gets gates refined over two projects instead of writing its own. A `gates` command of
`klarch` lost: it would make that binary run cargo, the linter and the tests, and a tool whose
result does not exist without running the project's build or its tests is no command of `klarch`,
per `design@knowledge-architect@build-or-test-tools-outside-klarch`. A published binary configured by a file lost because it leaves the project no place for its
other repeated tasks, and adds a configuration format a list in Rust does not need.

The designs this decision did not keep: `rejected@knowledge-architect@gates-command-of-the-checker`,
`rejected@knowledge-architect@gates-binary-configured-by-file` and
`rejected@knowledge-architect@each-project-writes-its-runner`.

Against the default criteria of a Component, `skill@knowledge-architect-component-creation@component-criteria`: its one purpose, running a project's merge gates,
pays because each project then keeps its list and nothing of the runner. Its interface, the runner a
maintenance crate calls with its root, its gate list and its flags, the flags themselves included,
per `design@gates@the-library-owns-the-flags`, changes on its own when how a gate runs changes, and
stays as it is when the checker changes. Its own tests are the unit tests beside the runner, and
`path@xtask@tests/gates_bin.rs` drives this repository's binary over it, which pays because the
runner is judged apart from any project's list of gates. It takes the decisions of one domain, how
the gates run, in `register@gates@design`, which pays because a project that adopts the runner reads
how a gate runs with none of the checker's rules. Of the signals of `skill@knowledge-architect-component-creation@split-signals`: it depends on no
crate of the workspace, so no cycle forms; a gate a project adds changes that project's list alone,
per `design@gates@a-project-holds-its-gate-list`, and what of a gate's behaviour a project may keep
in its own code is `issue@gates@no-head-argues-when-a-project-s-copy-of-a-gate-behaviour-goes`.

### The hand mutation is a published crate of its own, which a project's maintenance crate depends on, and no crate of the checker or the gates links `##mutation-command-host`

The hand mutation is the package `knowledge-architect-mutate`, the Component `mutate`, in
crates/mutate. A project's maintenance crate depends on it, pinned as
`design@agent-skills@xtask-pins-checker` says, and exposes it as `cargo x mutate`; this repository's xtask does
the same. The crate takes the project's root from its caller, so it links neither the checker nor
the gates library, and neither of them links it.

The maintenance crate holds the project's repeated tasks beside its gates, per
`design@agent-skills@xtask-pins-checker`, and every Rust target project has one. The gates library
runs a project's merge gates, per `design@knowledge-architect@gates-crate`, and a mutation is no gate: hosted
there, every user of the gates would build the mutation code, `rejected@knowledge-architect@gates-library-hosts-the-mutation`.
`klarch` is no host either: the hand mutation's result does not exist without running the
project's tests, so it is no command of `klarch`, per
`design@knowledge-architect@build-or-test-tools-outside-klarch`, as the gates are not. A crate of its
own stands on these two facts. It serves `goal@generic-tools-and-procedures-are-shipped`,
whose generic part ships as a published crate. It costs one more crate in the
publish order, after the gates library and before `cli`, per `design@knowledge-architect@partial-publish-rerun`.

Against the default criteria of a Component, `skill@knowledge-architect-component-creation@component-criteria`: its one purpose, the hand mutation, one mutation a
session writes, per `design@mutate@mutation-command`, pays because a project's maintenance crate
then adds it with one dependency. Its interface, the command's function, which takes the project's
root, changes on its own when how a run mutates, gives its verdict or restores changes, and stays as
it is when the checker or the gates change. Its own tests are `path@mutate@tests/harness.rs` and
`path@mutate@tests/modes.rs`, with its unit tests, which pays because a run is judged apart from the
maintenance crates that call it. It takes the decisions of one domain, how a mutation runs, in
`register@mutate@design`, which pays because the restore a run owes, whose failure would lose a
project's content, is decided in one home. Of the signals
of `skill@knowledge-architect-component-creation@split-signals`: it depends on no crate of the workspace, the maintenance crate depends on it, and no cycle
forms; the changes the goals predict, a mode of the run or a way to restore, stay inside it.

### This repository's maintenance commands are a crate of their own, never published, apart from the published program `##xtask-crate`

tools/xtask is this repository's maintenance tool, run as `cargo x <command>`. It runs as commands
the tasks this repository's own instructions require, or whose procedure they fix, per
`design@xtask@a-local-task-is-the-maintenance-tool-s`: today `skill`, `transcript-kinds`, `gates` and `mutate`, whose list, and the flags
CI passes, are this repository's, while the published library defines its own flags and runs the
gates, per `design@knowledge-architect@gates-crate`; cargo's own `--locked`, which CI passes ahead of
the `x` alias, is cargo's.
It also hosts `mutate`, whose logic a published crate ships, per
`design@knowledge-architect@mutation-command-host`. It is the maintenance crate that knowledge-architect asks of every Rust target project, per
`design@agent-skills@maintenance-crate-ask`, which this repository, a target project, carries. It
depends on `cli`, `gates` and `mutate` by path alone, and is never published, so it carries none of
the files a published crate ships, per `design@knowledge-architect@package-include-whitelist`. It
serves `goal@generic-tools-and-procedures-are-shipped`, under which what is
particular to one project stays in that project: a task local to this repository is kept out of
what knowledge-architect ships.

The nearest rival puts these commands in the published program, as commands of `klarch`. Two
facts defeat it. The command line of `klarch` is offered by every adopting project's binary, and a
task local to this repository either finds nothing to work on in another project or ships this
repository's sources in every binary, as `rejected@xtask@source-view-in-the-checker` records of the
source view. And `gates` and `mutate` run the project's build or its tests, which no command of
`klarch` does, per `design@knowledge-architect@mutation-command-host`.

Against the default criteria of a Component, `skill@knowledge-architect-component-creation@component-criteria`: its one purpose, this repository's maintenance
tasks, holds several commands, which the skill admits for commands that share one purpose and one
design: each is a task this repository's instructions require or fix, per
`design@xtask@a-local-task-is-the-maintenance-tool-s`, in a module of its own, per
`design@xtask@one-module-per-subcommand`. Its interface, the command line of `cargo x`, changes on
its own when this repository's procedure changes, and stays as it is when the published program's
command line changes. Its own tests are those of its `tests/`, which pays because a task is judged
by running `cargo x` as this repository runs it, apart from the published program's tests. It takes
the decisions of one domain, how this repository is maintained, in `register@xtask@design`, which
pays because no adopting project reads those decisions, which stay out of every home it reads. Of the
signals of `skill@knowledge-architect-component-creation@split-signals`: it depends on `cli`, `gates` and `mutate` by path, and includes files of
`agent-skills` and `transcript` with `#[path]`, per `design@xtask@internals-included-not-exported`;
no crate depends on it, so no cycle forms; a task added changes its own module alone.

## 2. Naming, facades and what a package ships

### No Component's directory is named after the project, and a published crate's directory may differ from its package's name `##no-component-directory-named-after-the-project`

A Component is named by the basename of its directory, and the project root by the project's name,
per `design@model@components-carry-the-same-documents`, so a directory named `knowledge-architect`
would collide with the root: a run over a scratch project
laid out that way stopped in phase 1, reporting that the name "names 2 anchors". So a published
crate may sit in a directory named by what it does rather than by its package, crates/cli for the
package knowledge-architect. The cost: a reference says `cli` where cargo says
`-p knowledge-architect`.

The design this decision did not keep:
`rejected@knowledge-architect@crate-directory-named-after-project`.

### The package that holds the binary keeps the name `knowledge-architect`, whichever crate holds the checks `##the-binary-crate-keeps-the-package-name`

A project that runs the checker or writes an extension names this package alone of the checker's for what it builds: its dependency line, its `cargo install` and an extension's imports
all spell it, and an extension's tests add `knowledge-architect-testing`, per `design@knowledge-architect@testing-crate`. So `cli` has that name and keeps every path such a build names, re-exporting what the checks' crate holds, as
`design@check@the-facade-publishes-what-a-consumer-needs` lists, and the crate of the checks is `knowledge-architect-check`,
which such a project's build does not name.
The rival, a new name for the top-level crate, changes every project's dependency line and every extension's imports
to gain a name, and an installed setup snippet would change with them; a migration is its whole cost, per
`design@knowledge-architect@capability-cost-before-migration`, and the name buys a consumer no capability.

### The crates of the checker's tools are facades, those an extension is written against with role modules, and every other module is private `##api-facade`

`check` and `cli` hold what an extension is written against. Each crate root re-exports the nouns every consumer meets, and
role modules hold the rest, one per kind of use. Every other module is private. `model` has a facade of its own, per
`design@model@model-facade`. `query`, `transcript`, `create`, `git` and `cargo-reader` hold what no extension is written against, each crate root
re-exporting its typed functions, with no role module, and every module private by the same rule. `testing` holds what an extension's tests are written against, its crate root re-exporting `check`'s module `run`.

- **The public surface is read in one file**, the crate's lib.rs, and the role modules beside it. It is not computed from
  the implementation's module tree, so moving an item between files changes no public path, and is no library break under
  `design@knowledge-architect@versioning-policy`.
- **A `pub` item no consumer can reach is refused.** Each lib.rs carries `#![warn(unreachable_pub)]`, and the clippy gate
  runs with `-D warnings`, so an item is public only through the facade.
- **A public signature keeps its types public**, or the compiler reports it.

The design this decision did not keep: `rejected@knowledge-architect@module-tree-as-public-api`.

### Each published crate ships a whitelist of files `##package-include-whitelist`

Each crate under crates/ declares `include` in its Cargo.toml, listing its sources, its Cargo.toml,
its README, its license files and its CHANGELOG.md, and nothing else. Cargo adds the file `readme`
names, its CRATES-IO.md, whatever `include` says, per
`design@knowledge-architect@crates-io-page-file`, and the three files it generates for every
package, `.cargo_vcs_info.json`, `Cargo.lock` and `Cargo.toml.orig`;
`cargo package --list -p <crate>` re-takes it, and the release procedure runs it. A new directory is
shipped only once it is listed, so the test fixtures and the design documents never reach a package,
and their growth cannot push a package past the crates.io size limit. The cost, that `cargo test`
cannot run from a downloaded package, follows from `goal@every-target-project-can-adopt-it`, as the
last sentence states it: the tests and their fixtures are this repository's own. The license files
sit at the root and as copies
in each directory under crates/, because an `include` path cannot reach outside the package
directory; a crate's CHANGELOG.md is its own, no copy, per
`design@knowledge-architect@changelog-per-published-crate`. tools/xtask is never published, so it
carries none of these files. This keeps out of every package what is particular to this
repository, itself a target project, per `goal@every-target-project-can-adopt-it`: what
knowledge-architect provides holds nothing particular to one target project.

### A published crate's package holds the changelog of that crate's entries alone, never the whole project's `##changelog-per-published-crate`

Each changelog crate, per `design@model@changelog-crates-are-listed-or-published`, every crate
under crates/ here, holds a CHANGELOG.md in its directory, listed in its `include`, per
`design@check@changelog-include-check`, that holds that crate's entries alone: `Next release` first,
then each released version with an entry in that crate, per `design@model@absent-version-section`.
An entry goes to the crates that `design@knowledge-architect@entry-owning-component` names. The
changelog of the whole project is one file, CHANGELOG.md at the root, generated from the crates'
files, per `design@model@assembled-changelog-location`; no package holds it, and no second copy of
it exists.

Every crate can be consumed on its own: a project may depend on `git` or on `gates` and on no other
crate of this repository, and its reader reads the changelog of the crates it depends on. A
changelog shared by every crate gives that reader the entries of every crate, most of them about a
surface it never meets, and since no released section is ever removed, per
`design@knowledge-architect@changelog-section-fixed-at-release`, a shared file grows with every
release, in every package. The changelog model the checker reads, declared by `[changelog]`, per
`design@check@changelog-opt-in`, is offered to every adopting project, and most projects need to
publish and maintain changelogs, the owner reported, as a judgement of expected use. A project whose
published crates are each consumed on its own meets the first fact as this repository does, so the
model holds one changelog per published crate. This repository keeps its own changelogs in it,
which those checks then judge: kept out of the model, they would lose the checks of their shape and
of their versions.

The nearest rival is the incumbent of this shape: one changelog shared by every crate, copied into
each package, which keeps one file to write and gives each crate the whole history. It loses on the
two facts above, `rejected@knowledge-architect@shared-changelog-in-every-crate`. A copy of the
whole project's changelog in one package alone, the binary's, as its CHANGELOG.md or as a second
file beside it, keeps the crates' own files and loses on the second fact: it is a second copy of a
file that grows with every release, and the pin move does not read it, per
`design@knowledge-architect@changelog-the-pin-reads`. The cost: an entry that concerns several
crates is written once in each.

### A published crate's crates.io page is a short CRATES-IO.md that holds no reference, and its README stays repository-facing `##crates-io-page-file`

Each crate under crates/ names a CRATES-IO.md beside its README as its crates.io page, with
`readme = "CRATES-IO.md"` in its Cargo.toml. The page says what the crate is, how to install or use
it, and links, as absolute URLs on the main branch, to the crate's README in the repository and to
docs.rs. It restates no contract, so it cannot drift from the README, and it holds no reference:
crates.io renders a backticked span as code and resolves none, so a reference names nothing to the
page's reader, whether or not it resolves in the tree. The manifest enforces it, declaring every
crate's page by one glob at the level `all` of `[walk.citation-free]`, under which a reference is a
finding whether or not it resolves, per `design@check@citation-free-paths`.

The README stays the crate's home for how a user uses it, per `primer@where-knowledge-goes`, with
the references the checker resolves. The rival, a README rewritten for crates.io with its
repository-facing text moved elsewhere, lost: it moves the most text, it changes what a
Component's required README holds, and the README would lose its references, which the checker
resolves and crates.io renders as code that names nothing. Every published crate gets the page,
so the rule has no exception. This serves `goal@adoption-is-easy`: a person or an agent adopting
a crate who looks for it on crates.io finds there what to do with it, where its documentation is,
in plain words that name nothing the page cannot show.

### The checker carries the agent workflow and writes it into a project `##binary-bundles-workflow`

The skills, subagent definitions and primer of the agent workflow are embedded in the checker, and
a command of the checker writes them into a project, rendered for it. There is no plugin and no
marketplace. One artifact has one version, so the installed workflow is always the one the
project's pinned checker describes, per `design@knowledge-architect@version-lockstep`, and every
project holds the version it pinned, whatever another project on the same machine uses. Whether
the installed files match is checked like any other part of the tree, per `design@check@installed-files-compared-by-bytes`, rather than warned about. A project installs one thing, with
one command, which serves `goal@every-target-project-can-adopt-it`.

The design this decision did not keep:
`rejected@knowledge-architect@workflow-as-marketplace-plugin`.

## 3. Versions and releases

### Every crate carries one version, and so does the installed text `##version-lockstep`

`[workspace.package] version` is the version of every crate. The skills a checker installs are the
skills of that exact version, and `check` pins the agent-skills crate at it exactly. A project
therefore never runs a checker whose installed skills describe another version's commands, since a
binary of another version than its manifest pins refuses to run, per
`design@check@installed-binary-version-check`, which
is what lets a project pin one version and move when it chooses, per
`goal@every-target-project-can-adopt-it`. The gates library and the mutation library are in
the same lockstep: the setup skill that recommends them is the same version's, so a project pins
one version for all of it. The cost accepted: a fix to one library alone is released as a version
of every crate.

### A version's bump is the class of what it changes in a consuming project `##versioning-policy`

The table classes what the published crates do in a consuming project: the checks the checker runs
over its tree, its commands, its manifest, the library APIs and the installed skills. A check, a
command or an addition in the table is one of those. A change internal to this repository, such as
a test, a gate or a subcommand of tools/xtask, is outside the table, and so is a file a crate ships
for reading alone, such as its changelog: each is at most a patch, since no consuming project meets
it, and the version tells a consuming project what moving to it may change in it, as the last
paragraph says.

| bump | when |
| --- | --- |
| patch | skill changes; a check becomes looser; code changes that change no check and no command |
| minor | a check becomes stricter, or a check is added, even when a project must change its content to pass it; additions that change nothing existing; command and manifest changes that only add |
| major | a command change that breaks existing usage; a change to the documents and homes a project must carry; a manifest that was valid and stops being accepted; a breaking change to the library API |

The bullets below refine the table.

- **A stricter check is minor even when it requires a content change.** Every stricter check may
  require a content change in some project, so a major row that took every content change would
  leave the minor row with no check in it, and two rows that overlap give a changelog entry no
  single class. The major row keeps the changes a project meets as a refusal of its shape: a
  required document or home, and a manifest that stops being accepted.
- **A looser check is a patch.** A check that reports less fails no tree that passed, so it gives
  rise to no failure in a project that moves to the version. The one consumer it can fail is a
  test that pins findings of `check`'s own checks, which the section "Testing an extension" of
  `testing`'s crate documentation advises against. Every project pins the checker exactly, per
  `design@agent-skills@exact-pin`, so that consumer meets the change only at an explicit pin move,
  and the Migration entry of `design@knowledge-architect@changelog-entries` names the change for
  it.
- **The library API is a surface of its own.** A breaking change there makes an extension fail to
  compile, which is worse than a new finding, so it is major, and never a patch. Which changes to
  the library are breaking is narrowed by `design@check@ne-minimal`. The gates library's API is a
  surface of the same kind: a break there makes a project's maintenance binary fail to compile.
- **The manifest test.** Under a minor release every manifest that was valid stays valid. Renaming
  a key is major, unless the old spelling stays accepted with a deprecation finding.
- **Size does not make a major.** A major that sometimes means "breaking" and sometimes means
  "large" stops being read as "breaking".
- **A patch can bring a finding.** A skill change is a patch, and after it a project's installed
  files differ from the new text until it runs the install. A project meets this only when it
  moves its pin. A skill change as a patch over a minor, which no goal ranks: the owner's ranking.
- Which change gets an entry in a crate's changelog, and with which category and which class, is
  `design@knowledge-architect@changelog-entries`, and in which crate,
  `design@knowledge-architect@entry-owning-component`.

Which number of the version each class moves under 0.x is
`design@knowledge-architect@zero-x-minor-takes-the-second-number`. A release that changes only
skill text publishes every published crate with identical code. A project can therefore tell from
the version alone whether moving to it may make a check stricter, refuse its layout or its
manifest, or break its extension's build. The Migration entries of every version crossed, a
patch's included, say what else it must change, per `goal@every-target-project-can-adopt-it`.

### Under 0.x, a minor or a major change bumps the second number of the version, and a patch the third `##zero-x-minor-takes-the-second-number`

Under 0.x, Cargo has two positions: a requirement "0.3" accepts 0.3.2 and refuses 0.4, as the
passages of the Cargo book quoted in `path@check@docs/grounding/cargo-semver.md` say. So while at
0.x, the classes major and minor of `design@knowledge-architect@versioning-policy` both bump
0.MINOR, and patch bumps 0.x.PATCH, and a version stricter than a patch never reaches a project
through a plain `cargo update`. A library break and a stricter check therefore get the same
version number, 0.MINOR; the class still keeps a library break out of a patch.

The nearest rival gives a minor change the third number, which the Cargo book admits: releases
under "0.y.z" "can treat changes in "y" as a major release, and "z" as a minor release", as the
grounding file quotes it. Under that rival a patch and a minor change both bump the third number,
so the version no longer tells a project whether moving to it may make a check stricter, which the
last paragraph of `design@knowledge-architect@versioning-policy` says the version tells. Every
project pins the checker exactly, per `design@agent-skills@exact-pin`, so the version is what a
project reads when it chooses to move its pin, under either numbering. Whether to take the book's
reading is `issue@knowledge-architect@a-minor-change-under-zero-x-may-take-the-patch-number`.

### The changelog records what a consumer must plan for: one entry per change that passes a test `##changelog-entries`

An entry of a crate's CHANGELOG.md is written for a consumer planning a move to the version, per
`goal@every-target-project-can-adopt-it`. It exists when the change passes one of three tests, and
its category names that test:

- **Migration**: one entry per thing a consumer must change in its own files, saying what.
  Running the install of the agent skills again is never an entry; a change the consumer must make
  to its own files because of the new skills is one. An entry that adds a required document or
  home says it holds for every project the consumer's tests build, mock projects included: a
  consumer whose extension tests the checker over its own fixture projects otherwise meets the
  change as failing tests. A check made looser is an entry, a patch, naming the check that
  reports less: a consumer whose tests pin findings of `check`'s own checks must change them.
  An entry for a change of the rules a project's recorded content must meet names the section that
  brings that content to them by its title, verbatim: an audit axis's section of
  `skill@knowledge-architect-project-audit`, or the review of the whole goal set,
  `skill@knowledge-architect-goal-setting@whole-set-review`. It cites none, since a changelog holds
  no reference, per `design@knowledge-architect@changelogs-hold-no-citation`, and the move of the pin
  lists each entry that names such a section and runs it. Why the title is verbatim, and why
  neither a category nor a field of its own carries the trigger, is
  `design@agent-skills@audit-triggers`.
  A change to where a consumer finds the entries it must act on is an entry in the changelog that
  the consumer's installed text reads, since a consumer whose installed text predates the change
  reads that file alone.
- **New features**: something a consumer can start using, in one line; the documentation carries
  the detail.
- **Workflow**: a change to the installed skills that a person watching agent sessions would
  observe: a new or removed action, file, commit, pull-request shape, or question put to the owner.
  A rewording or a clarification is not one. The installed skills are the text the crate
  agent-skills ships, so `[changelog.category-components]` in knowledge-architect.toml admits this
  category in that crate's changelog alone.

Each entry is one list item that tags its category and its class, `- <category>, <class>: <text>`,
per `design@model@changelog-entry-categories`, except in a version that `[changelog] unclassed`
lists, whose entries carry no tag, in the changelog of each crate that
`design@knowledge-architect@entry-owning-component` names, so the crate's file says which part of
the project the change touches, where the version number alone cannot; the class is the one
`design@knowledge-architect@versioning-policy` gives it. **A change with no entry is at most a
patch**: every minor or major change passes the migration or the new-feature test. So the
release's bump is the highest class among its entries, a patch at least, and a review of the
release can tell a missing entry from a change that owes none. An entry describes the release's net
effect: a change reversed before the release has none, and a change to something added since the
last release, a skill, a section, a check or a command, edits the entry that announces that addition
and writes none of its own.

### A changelog entry goes to every crate whose public surface a consumer meets the change through `##entry-owning-component`

An entry of `design@knowledge-architect@changelog-entries` is written in the changelog of the crate
whose public surface the consumer meets the change through: a finding of a check in `check`, even
where phase 2, in `model`, reports it; a key of the manifest in `model`, which reads the manifest; a
command in `cli`; a change of a library item in the crate that defines it, and in every crate that
re-exports it at a public path. A change that a consumer meets through several crates is an entry in
each of them, since every crate can be consumed on its own, per
`design@knowledge-architect@changelog-per-published-crate`, and its reader reads the changelogs of
the crates it depends on.

The nearest rival places an entry in the crate whose code the change lands in. It is simpler for
the author, whose diff names that crate, and it shows the reader the internal layering of the
checker: the reader of a check's finding would have to know that phases 1 to 3 run in `model`, per
`design@knowledge-architect@model-crate`, to look for it there. A source file at the root for the
entries of no single crate loses too: the reader of one crate alone never reads it, and the root's
name, `knowledge-architect`, is the binary's package's, so its heading would collide with the
binary's in the assembled file, which names each crate by its package, per
`design@model@assembled-crates-named-by-package`.

### A changelog section's content is fixed at its release `##changelog-section-fixed-at-release`

A crate's CHANGELOG.md has one section per version with an entry in that crate, and one working
section above them, `Next release`, which the release renames to its version. The working section
may be reworded, restructured or pruned at any time. A released section's content never changes;
its structure may.

**A released section is already published, unchangeable.** Every published crate ships its own
changelog, per `design@knowledge-architect@changelog-per-published-crate`, and a version once on
crates.io cannot be replaced: the Cargo Book's page on publishing says a publish is permanent and
its version can never be overwritten, so the section a consumer reads at the version it pins is
fixed there. A correction of a released section's content in the repository would make the
changelog say two things of one version, and a consumer that planned its move from the package it
fetched would never see the correction. The nearest rival, a released section corrected after its
release, loses on that fact. A change of structure changes nothing a consumer plans from, so it is
allowed: a heading; an entry moved into another crate's file under its category, with its version,
its class and its text; and a span rewritten in words that name what it named, the repair of a span
shaped as a reference, per `design@knowledge-architect@changelogs-hold-no-citation`.

A finding of the bump check, `design@check@changelog-bump-check`, on a released section has no
repair this head admits, since a version and the classes of its entries are content: it is a
question on this head or on that check, for `skill@knowledge-architect-design`.

### No changelog holds a reference: each crate's changelog is read at the citation-free level `all`, where no span resolves `##changelogs-hold-no-citation`

Each crate's CHANGELOG.md is in the walk, since this repository keeps its changelogs in the
changelog model, per `design@knowledge-architect@changelog-per-published-crate`, and a changelog
that a `[walk]` row keeps out stops every writer of the assembled file, per
`design@model@assembled-file-not-overwritten`. It is matched by a glob of the level `all` of
`[walk.citation-free]` in knowledge-architect.toml, under which a span shaped as a reference is a
finding whether or not it resolves, and no span resolves, per `design@check@citation-free-paths`. A
span that names something of the project is written in words, or as a placeholder in angle brackets
where it illustrates the grammar, never with its backticks removed, per
`design@agent-skills@plain-text-is-no-repair`. The assembled file at the root is a generated file,
outside the walk, per `design@model@git-supplies-the-walk`, so its spans, the crates' own, are
judged once, in the crates' files.

A changelog faces outward: it is read in a consumer's registry sources, on crates.io and in the
repository, where no reference resolves, so a span shaped as one names nothing to its reader, as on
a crate's page, per `design@knowledge-architect@crates-io-page-file`. And a released section's
content is fixed at its release, per
`design@knowledge-architect@changelog-section-fixed-at-release`: the copy a published package holds
is never replaced, so a citation in it of an entry later renamed or removed stays stale there, and
the repository's copy follows the rename only by a rewrite of the span, which that head admits as
structure. A span written in words asks for no such rewrite, since no check resolves it. So no text
of a changelog owes a reference, per `design@agent-skills@a-reference-claims-a-revisit`. The rival
level `entries`, under which a changelog could cite the installed text as the installed copies do,
loses on both facts: its citations resolve nowhere a consumer reads them, and the installed text
changes from release to release, so each rename of what a released section cites fails the check
until that released section is rewritten, while the published copies keep the stale span. Every
check reading the changelog and resolving its spans is
`rejected@knowledge-architect@changelog-read-by-every-check`.

The cost: a span of `Next release` that names, in words, an entry later renamed or removed is
reported by no check, against `goal@documentation-stays-consistent` for this project's own
changelogs; the release's review reads each entry, per
`design@knowledge-architect@changelog-reviewed-at-the-release`.

### The branch that makes a change writes its changelog entries `##the-branch-writes-its-changelog-entries`

The branch that makes a change writes its entries, in the `Next release` section of the changelog
of each crate that `design@knowledge-architect@entry-owning-component` names; the assembled file
follows, written by `cargo klarch check --fix`. It writes them because its author
knows what changed and in which class at that moment; rebuilt at the release from commit messages,
an entry is lost when nothing asks for it, as one change to a shipped skill after 0.1.0 was.

### The changelog entries are reviewed once, at the release, rather than at every merge `##changelog-reviewed-at-the-release`

The entries are reviewed once, at the release, for what no check asserts: whether a change owes an
entry, by the tests of `design@knowledge-architect@changelog-entries`; its category and its class;
its crate, by `design@knowledge-architect@entry-owning-component`; and the truth of what it says the
checker reports, refuses or accepts. The shape of each changelog, its sections, the grammar of its
entries, its preamble, the bump of each version and its spans, is checked at every run, per
`design@check@changelog-opt-in` and `design@knowledge-architect@changelogs-hold-no-citation`. The
entries are reviewed at the release rather than at every merge, because a release branch can repair
any gap before anything is published. The release review is where every entry is read against the
range, and no other axis reads an entry's claims about the checker's behaviour.

### A project moving its pin reads the changelogs of its dependencies in the sources cargo fetched, through `klarch changelog` `##changelog-the-pin-reads`

The pin move, `skill@knowledge-architect-setup@moving-the-pin`, fetches the new version, then runs
`cargo klarch changelog knowledge-architect --from <old pin>`, which reads the CHANGELOG.md of every
crate of the checker's project the consumer depends on, in the registry sources cargo unpacked, and
prints their entries for the versions crossed in the assembled layout, each version's Migration
entries under one heading. Which crates it reads, which versions it prints and how it runs Cargo
are `query`'s, from `design@query@changelog-selects-by-repository`. People read the assembled file
at its path in the repository, which each crate's preamble names in words, per
`design@check@category-order-in-preamble`, and links only by a URL the manifest declares, per
`design@check@preamble-links-only-the-declared-url`.

The constraint derives from `goal@every-target-project-can-adopt-it`: each target project moves to a
new version when it chooses, and the Migration entries of every version crossed say what it must
change. With one changelog per crate, per
`design@knowledge-architect@changelog-per-published-crate`, those entries are spread over one file
per crate, each with a section per version; read by hand, an entry is missed with no sign, so the
reading is a tool's, per `goal@tasks-a-tool-does-better-are-the-tool-s`, and the tool is the binary
the project pins, which links the changelog model. Once cargo has fetched the new version, the
registry sources hold every crate of the consumer's graph at the version it pins, so the reading
needs no host but the one cargo fetched from.

The nearest rival reads the assembled file in the checker's repository, on GitHub. Two facts defeat
it: a sandboxed session may reach the registry and no other host; and a GitHub address needs the
crate's `repository` and a tag scheme, where a path in the registry sources needs neither.

### The project stays at 0.x until the owner asks to leave it `##stays-at-zero-x`

Breaking changes are allowed, and expected, while the shape of the tool and of its workflow
converges. The project leaves 0.x when the owner asks for it, and on nothing else: no open issue,
plan document or other pending work gates the move. Whether the tool and its workflow have
converged is a weighing, and the weighing is the owner's, per
`goal@the-owner-decides`.

### A change's cost is first what a consumer could no longer do, and a migration is the lowest cost `##capability-cost-before-migration`

An argument that a change is expensive names its costs in this order:

- **What a consumer could no longer do** once the change lands, and why a consumer would want to
  do it: a use the change removes, named with the use it served. This is the cost to measure and
  to weigh.
- **The migration** the change asks of a consumer that moves its pin: the files it rewrites and
  the references it renames, which the changelog's Migration entries name. A migration is measured
  and named, and it is the lowest kind of cost: a mechanical rename argues against nothing that a
  lost use does not.

The ranking is the owner's: the owner set the test, what a future consumer would no longer be able
to do and why they would want to, weighed a migration as one of the lowest arguments to take into
account, and ruled that it ranks as the lowest cost.

### A decision is never argued on the grounds that changing it later would be breaking `##no-future-breaking-cost-argument`

While the project stays at 0.x, breaking changes are allowed, per
`design@knowledge-architect@stays-at-zero-x`, so a cost that exists only in a future where
changes are refused argues against nothing; accepted, it would freeze the design before it has
converged. A consumer that pins a version pays a migration only when it moves its pin, and that
migration is a present cost, which `design@knowledge-architect@capability-cost-before-migration`
ranks as the lowest.

### A version of the project's code is published from main, after its merge, on the owner's word `##publish-after-merge`

A merge to main publishes nothing, and any number of merges land between two releases. A release
is a branch like any other: reviewed, and merged once CI passes on its head. Then the version's tag
is pushed on main's head, and the tag starts the release workflow,
`path@knowledge-architect@.github/workflows/release.yml`, whose first job checks that the tag
names a commit on main and the version every crate carries. Before the tag is pushed, main's tree
is compared with the reviewed head's: the owner's word is given on a run of a tag, per
`design@knowledge-architect@owner-word-mechanism`, so that comparison is what ties the tag to the
tree the review judged. The word is given after the review and the merge, per
`goal@the-owner-decides`. The order follows what can be undone. A mistake on
main is repaired by a later commit, and a tag that no version follows is deleted, while a version
published on crates.io can be yanked and never deleted, so the irreversible step comes last, after
review and CI have judged exactly what it publishes. The cost: main states the new version from the
merge until the publish, and a declined approval or a failed publish leaves that statement false
until a repair lands. A new crate's placeholder holds none of the project's code, and its moment is
`design@knowledge-architect@placeholder-at-the-merge-of-its-crate`. The procedure is
`skill@klarch-release`.

### The owner's word to publish through the release workflow is the approval of its deployment `##owner-word-mechanism`

The publish job of the release workflow runs in the GitHub environment `release`, whose required
reviewer is the owner, and waits for the owner's approval of its deployment. That approval is the
owner's word to publish, per `goal@the-owner-decides`. The trusted publisher of
each crate names that environment, per `design@knowledge-architect@publish-credential`, so a run
outside it gets no token, and the environment admits only runs of a tag `v*`;
`gh api repos/teoboutin/knowledge-architect/environments/release` and its
`deployment-branch-policies` re-read both settings. The nearest rival,
the word given in the conversation and the publish then run by the agent with a token in its
shell, leaves no record of the word outside the transcript, and leaves the agent holding a
credential that publishes; the approval is recorded by GitHub against the run of one tag.

The approval is a separate act with its own record, not a barrier against an agent: an agent whose
`gh` holds the owner's token with the `repo` scope can approve a pending deployment through the API.
That the approval is the owner's alone is an instruction of `skill@klarch-release`.

### A release's tag is created, pushed and deleted on origin by the owner, and each push read back on origin by the session `##owner-pushes-the-release-tag`

At the tag of a release, `skill@klarch-release` has the session run `git checkout main && git pull
--ff-only` and the comparison of main's tree with the reviewed head's, per
`design@knowledge-architect@publish-after-merge`, and has the owner run the creation of the
annotated tag `v<version>` and its push to origin, which starts the release workflow. A pushed tag
that is deleted, after a failed `verify` job, a declined approval or a run that uploaded nothing, is
deleted on origin by the owner, `git push origin :refs/tags/v<version>`. Once the owner says a push
ran, the session reads `git ls-remote origin refs/tags/v<version>` before it goes on: the tag must
be listed after its push, and absent after its deletion, and the session deletes the local tag,
`git tag -d v<version>`, only once it is absent. The command exits 0 in both cases, and prints one
line for a tag origin holds and nothing for one it does not, as it does for `v0.10.0`, which origin
holds, and for `v99.99.99`, which it does not. That check serves
`goal@the-owner-s-word-is-verified`: the session checks what it can read of a fact the owner
reports. The push is not the owner's word to publish, which stays the approval of the deployment,
per `design@knowledge-architect@owner-word-mechanism`.

It stands on a behaviour of the harness: **its auto mode refused the tag push to the session**, in
the release of 0.10.0, by the retrospective report of that release, which the message of the commit
"[agent-config] The release's tag push and its deletion are the owner's, its changelog axis is
split at judgement, and its dry-run warnings are counted by name" carries out. It was seen once and
is not reproduced here. Under this head the session runs no push, so the observation is taken again
only where the session's push is argued again. The refusal came before `git tag` ran, by that
report, so which of the creation and the push the harness refuses alone is not established, and the
two stay together with the owner. The deletion pushes the same ref, and its refusal is assumed from
the push's, not seen.

The nearest rival, the session creating, pushing and deleting the tag itself, loses on that
refusal, as `rejected@knowledge-architect@session-pushes-the-release-tag` records. The other rival,
a permission rule of the project's settings under which the session pushes and deletes the tag,
spares the owner the two commands only at a release that adds no crate, since
`design@knowledge-architect@owner-confirms-the-trusted-publisher` brings the owner to the step
whenever a crate is new, and whether such a rule lifts the auto mode's refusal is not established.
The push can be undone, a tag deleted before the deployment is approved, so `goal@the-owner-decides`,
under which the owner decides every action that cannot be undone, does not rank the two. The session
chose the owner's push over the permission rule, which no goal ranks; the owner approved it.

### A new crate's trusted publisher is confirmed by the owner, and checked by the session against the crate's `trustpub_only` `##owner-confirms-the-trusted-publisher`

At the tag of a release, `skill@klarch-release` has the owner confirm the trusted publisher of each
crate the release adds, and has the session check that confirmation, before the tag, against the
crate's `trustpub_only` field at `https://crates.io/api/v1/crates/<crate>`, which must be `true`.
The field verifies that the crate requires trusted publishing, so that a publish with no configured
publisher fails; it does not verify the configuration itself. It serves
`goal@the-owner-s-word-is-verified`: the session checks what it can read of a fact the owner
reports.

It stands on a behaviour of crates.io: **it serves a crate's trusted-publisher configuration only
to a logged-in request**.
`https://crates.io/api/v1/trusted_publishing/github_configs?crate=<crate>` answers 403, "this
action requires authentication", without login, while `trustpub_only` answers, on the crate
`knowledge-architect`, with
`curl -s -o /dev/null -w '%{http_code}' -A 'knowledge-architect release check' '<address>'`. So the
session reads whether a crate requires trusted publishing, and not which publisher it names.

The nearest rival, the session reading the publisher's configuration itself, loses on that answer,
as `rejected@knowledge-architect@session-reads-the-trusted-publisher` records. The other rival, the
session tagging on the owner's confirmation alone, loses to `goal@the-owner-s-word-is-verified`,
since `trustpub_only` is readable without login.

### Every version after a crate's first is published by the release workflow, with a token crates.io issues to its run `##publish-credential`

Each published crate names, on crates.io, a trusted publisher: this repository, the workflow
file release.yml and the environment `release`. The publish job exchanges the run's OpenID Connect
token for a crates.io token through `rust-lang/crates-io-auth-action`. crates.io's documentation of
Trusted Publishing states that the token expires after 30 minutes, and the action revokes it when
the job ends. Each crate also has "Require trusted publishing for all new versions" turned on, under
which crates.io rejects a publish with an API token; the crate's `trustpub_only` field in
`https://crates.io/api/v1/crates/<crate>` re-reads it. So no stored credential can publish a version
of these crates. The nearest rival, an API token held in a repository secret, runs the same job with
a credential that lives until it is revoked or expires, readable by any workflow of the repository
that names the secret. Trusted Publishing covers every publish such a token covers, except the first
version of a crate: crates.io's documentation states that the initial publish requires an API token.
A new crate's first version is therefore a placeholder the owner publishes by hand, per
`design@knowledge-architect@new-crate-placeholder`, and every version after it goes through the
release workflow.

### A new crate's name is taken by a placeholder version, so the release workflow publishes every real version `##new-crate-placeholder`

For a crate that crates.io does not hold yet, the owner publishes by hand, after the merge of the
branch that adds the crate, per `design@knowledge-architect@placeholder-at-the-merge-of-its-crate`,
with an API token, a version 0.0.0 whose library is empty and whose README names the crate's
directory in this repository, made from the template `skill@klarch-release` states, in a directory
outside every repository. The owner then gives the crate its trusted publisher and turns on
"Require trusted publishing for all new versions", per `design@knowledge-architect@publish-credential`,
and the release workflow publishes the crate's real version with every other crate's, in one run the
owner approves, per `design@knowledge-architect@owner-word-mechanism`.

The argument:

- **A real first version that pins an existing crate cannot go before the tag.** A new crate pins
  the crates it depends on at the release's version, per `design@knowledge-architect@version-lockstep`,
  and the new version of an existing crate reaches crates.io only through the release workflow,
  after the tag, per `design@knowledge-architect@publish-credential`. cargo refuses to publish a crate
  that pins a version crates.io does not hold: under cargo 1.98.0, a crate whose manifest holds
  `knowledge-architect-agent-skills = "=0.99.0"`, packaged with `cargo publish --dry-run --no-verify`
  in a directory outside every repository, stops with "failed to select a version for the
  requirement `knowledge-architect-agent-skills = "=0.99.0"`", "candidate versions found which didn't
  match: 0.9.0, 0.8.0, 0.7.0, ...", exit 101, as
  `rejected@knowledge-architect@first-versions-by-hand-before-the-tag` records.
- **A placeholder pins nothing**, so it can go before the tag; once crates.io holds the name, the
  workflow publishes the real version like any other. What it publishes is the template the reviewed
  skill states.
- **The rate limit on new crates is met before the tag.** crates.io limits how many new crates one
  account publishes in a short time with an API token, per
  `path@knowledge-architect@docs/grounding/crates-io-publishing.md`. A placeholder it refuses waits
  for the time the refusal names, while no version of the release is published yet.
- **The lockstep of versions holds.** The reason of `design@knowledge-architect@version-lockstep` is
  that a checker's installed skills are those of its own version; the placeholder holds no checker,
  and every real version is the workspace's.

The rival, the real first versions published by hand between runs of the release workflow, each once
the crates it pins are on crates.io, keeps crates.io free of any version that holds no code, and
costs, at each release that adds a crate pinning an existing one, real versions published outside an
approved run and a stop of the workflow with a re-run for each layer of new crates. The owner chose
the placeholder over it, which no goal ranks, weighing that the placeholder is the same step for
every later new crate. Lifting "Require trusted publishing" on an existing crate for one release
loses to `design@knowledge-architect@publish-credential`, under which no stored credential can
publish a version of these crates.

### A new crate's placeholder is published at the merge of the branch that adds the crate, and names its development `##placeholder-at-the-merge-of-its-crate`

The placeholder of a new crate is published after the merge of the branch that adds the crate to
main, and its README names the crate's directory there and says that the next release of the project
publishes its first real version. A crate removed from main while its only version is its
placeholder has that crate deleted on crates.io. A release that finds a new crate without its
placeholder publishes it before its tag.

crates.io's usage policy forbids a package that "exists only to reserve a name for a prolonged
period of time (often called "name squatting") without having any genuine functionality, purpose,
or significant development activity on the corresponding repository", per
`path@knowledge-architect@docs/grounding/crates-io-publishing.md`. A placeholder whose README states
its purpose and points to its crate's code on main has a purpose and development activity on its
repository, so it is not such a package; and the README's statement holds by construction, since a
crate on main is published by the next release, per `design@knowledge-architect@version-lockstep`.
A crate removed from main would leave its placeholder with neither, so its crate is deleted, which
crates.io allows while it has one owner, few downloads and no dependents, per the same file. The
merge, not the start of the crate's work, is the moment: the review fixes the crate's name, so no
placeholder is left by a rename, and the README points to a directory main holds. The placeholder
also comes after the review, as `design@knowledge-architect@publish-after-merge` orders what cannot
be undone: crates.io deletes no version alone, and undoes a placeholder only by deleting its crate,
within 72 hours of its publication or while it is barely used, per the same file. It pins nothing,
so it can come before any tag.

The rival, a placeholder published only in the release that publishes the crate's real version,
keeps the placeholder clear of any reading of the policy, and leaves the name open to another
publisher, under crates.io's first-come rule read in the same file, until that release. The owner
chose a placeholder taken once the crate's work is under way over it, which no goal ranks, on the
argument that a README naming the crate's development shows that development under way; the moment,
the merge rather than the start of the crate's work, is the session's choice, which no goal ranks,
and the owner approved it.

### A publish that stopped part-way is completed by re-running the job, which skips a version crates.io already holds `##partial-publish-rerun`

The publish job publishes the crates one at a time, each before the crates that depend on it, the
`git` and `cargo-reader` crates before the `model` crate, `model`, `cargo-reader` and agent-skills before `check`, `model` and `cargo-reader` before `query`, `git` before `transcript`,
`check` before `create` and `testing`, and every crate before `cli`, and skips a crate when crates.io's API already
returns the version. A re-run of the failed job runs on the same commit and tag, so it publishes
only what is missing, and a release that stopped part-way completes with no change to the code
and no new tag. The nearest rival, one `cargo publish --workspace`, cannot be re-run that way: its `--help` under the pinned toolchain
lists no option that skips a version crates.io already holds, and `--exclude` names crates, which
a re-run cannot change.

## 4. How work reaches main

### All work goes through a branch, a review and a pull request merged up to date with main `##git-flow`

- All work happens on a branch. Once it holds a first commit, it is pushed and a draft pull
  request is opened, which CI does not check, per `design@knowledge-architect@ci-skips-a-draft`. A
  scratch worktree made only for temporary testing holds no work in this sense, per
  `design@knowledge-architect@scratch-worktree-outside-git-rules`.
- The branch is rebased on main before review and merge, and reviewed before any merge. A review
  repair lands as `design@agent-skills@review-repair-appended-or-folded` decides: appended, and
  folded where appending leaves an earlier commit failing the per-commit rule below. Where the
  record of the review goes is `skill@knowledge-architect-review@what-review-leaves`. The owner's
  reason the fold applies here is that this repository keeps rewriting its checker, so a repair
  that changes what it judges is no rare case.
- **Every commit of a branch passes the check under the branch tip's checker**, as
  `design@check@every-commit-judged-by-the-tip-checker` decides. So work whose intermediate trees cannot
  pass lands as one commit, squashed before review.
- main accepts no direct push, per `design@knowledge-architect@main-is-guarded-by-a-ruleset`, and a
  pull request reaches it by a rebase merge, per `design@knowledge-architect@rebase-merge-alone`.
  main's history is never rewritten.

### A GitHub ruleset with no bypass guards main `##main-is-guarded-by-a-ruleset`

A GitHub ruleset on main, with no bypass, the owner included, requires a pull request, the status
check of CI on a branch up to date with main, and a linear history, and blocks force pushes and
deletion. The linear history is a condition of `goal@serves-one-kind-of-project`: a target
project's main branch has a linear history, with no merge commit, and this repository is one. The
rules are checked by GitHub, not by a session's discipline, with one gap: a job skipped while the
pull request was a draft counts as passing, which
`design@knowledge-architect@the-merge-waits-for-a-successful-run-on-the-head` answers. The strict
check makes the tree CI judged the tree main receives, which is
what matters; a rebase-and-merge button alone, with no ruleset, leaves CI meaningless where the
history was not already linear.

### The merge reads the draft flag and waits for a successful run of CI on the head, not for the exit code of `gh pr checks` `##the-merge-waits-for-a-successful-run-on-the-head`

CI skips a draft, per `design@knowledge-architect@ci-skips-a-draft`, and a job that `if:` skips
reports `skipped`, which GitHub counts as passing. So right after a pull request is marked ready,
the only run on its head can be the one skipped while it was a draft, and `gh pr checks` then exits
0, as the commit "Every item of a review report gets an outcome, a head is read against its
approval, the merge predicate asks for a successful run, and a commit's subject is outside the gap
head" records it observed. The merge reads the draft flag itself and asks `gh run list` for a run
on the head whose conclusion is success, as the merge predicate of `instructions@git-workflow`
does.

### A pull request reaches main by GitHub's rebase merge, the only method enabled `##rebase-merge-alone`

The rebase merge gives main the branch's commits with the same trees and messages, so each commit
the per-commit check judged, and its message, a document of the project, reach main as they were,
except a commit that changes no file, which it drops, per
`design@knowledge-architect@a-record-rides-on-a-commit-that-changes-a-file`. A squash folds them
into one, and a merge commit breaks the linear history of `goal@serves-one-kind-of-project`, which
the ruleset of `design@knowledge-architect@main-is-guarded-by-a-ruleset` requires. A fast-forward
pushed from a checkout is a direct push, which that ruleset refuses, and GitHub offers no fast-forward merge
method.

### One job gathers the verdicts of the systems into the one status check the ruleset requires `##one-required-context`

In `path@knowledge-architect@.github/workflows/ci.yml` the job `gates` runs in a matrix over the
systems of `design@knowledge-architect@platforms-served`, and the job `check` needs it and passes when
its result is `success` alone, which a matrix that was cancelled or skipped is not. The ruleset of
`design@knowledge-architect@main-is-guarded-by-a-ruleset` requires the context `check`. Off a draft,
`check` runs on `always()`: GitHub skips a job that needs a job that failed, unless its condition makes
it continue, as its workflow syntax says of `jobs.<job_id>.needs`, and it counts a skipped job as
passing, per `design@knowledge-architect@the-merge-waits-for-a-successful-run-on-the-head`. So without
`always()` a system that fails leaves the required context passing. A test of
`path@xtask@src/gates.rs` reads the workflow for each of these conditions.

The nearest rival, one required context per system, puts the list of systems in a setting of GitHub,
which the owner changes in step with the workflow. The pull request that changes the list reports none
of the contexts required before it that it removes, so the old setting refuses it.

### The gates block a merge on each system they run on, whatever time a system's job takes `##blocking-jobs`

Each system of `design@knowledge-architect@platforms-served` is part of the status check that a ready
pull request needs, per `design@knowledge-architect@one-required-context`, so a gate that fails on
Windows or macOS alone blocks the merge. `goal@every-target-project-can-adopt-it` has each target
project adopt what knowledge-architect provides and move to a version of it when it chooses, and no
condition of a target project excludes a platform, as
`design@knowledge-architect@platforms-served` reads the goals. So a state of main that fails on one
system is one a target project on that system cannot take. The nearest rival, a run on main after the
merge, lets such a state reach main. A job of the pull request's run that the ruleset does not require is
guarded by the merge predicate alone, which a session runs, per
`design@knowledge-architect@the-merge-waits-for-a-successful-run-on-the-head`.

A job that blocks only while it ends within a fixed time is that rival for a slower job. The jobs run in parallel, so
a merge waits for the slowest alone, and the suite grows with the project, so a fixed time would come
to exclude a system with no change in what it finds. The time limit in the workflow stops a job that
hangs.

### CI does not check a draft pull request `##ci-skips-a-draft`

The CI jobs run only on a pull request marked ready. A session runs every gate of
`design@xtask@gates-list-primary-home` before the merge, `cargo x gates --require-rebased`, so the
gates themselves are not given up; what is given up is a failure only CI's machines show, found
after the review rather than during it. With the three systems of
`design@knowledge-architect@platforms-served` such a failure is more frequent, since a session runs on
one of them; on Linux, the gate of that list that runs clippy for Windows reports the compile errors and
the lints of Windows, and leaves the failures of tests.

The nearest rival, CI on every push of a draft, run
without `--require-rebased` since that gate fails a draft each time main moves until the branch's
last rebase, finds such a failure during the review. It loses to what its runs judge: a branch is
pushed from its first commit on, per `design@knowledge-architect@git-flow`, and several times while its
work is under way, so a run judges a state in the middle of the work, whose verdict has little value,
and each run is one more thing an agent watches. It also costs a run per draft push and a change of
the CI file, of the gate-list head and of the procedures of `instructions@git-workflow` that read
the draft flag. A skipped run reads as passing, which
`issue@knowledge-architect@a-ci-run-skipped-on-a-draft-reads-as-passing` holds.

### No operation can lose content in a checkout that holds work, and the branch's own history is edited only with a clean tree `##no-operation-loses-content`

No operation can lose content, committed or not. Content is lost in two forms: an operation after
which uncommitted content is held by neither the working tree, git's index nor a commit, as
`git reset -- <path>` does to staged content that differs from the path's working-tree content, and
a history edit that drops a commit no other reference holds. With a clean tree, editing the
branch's own history is an ordinary move, bounded by verifying that nothing was lost. The one
exception is finishing a rebase whose conflicts the tree now resolves, by `git rebase --continue` or by a commit of the staged
resolution before it, per `design@knowledge-architect@a-stopped-rebase-keeps-its-message`: it resumes a history edit begun with a clean tree, and the uncommitted
content it meets is the resolution, which the replayed commit records.

The rule binds a checkout that holds work, and a scratch worktree is outside it, per
`design@knowledge-architect@scratch-worktree-outside-git-rules`.

### A rebase stopped on a conflict finishes its commit with that commit's own message, kept verbatim `##a-stopped-rebase-keeps-its-message`

Once the tree resolves the conflict and the resolution is staged, the stopped commit is made with
`git commit -q --cleanup=verbatim -C REBASE_HEAD`, then `git rebase --continue` goes on. Measured
with git 2.53.0, a commit whose message holds a line opening with `## `, rebased over a conflicting
change of the same file:

- a plain `git rebase --continue` passes the message through the editor's cleanup, which deletes
  every line opening with `#`;
- `git -c core.commentChar=';' rebase --continue` keeps the line and appends git's conflict notes;
- `git -c commit.cleanup=verbatim rebase --continue` keeps the line and appends the notes and the
  whole editor template;
- the form above keeps the message byte for byte.

A commit message is a document, per `design@check@a-commit-message-is-a-document`, and
`cargo klarch commits` sees nothing wrong with a shortened one, so only the form keeps the
deliberation it may carry. The script that takes the measurement again is in the message of the
commit "[review] Second decision-record repairs: the git flow head split, a head for the stopped
rebase, and two questions to the owner".

### A scratch worktree made only for temporary testing is outside every Git rule `##scratch-worktree-outside-git-rules`

A worktree made only for temporary testing, such as the one an adversarial reviewer runs its
mutations in, is outside every rule that the root
`CLAUDE.md` restates in `instructions@git-workflow`, whichever head is its home: it holds a copy of
work committed or kept elsewhere, records nothing durable, and is removed once the test is done, so
no operation in it can lose content and nothing in it reaches the main branch. The scope is the
owner's: the owner ruled that the Git rules do not apply in a scratch worktree, which is meant for
temporary testing and not for durable work, over a second exception in the rule on losing content
that admitted only the revert of a mutation by `git checkout -- <path>`. The case that the rule of
`design@knowledge-architect@no-operation-loses-content` alone would refuse is several mutations
reverted in one worktree, whose rival, one worktree per mutation, keeps the rule's letter at the
cost of a full build per mutation.

### A commit is pushed only after the commits check passed on it `##push-after-the-commits-check`

A commit is pushed only after `commits` has passed on it, since a failing message on the remote
branch is what a later fetch or review reads. The push runs in a command of its own, or behind
`&&` on the bare check: after `;`, or after a pipe in a shell without `pipefail`, the shell runs it
whatever the check found. This repository's harness settings set the option, per
`design@agent-skills@harness-shell-fails-on-a-pipe`, and the rule stands for `;` and for a shell
started elsewhere.

### No text cites the SHA of a commit of its own branch `##no-branch-sha-is-cited`

GitHub's rebase merge gives the branch's commits new SHAs, even when the branch is already up
to date with main. Its documentation says it "always updates the committer information and
creates new commit SHAs". A probe repository with a ruleset identical to this repository's
measured it: an up-to-date pull request of two commits reached main with the same trees, the same
author, a new committer and new SHAs. A new probe re-takes it: merge such a pull request, then
compare `gh api repos/<owner>/<probe>/pulls/1/commits` with `gh api repos/<owner>/<probe>/commits`.
So neither a commit message nor a document cites the SHA of a commit of its own branch: it names
that commit by its subject. `commits` refuses such a citation, per
`design@check@branch-shas-are-refused`, which this repository's manifest turns on.

A SHA that a plan document's committed transcript quotes is a quotation, not a citation. The
transcript records what was said in the discussion, as the session and the tools printed it, and
no reader follows a SHA in it to a commit: the plan document that cites the commit names it by its
subject. Replacing each such SHA by hand would alter the record it exists to keep, and the walk
reads no `.txt` file, so `commits` does not see it, per `design@check@branch-shas-are-refused`.

### A record carried by a commit message rides on a commit that changes a file `##a-record-rides-on-a-commit-that-changes-a-file`

**A commit that changes no file does not reach main.** GitHub's rebase merge drops it: a pull
request of eight commits, two of them made with `--allow-empty` to record the owner's rulings, gave
main the other six. A pull request holding an empty commit re-takes it:
`gh api repos/teoboutin/knowledge-architect/pulls/<n>/commits --jq length` against the commits main
received. So a record carried by a message alone rides on a commit that changes a file.

## 5. How the workspace builds and is tested

### The workspace builds, and its gates run, on Linux, Windows and macOS `##platforms-served`

The build of the workspace and the gates of `design@xtask@gates-list-primary-home` run on the three
systems, and CI blocks a merge on each, per `design@knowledge-architect@blocking-jobs`, which argues what
a state of main that fails on one costs. Which tests a system leaves out is
`design@knowledge-architect@platform-skips`.

Two goals are read so. `goal@every-target-project-can-adopt-it` has every target project able to adopt
what knowledge-architect provides, and `goal@serves-one-kind-of-project` lists the conditions of a
target project: neither excludes a platform, so a target project developed or delivered on any is
served. The rival reading, that a platform is one more thing knowledge-architect may ask of a project,
finds no such ask in their text. The reading admits every system. The list holds the two that the owner
asked a job for, beside Linux: Windows, where the owner reported a
consumer project that the owner wants to start building soon, and macOS. Another system is added by a
decision, when a project served needs it.

The nearest rival, the gates on Linux alone, lets a crate that does not compile for another system reach
such a project: where it takes the shape that `skill@knowledge-architect-setup@rust-project` offers, its
workspace links the checker, the gates library and the hand mutation, through its maintenance crate.

### A test is left out on a system only where it covers development workflow on Windows, or a behaviour the system lacks by nature `##platform-skips`

Every other test of the workspace runs on the three systems of
`design@knowledge-architect@platforms-served`, and one that fails on a system is repaired, in the test
or in what it tests.

- **Development workflow** is what a person or an agent does while developing a project, such as the
  hand mutation, the transcript reader, the work list of the record search and a pre-commit hook.
  Building a project, running its gates and what the gates run are not, but for the refusal of a pipe on
  stdout, per `design@gates@gates-refuse-a-pipe`: it holds only outside GitHub Actions, where it protects
  a person or an agent who pipes the output by hand, and a run on Windows outside Actions is a
  developer's. A test of it may be left out on
  Windows, and only there. The owner reported that development workflow would not happen on Windows yet,
  and that the owner wants it to be followable there later. So what such a test covers is outstanding, and its
  mark names the issue that holds it: `#[cfg_attr(windows, ignore = "...")]`, under which the test still
  compiles there, with the issue's reference, and this head's, in a comment.
- **A behaviour lacked by nature** is one a system does not have at all. Five kinds are admitted: Unix
  mode bits, a named pipe, and a file name the system refuses; and,
  on Windows and macOS, the device /dev/full and a working directory that is removed. The test is under
  `cfg` for the systems that have it, with the reason and this head's reference in a comment, and no issue:
  running it elsewhere brings nothing, and no work could close the issue. A mark over which the product
  holds an open defect on that system names its issue too. Where one test holds several cases, the case
  lacked is left out alone.

The nearest rival leaves out a test wherever it fails on a system: the job of that system then passes
over a behaviour that a project meets there, and the coverage of the system shrinks with no sign.

### A test that makes a symbolic link fails where the machine refuses links `##no-skip-where-links-are-refused`

A test that makes a link panics where the machine refuses it, and never skips, under
`KNOWLEDGE_ARCHITECT_CI` or without it. The nearest rival skips there, and fails under that variable.
`design@gates@ci-flag-for-ci-only-requirements` gives such a skip to a test that needs a tool a machine
may lack. The right to make a link is read here as no such tool: no system of
`design@knowledge-architect@platforms-served`, as CI runs it, lacks the right, and the skip's rule would
be a copy in each package of `design@knowledge-architect@symlink-helper-home`, for a machine that CI
does not hold. The other reading, under which the right is a tool that a machine may lack, is the rival's.
A Windows machine on which the tests are to run without that right reopens this.

### Each package whose tests make a symbolic link on every system holds its own copy of the helper that makes one `##symlink-helper-home`

`check`, `cli`, `git`, `mutate`, `testing` and `transcript` each hold, in their test code, the functions
they use of `link_file` and `link_dir`, which make a link on the three systems. A link made on Unix alone,
as that of `path@xtask@tests/gates_bin.rs`, which copies its program elsewhere, needs none. The nearest rival is
one copy, in a crate that the six depend on for their tests. It has no place to be: no crate depends on
`testing`, per `design@knowledge-architect@no-crate-depends-on-testing`; making a link is no operation
on a repository, so it is none of `git`'s, per
`design@git@an-operation-in-git-s-terms-is-the-library-s`; and a crate of its own takes no decision, and
owes a Component's documents, for two short functions, against
`skill@knowledge-architect-component-creation@component-criteria`. The cost is a copy in six packages,
which a change of one leaves behind in the others.

### Every text file of this repository is checked out with LF, and one added with CRLF is committed with LF `##line-endings-of-this-repository`

`path@knowledge-architect@.gitattributes` holds `* text=auto eol=lf`. Under `text=auto` git judges by its
content whether a file is text, and converts the line endings of one that is, unless git already holds it
with CRLF; `eol=lf` gives its working copy LF whatever `core.autocrlf` says, as gitattributes(5) says of
both. The test of `path@xtask@tests/line_endings.rs` asserts the two directions with that setting true
and false.

A file of this repository is compared, embedded or parsed as the bytes its commit holds, but for the
generated and installed files, of `design@check@generated-text-compared-without-line-endings`, and what the
build of `agent-skills` reads, of `design@agent-skills@one-shipped-text-from-any-checkout`. Git for
Windows checks out CRLF by default: in a clone made under `core.autocrlf=true` with that file emptied,
tests of `model`, `testing` and `xtask` fail, by the script in the message of the commit
"[knowledge-architect, mutate] The line endings of this repository and of the hand mutation's git, and the link helper's copies, are recorded".

The nearest rival, `* -text`, checks out every file as committed. It differs only for a file added later
with CRLF, which it takes in as it is, where a test file that needs its carriage returns is marked as an
exception under this one. `* text=auto eol=lf` over `* -text`: the session ranked the entry of CRLF into the
history, which a later development on Windows would meet, above that exception, which no goal ranks.

A project without such a file meets the conversion, and
`design@check@generated-text-compared-without-line-endings` is for it: its test clones under that setting a project that has none.

### Every component builds under one pinned toolchain `##toolchain-is-pinned`

rust-toolchain.toml at the root names one Rust release, with rustfmt and clippy, and the target of the
gate that runs clippy for Windows, whose reason is `design@xtask@gates-list-primary-home`, and rustup
applies it to every cargo invocation in the tree, locally and in CI. fmt and clippy are gates, and
their verdict is a property of the toolchain as much as of the tree: on floating stable, a release
adding a clippy lint fails CI on a tree that passes locally, or the reverse, with no change in the
diff. An upgrade is a one-line commit of that file, and the gates judge it like any other change.

### Every crate takes the documentation lints from the workspace's one lint table, the maintenance tool included `##doc-lints-table`

The lint table of the root `path@knowledge-architect@Cargo.toml`, `[workspace.lints.rust]` and
`[workspace.lints.clippy]`, holds the lint on `unsafe` code, per
`design@agent-skills@no-security-axis`, and the documentation lints the setup asks of a published
crate, per `design@agent-skills@documentation-presence-is-linted`. Every crate takes the
table whole, with `[lints] workspace = true`, so `xtask`, which is never published, warns on the
documentation lints too, and its public items are documented as a published crate's are: that is
the cost accepted. One table is what every crate shares, so a lint the table gains reaches every
crate. A table of `xtask`'s own, without `workspace = true`, which cargo accepts, would keep it out
of the documentation lints, at the cost of a second copy of `unsafe_code`, which
`design@agent-skills@no-security-axis` asks of every crate, and of a lint the workspace's table
gains later not reaching it unless that copy is edited too.

The nearest rival, a table of the documentation lints in each published crate's manifest, is
refused by cargo: a crate's `[lints]` cannot take the workspace's table and add lints of its own,
so each published crate would repeat every lint of the table, `unsafe_code` included, and the
crates would stop sharing one table, `rejected@knowledge-architect@lint-table-per-published-crate`.
Observed on cargo 1.98.0, and re-taken by a workspace whose one member declares
`[lints] workspace = true` and, beside it, `[lints.rust] missing_docs = "warn"`: `cargo check` fails
to load the member's manifest, with "cannot override `workspace.lints` in `lints`".

### A test holds its scratch directory in a guard, so a run that ends, passing or failing, leaves nothing in the temporary directory `##scratch-removed-by-a-guard`

A scratch directory a test makes, in the temporary directory or elsewhere, is a `tempfile::TempDir`
whose name opens with `klarch-`, held by the test or by the value it works through, and removed when
that value is dropped. The lint of `path@knowledge-architect@clippy.toml` refuses a call of
`std::env::temp_dir`, so the gate stops a directory made by hand, and the sentence of
`skill@klarch-development@gate-in-this-repository` holds what the lint does not see.

The directory a guard is made in, where it is not the temporary directory, is no scratch directory: a
test makes it when it is absent and leaves it, inside a build directory that git ignores. Four test
files make one: `CARGO_TARGET_TMPDIR` in `path@testing@tests/checks_over_mocks.rs`,
`path@testing@tests/suffixed_references.rs` and `path@testing@tests/scaffold.rs`, and
`path@elsewhere@crates/cli/target` in `path@cli@tests/fixture_pin.rs`.

A failed assertion unwinds the test, which drops the guard and skips every statement after the
assertion, so a removal written at the end of the test, the nearest rival, is not run by the test
that fails. A guard in a `static` is never dropped, so a copy that the tests of one process share
through one stays after them, and a `static` holds computed results alone. The crate testdir,
`rejected@knowledge-architect@testdir-for-test-directories`, holds no guard and keeps the directories of
the last runs. A killed process drops nothing: what it leaves is
`design@knowledge-architect@nothing-sweeps-a-killed-run`, and the prefix is how a directory its tests
made is found. The name `tempfile` gives by default says nothing of whose a directory is. A directory
`/tmp/klarch` shared by every run needs writing rights arranged between the users of a machine, and
gathers little once a guard removes the files, which the prefix gathers without it.

The measurement: with a `TMPDIR` that names a new directory, `cargo test --workspace` leaves that
directory empty, and a run of the tests of `testing` in which some are made to fail leaves it empty
too. An entry left by either, or by a failed test of any package, reopens the decision.

A full temporary directory fails the builds and the tests of every session on the machine, and a
mutation run reads such a failure as `caught`, per
`issue@mutate@an-environment-failure-reads-as-caught`. Leaving the cleaning to the machine loses to
the failure met: directories of the suite's accumulated until the inode table of a temporary
directory was full, and builds failed there for lack of space. Every scratch directory in the target
directory, `CARGO_TARGET_TMPDIR`, fails for a test whose project must lie outside every worktree,
since that directory is inside this one.

### No normal dependency brings `tempfile` into the build of `testing` or of `mutate` `##tempfile-for-tests-alone`

The tests of an extension depend on `testing`, per `design@knowledge-architect@testing-crate`, and a
maintenance crate that carries the hand mutation depends on `mutate`, per
`design@knowledge-architect@mutation-command-host`, so a normal dependency of either, or of a crate in
the build of either, enters the build of each such project. `tempfile` is a dev-dependency of both, and
of the crates of this workspace in those builds that take it, such as `check`, and
`cargo tree -i tempfile -p knowledge-architect-testing -p knowledge-architect-mutate -e normal --target all`
prints no package, which checks the whole of each build.

The nearest rival is `tempfile` as a normal dependency of `mutate`, for the one site of our code in
those builds that could make a directory in the temporary directory: the scratch in which a `--patch`
run plans its mutant. The scratch is inside the recovery record that the run claims before it makes
one, `path@mutate@src/run.rs`, in the git directory, per
`design@mutate@record-lives-in-the-git-directory`, so a run killed there, or one that panics, leaves it in a claim that
`restore --discard` drops, per `design@mutate@discard-is-the-callers-word`. `tempfile` would remove its
directory on a panic and leave it in the temporary directory after a kill.

That argument covers that one site. Other code that needs a directory is not decided here, nor is a
package outside those builds: a site with no directory of its own to write in is argued when it is met.

### Nothing of this repository sweeps what a killed test run leaves `##nothing-sweeps-a-killed-run`

A killed process drops no guard, per `design@knowledge-architect@scratch-removed-by-a-guard`. The
directories that the tests of a killed run made stay in the temporary directory, where their prefix
finds them, and are removed by hand or by the machine. No test looks for an earlier run's directories,
and no crate of this repository is made to remove them.

They are the directories its running tests held, so their number grows with the number of test
threads. Each holds a copy of a mock or a project that a test wrote. The scaffold test's build is in
`CARGO_TARGET_TMPDIR`, on disk, where a killed run leaves it until `cargo clean`. A toolchain that the
tests start, a linker or rustdoc, keeps files of its own in the temporary directory while it works, and
a kill can leave them there, under names that do not open with the prefix; no shape weighed here
removes them.

The command that re-takes it: start `TMPDIR=<a new directory> cargo test --workspace` in a process
group of its own, send the group `SIGKILL` with `kill -9 -- -<group>` while its tests run, then read
the directory with `ls` and `du`. A directory made by a test whose name does not open with the prefix,
or a test that holds a build there, reopens the decision.

The rivals that remove a killed run's files:

- `rejected@knowledge-architect@mod-tempdir-for-its-sweep`, the nearest: it needs no code of ours, and
  ties the tests to a crate that is young and little used;
- a sweep by a lock file: each process holds a lock on a file for as long as it lives, and a later one
  that takes the lock removes that process's directory. It works on Linux, and needs code of ours:
  - about 100 lines, in a crate of ours around `tempfile`, published or not, since each package that
    makes such a directory needs it;
  - a race between the moment a process creates its lock file and the moment it locks it, when another
    process's sweep could take the lock and remove a directory in use, which needs a retry and a test;
- `rejected@knowledge-architect@testdir-for-test-directories`, which removes by count, and loses to
  `design@knowledge-architect@scratch-removed-by-a-guard`.

The sweep is all that a crate of ours would factor, so its cost falls on the sweep alone. `tempfile`
creates, names and removes a directory, and a test asks for one with one call, which
`grep -rnoE 'TempDir::(with_prefix_in|with_prefix)\(' --include=*.rs crates tools` lists. The helpers
around those calls build the fixtures of their own file's tests. The lines that some of them repeat
prepare a git repository, join a path or write a file, and neither make nor remove the directory. The
lines that make `CARGO_TARGET_TMPDIR` sit in one package, `testing`. So a crate with no sweep would hold a
function of one line, which writes the prefix, for the cost of a Component with its documents that takes
no decision, against `skill@knowledge-architect-component-creation@component-criteria`. Code that several
packages repeat to make or to remove their directories would reopen that. The owner reported having no
need soon, for the owner's other projects, of a published crate of ours with a prefix and cleanup on drop.

No fact defeats mod-tempdir or the sweep by a lock file. `tempfile` alone over mod-tempdir: the session
ranked that crate's youth and low use above a killed run's files left, which no goal ranks. `tempfile`
alone over a sweep by a lock file: the owner ranked the hassle of implementing it above the files a killed
run leaves, which no goal ranks. The readings of the two crates are in
`path@knowledge-architect@docs/grounding/temporary-directory-crates.md`.

### Every build that cargo starts inside a checkout is tied to that checkout `##a-build-is-tied-to-its-checkout`

The `[env]` table of the cargo configuration sets `KNOWLEDGE_ARCHITECT_CHECKOUT` to the checkout's
root, with `relative` and `force`. Every library root reads it with `option_env!`. A target of a
package with no library reads it itself. Every build script names it in `rerun-if-env-changed`.
`path@xtask@tests/checkout.rs` asserts that the compiled value is the checkout's root, that the
entry is relative and forced, and that every target `cargo metadata` lists is tied.

The standing argument, each point observed on cargo 1.98.0. Each is re-taken by copying a one-crate
workspace twice, building both copies into one `CARGO_TARGET_DIR`, and reading what the second
build compiles and what its binary prints:

- **Cargo reuses another checkout's build.** In the two copies, the second compiled nothing and ran
  the first's binary. `CARGO_MANIFEST_DIR` does not help: cargo does not track a variable it sets
  itself. It tracks the value of one a crate reads, so with the tie each switch between the copies
  rebuilds. The cause, from thaum's inspection of its target directory and not re-taken here: a
  workspace member's fingerprint records paths relative to its package, its path hash leaves out
  where the checkout sits, and freshness compares the current checkout's source times with the
  build's.
- **A build script's run is a unit of its own.** A library that reads the variable recompiles over
  the output of a build script run from the other checkout. The build script of the agent-skills
  crate renders each content file from the checkout it runs in, so without its own line a tied
  library includes the other checkout's text.
- **The value follows cargo's working directory, not the manifest it builds.** Cargo finds its
  configuration from where it is started, as it finds the aliases. Started in one checkout with
  `--manifest-path` naming another, it builds the other with the first one's value; started
  outside every checkout, it sets none. So the tie holds for a cargo started inside the checkout it
  builds, which is how the aliases run.
- **`force` is required.** `cargo run` exports the `[env]` table to the program it starts, and
  without `force` a cargo that program starts keeps the inherited value over its own.

The nearest rival is a separate `CARGO_TARGET_DIR` per checkout. It is an instruction, and nothing
checks that a session followed it: thaum's rejected alternatives list three runs of another
checkout's build, from two review checkouts and one probe, and thaum's own issue on the second says
whether that reviewer set the directory is not established. The tie is the prevention, and it holds
whatever target directory the session sets. The separate directory stays an instruction of the
review skill, for the rebuilds it saves and for the build lock two checkouts would otherwise wait
on. `design@check@a-foreign-build-is-refused` stays the detector. The cost is a rebuild at each
switch between checkouts that share a target directory. A single checkout pays nothing.

The design this decision did not keep:
`rejected@knowledge-architect@build-tied-to-cargo-manifest-dir`.

## 6. This repository's agent configuration

### Every finding on the workflow that this repository's own use of it produces stays in this repository, never on GitHub `##workflow-findings-stay-here`

A retrospective writes one file for the project and one for the workflow, and the workflow's file
becomes an issue on knowledge-architect's repository where the owner directs it there, per
`design@agent-skills@retrospective-destination`. Here the project is that repository, so the owner
directs the findings of both files to this repository: each is handled, opened as an entry in its
own issue registers, or closed with no change and the reason. An issue on GitHub would be an entry
in an external tracker beside the registers, against
`design@knowledge-architect@the-record-lives-in-the-repository`, and a second home for what is outstanding,
against `goal@records-reach-their-reader`, under which each recorded item has one home.

A project audit sends its findings on the installed text upstream, in a file of the shape of the
retrospective's workflow file, per `design@agent-skills@audit-outcomes`. Here the upstream is this
repository, so such a finding is edited at its source, under `path@agent-skills@content/`, with the
outcomes of a finding on the project's own text, and no upstream file is written: the file would
only carry the findings back to the session that found them. Each repair of such a finding, its
proposal and its check included, is an edit of the installed text, so it passes the standard that
`path@agent-skills@CLAUDE.md` sends every such edit through. The installed text holds no branch for
the project that publishes it, as the owner stated of this repository's use of the workflow for its
own text: the owner did not want the installed files to cater too much to that use. So the root
`CLAUDE.md` states this case, in `instructions@repository-skills`.

An item a session meets outside its task whose fix lies in the installed text or in the checker
goes, in a project that installs the workflow, to the retrospective's workflow file, per
`design@agent-skills@installed-fix-goes-upstream`. Here it takes the rows of
`primer@met-outside-the-task` as an item on the project's own text does, for the same reason: the
workflow file would only carry it back to this repository. The root
`CLAUDE.md` states this case beside the other, in `instructions@repository-skills`.

The rule is the owner's: the owner chose the rule over the list of the three members above, which
are what it admits today.

### Each finding of a workflow file this repository receives, and of its own retrospective project file, gets one of three outcomes, in a committed analysis that leaves when its last outcome is carried out `##committed-findings-analysis`

A workflow file that this repository receives, written by a retrospective or by a project audit's
agentic-workflow axis, from its own sessions or from a project that uses the workflow, and the
project file of this repository's own retrospective, are each analysed finding by finding under
`skill@knowledge-architect-retrospective-intake`, with what `skill@klarch-retrospective-intake`
adds, in a file of `path@knowledge-architect@docs/retrospective-reports/` named by the received
file's stem, the home and the life `design@agent-skills@committed-intake-analysis` gives every
project's analysis of its own file. Each finding gets one of three outcomes: handled now, opened as
an issue, or no change with the reason. The session decides and reports the outcome the argument
from the goals and the record settles, and the owner rules on an outcome only where
`goal@the-owner-decides` gives the owner its question, as the installed intake
does in every project, per `design@agent-skills@intake-outcome-authority`, since what real use
changes in the workflow is decided as that goal says, per
`goal@the-workflow-improves-through-real-use`. The installed intake's fourth
outcome, sent upstream, does not apply, since this repository is the upstream, per
`design@knowledge-architect@workflow-findings-stay-here`. A finding handled now that grows into a
design discussion has its outcome rewritten to name the plan document or the issue that carries it,
so the file still leaves.

The file is the record of the outcomes, each with its ground, the session's decision or the owner's
ruling, so every finding of a received file reaches an outcome that history keeps, per `goal@the-workflow-improves-through-real-use`. Its nearest
rival, the ledger of outcomes in the message of the commit that handles the first finding, fails
on a file whose findings all end in no change: that commit changes no file, and the rebase merge
drops a commit that changes no file, per
`design@knowledge-architect@a-record-rides-on-a-commit-that-changes-a-file`.

## 7. What the tools and the workflow hold to together

### A project's record lives in its repository, as files and commit messages, never in an external tracker `##the-record-lives-in-the-repository`

Every home the workflow gives a kind of recorded item, and every home a project gives a kind of its
own, is a file or a directory of the project's repository, and a reason recorded beside code or
agent-facing text sits in that text and in the message of its commit. An agent reads and edits the
record as it reads and edits any other file, and each commit holds the record as it stood with the
code of that commit. A discussion kept on a hosting service, such as a pull request's, is admitted:
the decisions it reached are recorded in the repository.

Three goals each give a constraint:

- `goal@records-reach-their-reader`: a recorded item is cited where it bears,
  by a reference the checker checks, so the item sits where such a reference can name it;
- `goal@documentation-stays-consistent`: in a tree that passes the checker,
  nothing cited in the texts the checker reads is missing, so what is cited is in that tree;
- `goal@agents-work-without-drift`: what agents build stays within the design
  the project has recorded, so the recorded design is readable in the checkout an agent works in,
  as it stood at the commit the agent works on.

The nearest rival keeps entries, such as what is outstanding, in an external tracker that an agent
reaches through a separate tool. The checker reads the files git lists in one tree, per
`design@model@git-supplies-the-walk`, and resolves a reference against a tree it reads so, and nothing outside one: an entry
in a tracker can be the target of no checked reference, it is not versioned with the code, and no
commit's check reads it.

### A tool of knowledge-architect that writes into a project loses nothing the project wrote `##a-tool-s-writes-lose-nothing-the-project-wrote`

A command of knowledge-architect that writes into a project neither overwrites nor removes content
the project wrote. Where a write would do either, the command refuses before its first write, or
keeps what stands and reports it. What the project wrote is every byte of its tree but three
kinds: a file at a path this version's installed text is installed to, even where it was edited by
hand, and a file of the generated list, both knowledge-architect's by their path, per
`design@check@owned-namespace-check` and `design@check@safe-fix-definition`; and what the run
itself wrote.

What the rule admits today:

- `init` and `new-component` keep each hand-written document that exists, and each refusal comes
  before the first write, per `design@create@init-keeps-existing-files` and
  `design@create@init-asks-no-confirmation`;
- `new-component` keeps every byte of the manifest it does not change, per
  `design@create@component-manifest-edit`;
- `check --fix`, `index` and `install-agent-skills` write only files of those two kinds, per
  `design@check@safe-fix-definition`, `design@check@index-takes-no-dry-run` and
  `design@check@owned-namespace-check`;
- the hand mutation writes a file's earlier content back only over the mutant the run wrote, per
  `design@mutate@restore-by-comparison`.

`goal@agents-work-without-drift` has agents carry a project's work with less
supervision, so a command an agent runs writes with no person reading first what it would replace.
`goal@every-target-project-can-adopt-it` has an existing project adopt
knowledge-architect by bringing the documents it holds into conformance, so `init` runs over a tree
that holds what the project wrote. The owner argued, with a hedge, that such a loss
makes a tool poor to use.

The nearest rival overwrites or removes, lists what it did, and leaves the recovery to git. No
commit holds a project's uncommitted content: `init --vcs none` runs where no repository exists,
and the hand mutation runs over uncommitted work, so a line printed after the write recovers
nothing.

One case is not settled: a file of the installer's namespace that the version does not ship.
`design@check@owned-namespace-check` gives it to the install, which removes it, whoever wrote it,
and so does `check --fix`, per `design@check@fix-scope`, on which `init` and `new-component` end.
The owner held, of `init`, that removing such a file where the project wrote it is a loss, which
the run refuses before it writes. `issue@create@init-outside-a-worktree-deletes-an-owned-file-silently`
holds the work that reconciles the two.

### `model`, `check`, `query`, `create` and `xtask` print a project-relative path with `/` on every system `##printed-paths-with-slashes`

A project-relative path that `model`, `check`, `query`, `create` or `xtask` prints, or writes in a repair
it suggests, is spelled with `/` on every system the tools run on, per
`design@knowledge-architect@platforms-served`, whatever call prints it, through the function of
`design@model@path-spelling-home`. That the path is project-relative is what decides. An absolute path,
or one the user gave, is printed as the system writes it, as the paths of the `--out` directory of
`worklist` are, and a manifest row or a listed name that the model refuses is printed as it was written.
`git` spells the paths it prints by a function of its own, per
`design@git@paths-to-git-with-slashes`. Two other crates print a path. Those of `transcript` are no
project's: they are absolute, or relative to the transcript directory, as `Corpus::name` of
`path@transcript@src/reader.rs` gives them. What `mutate` prints on Windows is outstanding, in
`issue@mutate@the-hand-mutation-fails-in-several-ways-on-windows`.

A reference and a markdown link are spelled with `/`, and a path that Rust joins holds `\` on Windows. So
a repair such as `path@<anchor>@<dir>\<file>`, followed there, passes the check there and fails it on
Linux. A test that compares a printed text fails where the two spellings mix, so the gates on Windows
hold the rule for each text a test reads.

The nearest rival builds every `PathBuf` with `/`: its sites are each `join` and each `push`, more than
the sites that print, and each is one to forget. A change of `Finding` alone lost: other sites print a
path, and a finding's text can hold `\` as a character of its own.

### No check and no gate reads the history before the base of the branch it judges `##no-history-beyond-the-branch`

Every check of the checker and every gate of the gates library judges the tree it is given and,
where it judges commits, the commits of the branch alone: `commits` takes an explicit range that
starts at the branch's base, per `design@check@check-reads-no-range-of-history`, and no check
compares a file with its content at a tag, a release or any commit before that base. A question to
git about the base itself is within the rule: the gate `rebased` of `path@gates@src/gates.rs`, which
`--require-rebased` runs, per `design@gates@rebase-checks-behind-a-flag`, asks whether the base the
project passes is an ancestor of `HEAD`, by `git merge-base --is-ancestor`, and a check that asks whether the range it lists is complete, as
`issue@git@a-shallow-clone-shortens-the-range-commits-judges` needs, asks the same kind of question.

A check that read past history would cost each run more with every commit the project makes, with
no bound the project controls, for every future run. `goal@every-target-project-can-adopt-it`
holds every target project as one that can adopt knowledge-architect, so a check is written for
the histories consumers have, with rewritten tags, shallow clones and imported squashes, each of
which would cost design and code of its own.

The nearest rival is a check that a released section of a changelog equals its content at the
version's tag. Its comparison with the tag reads history before the branch. The owner judged the
value of that check relatively low, believing that any review would flag a released section changed
in content easily, even without being asked to watch for that case: a judgement of expected use,
open to challenge. A narrower rival that
compares within the branch alone, and reports a released section the branch changes, cannot tell a
rewording that keeps the meaning from a change of the content that
`design@knowledge-architect@changelog-section-fixed-at-release` refuses: no comparison of bytes or
of sets tells the two apart.
