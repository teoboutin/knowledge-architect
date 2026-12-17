# knowledge-architect design: The Components and how they depend on each other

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
tests could leave, falls to `design@model@public-for-a-dependent-across-a-crate-boundary`, under which nothing becomes public for a test.

**Relies on:**

- `design@model@public-for-a-dependent-across-a-crate-boundary`

### The library code of the checker's tools asks git only through the `git` crate `##checker-asks-git-through-the-crate`

The library code of `check`, of `model`, of `query`, of `transcript`, of `create`, of `worktree-pool` and of `history` starts no git process of its own: every
question one asks git, and every operation on a repository one needs, is a function of the `git` crate, called by the code that gathers what a run reads,
prints a listing or carries out a command, never by a check, per `design@check@model-then-checks`. So the set of things the checker's tools
ask git is the crate's public functions, each an `Invocation` run by `Invocation::run`, per
`design@git@git-is-asked-through-invocation`, and the environment the crate sets there,
`design@git@repository-variables-dropped` and `design@git@index-file-variable-kept`, reaches every
question the checker's verdict depends on, which `goal@documentation-stays-consistent` needs.
`transcript`'s one question, the operations of `worktree-pool` and the reads and writes of `history` move no verdict: they hold to
the same crate, which `design@knowledge-architect@git-crate` makes the wrapper of git for these crates, so the same environment
reaches them, a worktree the pool resets is cleaned under the same rules of ignore as the walk reads, and a commit `history`
writes goes through the writer whose refusals `git` holds; that no tool needs a wrapper of git of its own is argued by no head, which
`issue@git@whom-the-git-library-serves-and-why-no-tool-wraps-git-have-no-argued-head` holds. A test of the checker may run git itself to build
its fixture.


**Relies on:**

- `design@check@model-then-checks`
- `design@git@git-is-asked-through-invocation`
- `design@knowledge-architect@git-crate`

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
what each reference names. The nearest rival, the model left inside the checker, has every tool
over the record link every check.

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
depends on `create`. The checks in one crate with the model put every check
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

**Relies on:**

- `design@knowledge-architect@create-crate`
- `design@knowledge-architect@model-crate`
- `design@query@query-depends-on-no-check`

### The install of the workflow sits in `check`, beside the check of the installed files `##install-beside-the-installed-file-check`

The logic of `install-agent-skills` sits in `check` because it writes exactly the files the last
phase compares with what the build ships, line endings apart, per
`design@check@installed-files-compared-by-bytes`. Both take that set from one function,
`shipped(manifest)` in `path@check@src/agents.rs`, so the files written and the files compared
cannot differ. The rival, the install inside `agent-skills`, makes
that crate depend on `model` for the manifest, while `model` dev-depends on it, a cycle that
`design@agent-skills@shared-test-component` avoids even among dev-dependencies.

**Relies on:**

- `design@check@installed-files-compared-by-bytes`
- `design@agent-skills@shared-test-component`

### Git is wrapped by a crate of its own rather than by a module of the checker `##git-crate`

`knowledge-architect-git`, in crates/git, wraps git for the checker's tools, the pool of worktrees
and the history commands among them: `check`, `model`, `query`, `transcript`, `create`, `worktree-pool` and `history` depend on it by
path and by exact version, per
`design@knowledge-architect@version-lockstep`, and ask git through it alone, per
`design@knowledge-architect@checker-asks-git-through-the-crate`; `cli` depends on it the same way,
for the crate's directory and package name, which it compiles in, and for the questions its own
commands ask git, as `top_level`, and `gates` for the clean tree, per
`design@knowledge-architect@gates-asks-git-through-the-git-library`, its rebase gate running git as a gate's command, which
`issue@git@tools-run-git-past-the-wrapper` lists. The crate's interface changes for reasons of its
own: a git question or a git version that another tool needs and the checker does not, as the
worktree operations `worktree-pool` composes, and the write side `history` composes, commit objects
and trees written raw, refs moved by compare-and-swap and the reword of a range's messages. It
takes decisions of its own, `register@git@design`. It is one unit with one purpose, the
direction `goal@projects-are-split-into-modular-units` gives the parts of a
project. The crate is internal, what `cli` re-exports of it being interface at `cli`'s path, per
`design@knowledge-architect@this-repository-s-consumer-interface`; which code of the project beyond
these crates asks git through it, and that no tool needs a wrapper of git of its own, are argued by
no head, which
`issue@git@whom-the-git-library-serves-and-why-no-tool-wraps-git-have-no-argued-head` holds. The nearest rival, the checker's git
module made public, puts the checker's own dependencies into the build of every tool that needs
git.

Against the default criteria of a Component, `skill@knowledge-architect-component-creation@component-criteria`: its one purpose, asking git in git's own terms
for the checker's tools, pays because the environment it sets reaches every question the checker's
verdict depends on, per `design@knowledge-architect@checker-asks-git-through-the-crate`. Its
interface changes with git, as a floor on git's version, `design@git@git-floor-for-commit-trees`
and the floor of the merge replay, which `merge_tree` checks itself, `design@git@merge-replay-needs-git-2-40`,
or an operation in git's terms a tool needs, per
`principle@an-operation-in-git-s-terms-is-the-library-s`, and stays as it is when a check or the
model changes. Its own tests sit beside its modules, in `path@git@src/`, with three test binaries of
its own in `path@git@tests/`, and the tests of the checker and of the pool over scratch repositories exercise it too, which pays because a change of git's behaviour, or
of the floor on its version, is caught in the one crate that asks git. It takes the decisions of one
domain, how git is asked, in `register@git@design`, which pays because the environment and the
version floor every question needs are decided once, not by each tool that asks git. Of the signals
of `skill@knowledge-architect-component-creation@split-signals`: it depends on no crate of the
workspace, per `design@git@the-library-brings-no-parse-of-the-model-into-a-tool-s-build`,
and each crate of the checker's tools depends on it, so no cycle forms; its dependents are not the
signal of many new dependencies, since a crate that asks git adds one dependency, on this crate,
where the rival, the checker's git module made public, would give each such crate a dependency on
`check` with the checker's own dependencies; a new question crosses its
boundary as a function on one side and its call on the other, and a change of git itself changes
this crate alone.

**Relies on:**

- `design@knowledge-architect@checker-asks-git-through-the-crate`
- `design@git@the-library-brings-no-parse-of-the-model-into-a-tool-s-build`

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
nearest rival, a module of `model`, puts into the model the decisions of a domain its purpose does
not cover, what the tools read of Cargo and how `cargo metadata` is run, beside the forms of a
project's documents.

Against the default criteria of a Component, `skill@knowledge-architect-component-creation@component-criteria`: its one purpose, reading
what the tools need of Cargo, pays because Cargo's formats then change in one crate, which the
tools call. It is cut out of `model` on the domain ground: its decisions, what the tools read of
Cargo and how `cargo metadata` is run, are about a domain the model's purpose does not cover, and
its interface, a typed read of a `Cargo.toml` and of `cargo metadata`'s output, stays as it is when
a check or a command changes. Its own tests are its unit tests over fixture manifests and a fixture output,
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

**Relies on:**

- `design@knowledge-architect@tools-read-cargo-through-the-crate`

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

**Relies on:**

- `design@knowledge-architect@cargo-reader-crate`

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

**Relies on:**

- `design@knowledge-architect@model-crate`

### The reader of the harness's transcripts is a crate of its own, which `cli` depends on `##transcript-crate`

`knowledge-architect-transcript`, in crates/transcript, depends on `git` alone among the workspace's crates, by path and by exact version, for the main
worktree's path, and takes the project's root from its caller. It takes the decisions of a domain the checks' purpose does not cover,
how a harness's transcript is read, which change when the harness's format does, and imports nothing
of them. `cli` depends on it, and offers the command, per `design@knowledge-architect@cli-crate` and `design@knowledge-architect@one-program-for-the-tools`. It serves `goal@tasks-a-tool-does-better-are-the-tool-s`, which reaches searching what a project's past sessions said.
The nearest rival, a module of `check`, puts those decisions in the checker's crate, for no design the two share.

Keep provider discovery, decoding and parentage inside this component.
A transcript can outlive the executable or account that produced it.
Reading one must remain independent of launching workers, and the same
queries must work wherever the command is embedded.

Against the default criteria of a Component, `skill@knowledge-architect-component-creation@component-criteria`: its one purpose, reading the harness's
transcripts, pays because the reader then changes with the harness's format alone. It is cut out
on the domain ground and the dependency ground: its decisions, how a harness's transcript is read,
are about a domain the checks' purpose does not cover, and it must not depend on the checks; its
interface is the command's function, which takes the project's root, per
`design@transcript@transcript-command-reads-any-project`. Its own tests are the unit tests beside its modules, the reader,
the command and the redaction among them, which pays because a harness's new format is judged with none of the checker built.
It takes the decisions of one domain, how a transcript is read, in `register@transcript@design`,
which pays because what the reader assumes of a harness's format, which no other crate needs, is
read where that format changes. Of
the signals of `skill@knowledge-architect-component-creation@split-signals`: it depends on `git` alone among the workspace's crates and `cli` on it, with no cycle; an option the command
gains crosses into `cli`'s declaration, the cost every command pays under
`design@cli@command-parsing-home`, and a format change crosses nothing.

The redaction of `show --redact`, per `design@transcript@show-redacts-private-data`, changes with a
new kind of private data besides a new value of the format: it is a side domain of the crate, the
module `path@transcript@src/redact.rs`, which the component criteria admit, and that cost is taken. It
does not change apart from the reader, against the purpose criterion a crate of its own would meet:
part of its rule is the harness's own format, the encoded form of a path, per
`design@transcript@home-paths-from-tilde`, and it takes no decision outside what a printed
transcript holds. The nearest rival, a crate of its own for the redaction, would change with the
reader's format all the same. The location of the user-level file, per
`design@transcript@user-level-redaction-file`, is part of the redaction while that file is the only
user-level file the product has: it serves the redaction alone and changes with it. A second
user-level file reopens where the location lives, then a decision of the root.

**Relies on:**

- `design@knowledge-architect@one-program-for-the-tools`
- `design@transcript@home-paths-from-tilde`

### Work owns the local record across operations `##work-component`

The `work` Component and its crate `knowledge-architect-work` preserve a purpose
across sessions. They own identity, concurrency, recovery, evidence and its
retention. A checkout can serve many purposes and disappear before one ends.
The pool manages checkout leases and has no way to decide when evidence about a
purpose is obsolete. A project walk reads versioned knowledge. Requiring SQLite
and a writable checkout to read that knowledge would couple every check to a
session's private state.

Work depends on `git` for the shared root. It has no dependency on a command,
agent provider or activity. Its own tests exercise two connections, migration
failure, independent identities and corrupted evidence. The alternative of
embedding persistence in each activity would require the same interruption
and identity rules in every activity. Here a change to the journal format
can leave callers alone and a new activity can reuse it without introducing a
cycle. Its library is internal per
`design@knowledge-architect@this-repository-s-consumer-interface`.

### Agents defines independent execution `##agents-component`

The `agents` Component and its crate `knowledge-architect-agents` own
the request, observations and interpretation shared by worker adapters.
A worker can deliver a report without proving any project claim. Keep
that distinction in one place so a new provider cannot silently change
the test for a complete delivery. The crate depends on neither Work
storage nor a provider. The caller correlates the attempt with durable
state. Scripted execution uses the same contract without needing a
project or credentials. The library is internal per
`design@knowledge-architect@this-repository-s-consumer-interface`.

### Harnesses groups adapters without a runtime dependency `##harnesses-component`

The `harnesses` Component groups shared adapter decisions. A separate
Component holds each provider's protocol and operational assumptions.
A single crate would couple callers to every provider. Splitting a
provider by tool would scatter the knowledge needed to change one
installation or authentication path.

The `claude` and `codex` Components hold `knowledge-architect-claude` and
`knowledge-architect-codex` respectively. Both implement
the worker contract from `agents`. Neither the common contract nor the
project reader depends on either implementation. Both adapters are internal
per `design@knowledge-architect@this-repository-s-consumer-interface`.

### Methodology selects instructions independently of delivery route `##methodology-component`

The `methodology` Component and `knowledge-architect-methodology` crate
assemble guidance from explicit inputs. The caller supplies observed
facts, project sources and delivery limits. Keeping selection and bounded
delivery together gives workers and interactive sessions the same handling
of additions and omissions. Putting either in a provider or a command
would require other callers to reproduce its decisions. This library
is internal per `design@knowledge-architect@this-repository-s-consumer-interface`.
The existing skill installer serves the live suite during the transition.

### Orchestration relates project evidence to worker results `##orchestration-component`

The `orchestration` Component and `knowledge-architect-orchestration` crate
own the consequences of activity-specific observations. Query can check
an entry quotation but cannot decide when a search has covered its work.
Work can preserve a concern without knowing which reports must arrive.
Putting search policy in either would make that library depend on the
other and on the worker protocol. Compose them here and leave provider
selection to the application. This library is internal per
`design@knowledge-architect@this-repository-s-consumer-interface`.

### One crate manages a clone's shared worktrees for `cli` through `git` `##pool-component`

`knowledge-architect-worktree-pool`, in crates/worktree-pool, manages the worktrees
a clone shares across sessions. It places new working files under the principal
checkout and keeps slot state and take records in Git's common directory. It chooses
and leases detached slots, resets them, assigns scratch directories and build job
counts, lists the pool and prunes it. It also creates a worktree on a new branch for
a session, per `design@worktree-pool@feature-worktree-verb`. Each verb has a typed
function. The crate depends on
`git`, by path and by exact version, and on no other crate of the workspace, per
`design@worktree-pool@pool-depends-on-git-alone`, and asks git through it alone, per
`design@knowledge-architect@checker-asks-git-through-the-crate`. `cli` depends on it, and offers the command
`klarch worktree`, per `design@knowledge-architect@cli-crate` and `design@knowledge-architect@one-program-for-the-tools`. It
serves `goal@tasks-a-tool-does-better-are-the-tool-s`, which reaches making and reusing the worktrees and scratch directories
of a batch of agents, a task that follows from a commit and a list of agents with no judgement, and making a session's
feature worktree, which the tool took in on the owner's word.

Against the default criteria of a Component, `skill@knowledge-architect-component-creation@component-criteria`: its one
purpose, managing the worktrees of one clone, pays because their location is decided once, in
`design@worktree-pool@pool-location` and, for the feature worktrees,
`design@worktree-pool@feature-worktrees-under-the-common-directory`, and computed once, and the decisions of a slot's life, from its take to its prune,
change together and apart from every other crate's. It is cut out on the domain ground: no existing Component's purpose covers the pool,
`check`, `query` and `create` taking decisions about a project's documents and `git` holding no function that decides for a
tool's matter, per `principle@an-operation-in-git-s-terms-is-the-library-s`, which keeps the worktree operations the pool
composes in `git` and the choices among them here. The use ground does not hold, since `cli` is its one user. The
dependency ground holds against three of the would-be holders: `check`, `query` and `create` depend on `model`, a dependency
the pool must not have, per `design@worktree-pool@pool-depends-on-git-alone`; it fails against `git`, which the pool depends
on, so the domain ground alone keeps the pool out of `git`. Its own tests are
the unit tests of its verbs over scratch repositories, each verb's logic taking the time as an argument, and
`path@worktree-pool@tests/closed_stdout.rs`, which pays because a race of two takes, a lease's age or a prune's skip is judged
with none of the checker built. It takes the decisions of one domain, where the clone's worktrees lie,
how the pool's slots are leased, reset and kept, and how a feature worktree is made, in `register@worktree-pool@design`, which pays because what the installed text and a saved workflow rely on of a take is decided
in one home. Of the signals of `skill@knowledge-architect-component-creation@split-signals`: it adds one dependency,
`cli` on it, as `transcript` does, and depends on `git` alone, so no cycle forms; an option a verb gains crosses into `cli`'s
declaration, the cost every command pays under `design@cli@command-parsing-home`, and a change of the pool's logic crosses
nothing.

A feature worktree shares no lease, no slot state and no take record with a slot, so a crate of its own for it was weighed:
it would copy the location or depend on the pool for it, and every change of the location would cross that boundary.

The nearest rivals lose. One Component shared with the history tasks a session runs, such as the commands that rewrite
a branch's history, `design@knowledge-architect@history-crate`, groups a list
of tasks, not one purpose. The pool's logic in `check`,
`query`, `create` or `git` puts its decisions in a crate whose purpose head covers another domain.

**Relies on:**

- `design@knowledge-architect@one-program-for-the-tools`
- `principle@an-operation-in-git-s-terms-is-the-library-s`
- `design@worktree-pool@pool-depends-on-git-alone`

### The pool's crate is `worktree-pool` and its command `klarch worktree` `##worktree-pool-and-klarch-worktree-names`

The Component, its directory crates/worktree-pool and its package `knowledge-architect-worktree-pool` are named
`worktree-pool`, and the command `cli` declares for it is `klarch worktree`, whose verbs the heads of
`register@worktree-pool@design` decide. Both names meet every criterion of `skill@knowledge-architect-component-creation@component-naming`, as their
rival does: `worktrees` for the crate and `klarch worktrees` for the command.

`worktree-pool` and `klarch worktree` over `worktrees` and `klarch worktrees`: the owner ranked a crate's name that sets
the pool apart from the worktree operations that stay in `git` above a crate and a command that share one word, as
`transcript` and `klarch transcript` do, which no goal ranks.

### The history commands are a crate of their own, on `git`, which `cli` depends on `##history-crate`

`knowledge-architect-history`, in crates/history, holds the commands that rewrite a branch's history and answer queries
over it, `klarch history <subcommand>`: the range and its base, the plan and `--apply`, the verification after a rewrite,
the backup ref and the compare-and-swap move of the branch that every rewrite shares, and each command, behind one typed
function per command. It depends on `git`, by path and by exact version, and on no other crate of the workspace, per
`design@history@history-depends-on-git-alone`, and asks git through it alone, per
`design@knowledge-architect@checker-asks-git-through-the-crate`. `cli` depends on it, and offers the command
`klarch history`, per `design@knowledge-architect@cli-crate` and `design@knowledge-architect@one-program-for-the-tools`.
No other crate does: `cli` implements its hook, which writes a commit's generated files again, over the function `check`
publishes, per `design@check@check-publishes-the-generated-files-of-a-commit`. The rival, `check` implementing the hook,
adds an edge from `check` to the history crate; the hook's substance is `check`'s list and tree assembly, which `check`
publishes either way, so `check` depends on no command crate. It
serves `goal@tasks-a-tool-does-better-are-the-tool-s`, under which the owner took in the history tasks the commands do,
and `goal@branch-work-shaped-for-review`, which the commands serve as means: what to shape is a judgement no command
makes, and how to rewrite the commits once it is made follows from the commits and the arguments with no judgement.

Against the default criteria of a Component, `skill@knowledge-architect-component-creation@component-criteria`: its one
purpose, editing and reading a branch's history for an agent, pays because the decisions every rewrite shares, the
range, the plan, the backup ref, the verification and the move, change together and apart from every other crate's. It
is cut out on the domain ground: no existing Component's purpose covers the commands. `query` reads "a project's
record, or the changelogs of its dependencies", per `design@knowledge-architect@query-crate`, and the commits and blobs
of a branch are neither; `check` and `create` take
decisions about a project's documents; and `git` holds no function that decides for a tool's matter, per
`principle@an-operation-in-git-s-terms-is-the-library-s`, which keeps the write side and the reads the commands compose in
`git` and the choice of which commits, with which messages, and what the verification must find here. The use ground does
not hold, since `cli` is its one user. The dependency ground holds too: the commands run in a repository no
manifest governs, per `design@check@installed-binary-version-check`, so the crate builds and runs without the model,
which a module of `check` or `query` would bring into its build. Its own tests are the unit tests beside its modules over
scratch repositories and `path@history@tests/index_file.rs`, with the tests of `path@testing@tests/` that drive the
binary, which pays because a rewrite's plan, its refusals and its verification are judged with none of the checker
built. It takes the decisions of one domain, how a branch's history is rewritten and read safely for an agent, in
`register@history@design`, which pays because what every rewrite keeps, the old head and the tree at HEAD among it, is
decided in one home that slices adding commands extend. Of the signals of
`skill@knowledge-architect-component-creation@split-signals`: it adds one dependency, `cli` on it, as `transcript` and
`worktree-pool` do, and depends on `git` alone, so no cycle forms; an option a command gains crosses into `cli`'s
declaration, the cost every command pays under `design@cli@command-parsing-home`, and an operation in git's terms it
needs crosses into `git`, the cost the principle accepts.

The nearest rivals lose. The commands in one Component with the pool of worktrees group a list of tasks, not one
purpose. The queries in `query` put the reading of a
branch's blobs in a crate whose purpose head covers another domain.

**Relies on:**

- `design@knowledge-architect@one-program-for-the-tools`
- `principle@an-operation-in-git-s-terms-is-the-library-s`
- `design@check@check-publishes-the-generated-files-of-a-commit`
- `design@check@installed-binary-version-check`
- `design@knowledge-architect@query-crate`

### Creating a project, or a Component in one, is a crate of its own, above the checks `##create-crate`

`knowledge-architect-create`, in crates/create, holds `init`, `new-component` and `init --rust`, and depends on `check`, since
each run inside a worktree ends as `check --fix` ends, on `model`, `git`, and `agent-skills` for the snippets it writes, by path and by exact
version. `cli` depends on it. It has a purpose and a design of its own, per `goal@projects-are-split-into-modular-units`, which directs a project into units that each serve one purpose: a project is created, or a Component added to one, by one command, per `design@create@init-command` and `design@create@component-command`. It serves `goal@every-target-project-can-adopt-it`, under which a new target project, which adopts knowledge-architect from its first commit, is served first. The cost is what `check` publishes for it, under
`design@check@the-facade-publishes-what-a-consumer-needs`. The nearest rival keeps it in `check`, whose design then takes the
decisions of what a new project holds, a domain the purpose of the checks does not cover.

Against the default criteria of a Component, `skill@knowledge-architect-component-creation@component-criteria`: its one purpose, writing what a new project or a
new Component holds, pays because a new target project is served from its first commit by one
command. It is cut out of `check` on the domain ground: its decisions, what a new project holds,
are about a domain the checks' purpose does not cover, and its interface, the functions of `init`,
`new-component` and `init --rust`, stays as it is when a check's logic changes. Its own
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
`design@agent-skills@top-level-binary-crate`. The same crate serves the workflow protocol under
`design@cli@workflow-interface`. Both transports use the project's pinned
executable and extension registry. A second binary would need its own
origin checks and extension wiring. `cli` flattens no command of `gates`,
per `design@knowledge-architect@build-or-test-tools-outside-klarch`. The rival, the library and the binary as one crate, saves no
dependency once the commands span crates.

Against the default criteria of a Component, `skill@knowledge-architect-component-creation@component-criteria`: its one purpose, the program's public commands and transports, pays
because each frontend of this project then pulls the logic from the crates below with no parser in them. It is
cut out because no crate that contributes a command can hold the commands' declarations and their
dispatch, per `design@cli@the-commands-are-a-library-module`: holding them, it would depend on every
other such crate, a cycle with each one that depends on it, as above. Its own tests are
`path@cli@tests/init.rs`, `path@cli@tests/fixture_pin.rs` and `path@cli@tests/public_paths.rs`,
with the unit tests of its parsing, which pays because a command line is judged by running the
binary, which this crate alone builds. It takes the decisions of one domain, how the command line is
built, in `register@cli@design`, which pays because the conventions every command's flags follow
are decided once, not in each crate that contributes a command. Of the signals of `skill@knowledge-architect-component-creation@split-signals`: it depends on
every crate that contributes a command, the many-dependencies signal, which a crate above them all
has by construction and which keeps the graph free of the cycle its rival forms; every new command
crosses its boundary, touching the crate of its logic and this one, the cost
`design@cli@command-parsing-home` accepts against each crate parsing its own commands, and a
change of a command's logic alone crosses nothing.


**Relies on:**

- `design@cli@command-parsing-home`
- `design@agent-skills@top-level-binary-crate`
- `design@cli@the-commands-are-a-library-module`

### Every tool of knowledge-architect that a target project runs is a command of `klarch`, but one whose result needs the project's build or its tests `##one-program-for-the-tools`

`klarch` is the one program through which a target project runs the tools of knowledge-architect:
the checks, the listings of the record and its search, the reader of the transcripts, the pool
of worktrees, the history commands and `changelog` are its commands, and a tool added later is one more, but for
`design@knowledge-architect@build-or-test-tools-outside-klarch`. It serves
`goal@adoption-is-easy`, under which a person or an agent finds what to do where they already
look for it: one program's `--help` lists every tool, where a program per tool puts more
executables to find and to tell apart, a prefix on each name avoiding a collision only by becoming a
set of subcommands that no one `--help` lists.

The fact that defeats the nearest rival, one program per tool, such as a binary of its own for the
transcripts: a command of `klarch` reaches every target project by its pin move alone. Every binary
that offers the checker flattens `cli::Command`, per `design@cli@the-commands-are-a-library-module`,
and a Rust project's maintenance crate offers it as one subcommand, `klarch`, as the main its setup
shows does, `path@agent-skills@snippets/xtask-main.rs`; a tool beside it reaches a project only once
that project adds a subcommand to the main of its maintenance crate, or installs a second program,
a change per tool in every project. The refusals a binary owes before any command, of a build from
another checkout and of a version other than the pin, per `design@check@a-foreign-build-is-refused`
and `design@check@installed-binary-version-check`, are then made once, in one program: both where a
manifest is found, and, where none is, the build-origin refusal alone, for the commands that run
there, `init` and `history`.

In a Rust project, `cargo klarch` runs `klarch` as a subcommand of the maintenance crate's one
binary, whose `--help` lists it beside the gates and the hand mutation, so the argument from
`goal@adoption-is-easy` holds there for those tools too, and the reach by the pin move is what
places a tool in `klarch` rather than beside it. Each tool adds to the build of `klarch`, which a
pin move rebuilds in release mode: a cost not measured.

**Relies on:**

- `design@cli@the-commands-are-a-library-module`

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

The fact that defeats the nearest rival, a `gates` command of `klarch`:
`klarch` locates the manifest and
refuses a version other than the pin before it dispatches any command but `init`, and `history`
where no manifest of the repository is found, per
`design@check@installed-binary-version-check`, and a manifest that is no TOML refuses the locate
itself (`Manifest::find` in `path@model@src/manifest.rs`), each with exit 2. Hosted there, the gates
and the hand mutation would not run in a checkout in that state, where the gates are what report
it, beside the build, the lints and the tests. Neither tool needs the checker:
`cargo tree -e normal -p knowledge-architect-gates --depth 1` lists `clap` and
`knowledge-architect-git`, whose own dependencies hold no crate of this workspace, and the same for
`knowledge-architect-mutate` lists `clap` alone. `history` skips the refusals only where no manifest of the repository is found,
so it is no exception here: a broken manifest refuses it too, where the gates must still run.

**Relies on:**

- `design@check@installed-binary-version-check`

### The harness an extension's tests need is a published crate of its own `##testing-crate`

`knowledge-architect-testing`, in crates/testing, publishes what an extension's tests need, since a project tests its extension as `check` tests
its own checks, per `goal@projects-add-their-own-checks`. It depends on `check`, by path and by exact version. An extension's tests add it
to their dev-dependencies, and no crate of the workspace depends on it, per
`design@knowledge-architect@no-crate-depends-on-testing`.
The published crate over `rejected@knowledge-architect@harness-kept-in-check`: the owner ranked a
harness that an extension's tests do not pull separately, which the owner reported believing less
natural, above one change of import and one more dependency for each extension's tests and one
first publish for the crate, which no goal ranks.

Against the default criteria of a Component, `skill@knowledge-architect-component-creation@component-criteria`: its one purpose, the means an extension's tests
and this repository's integrated tests share to run the checks over a project, pays because a
fixture is then written once, per `design@knowledge-architect@mock-projects-in-one-crate`. Its
interface, the harness that re-exports the items of `check`'s module `run`, changes on its own when the means a
test uses change, and stays as it is when a check changes. Its own tests are those of its `tests/`,
the mock projects' among them, which pays because a run over a whole project, whose fixtures no
crate below holds, is judged in one place. It takes the decisions of one domain, where a test of the
program sits, in `register@testing@design`, which pays because a session that adds a test reads
there which crate the test belongs to. Of the signals of `skill@knowledge-architect-component-creation@split-signals`: it depends on `check` alone, and no crate
depends on it, per `design@knowledge-architect@no-crate-depends-on-testing`, so no cycle forms, its
dev-dependencies included; a split of the published harness from the unshipped tests would have the
tests depend on the harness, a dependency between the parts, for two parts that change together when
the means of running over a project changes.

**Relies on:**

- `design@knowledge-architect@mock-projects-in-one-crate`
- `design@knowledge-architect@no-crate-depends-on-testing`

### No crate of the workspace depends on `testing`, a dev-dependency included `##no-crate-depends-on-testing`

`path@testing@tests/dependency_rules.rs` holds that no crate of the workspace names `knowledge-architect-testing`.
The unshipped tests of `testing` dev-depend on `cli`, `model`, `agent-skills` and `gates`, by path alone, which publishing drops, per
`path@agent-skills@docs/grounding/crate-boundaries.md`, so the graph holds no cycle, dev-dependencies included, as `design@agent-skills@shared-test-component` asks. So where a test of
the binary sits, `design@testing@binary-tests-in-testing`, is what this direction rests on.
The nearest rival, `cli` depending on `testing` to offer the harness under its own paths, makes a cycle with the tests of `testing` that use `cli`.

**Relies on:**

- `design@agent-skills@shared-test-component`
- `design@testing@binary-tests-in-testing`

### This repository's mock projects and the tests over them sit in one crate, not in the crates they test `##mock-projects-in-one-crate`

`testing`'s `tests/` holds the mock projects and the tests of `klarch`'s crates that need the shared means of running over a project, the mock projects themselves among those means, and no crate's test loads a project kept in another crate. A crate's own test may keep a small project of its own. Integrated tests moved out of
the unit tests, and sometimes out of the crates, test the public API, per `principle@integrated-test-through-public-api`, and one crate might keep others from duplicating fixtures or reaching into another's, the shape of `design@agent-skills@shared-test-component`. No package ships them, per
`design@knowledge-architect@package-include-whitelist`. The nearest rival, the mock tests kept as a unit-test module of each crate, reads internals a consumer cannot, and needs either a copy of each mock or a path into another crate.

**Relies on:**

- `principle@integrated-test-through-public-api`
- `design@agent-skills@shared-test-component`

### A typed command returns what it did as a value, which a renderer prints once and turns into the exit code `##a-typed-command-returns-its-outcome`

Each command's function takes the domain's types, names no clap type, prints nothing, and returns a
value holding what it found, what it wrote and what it refused; its `Err` is a could-not-run that did
nothing. A renderer prints the value once and returns the exit code, in the meaning
`principle@exit-code-ladder` gives each code, and ends the process with exit 2 on a closed stdout.
The checker's commands, in `check`'s module `commands`, return their outcomes to its `render`, which
`cli` and `create` call. The commands of `query`, `transcript`, `worktree-pool`, `create` and
`history` still print as they work, a divergence
`issue@knowledge-architect@a-typed-command-prints-and-exits-rather-than-returning-data` records.

The rival, a function that prints as it works and returns its exit code, loses: a test of what a
command did then reads printed text or runs the binary, against
`principle@integrated-test-through-public-api`, and a frontend of this project that is no command
line, should one be written, receives stdout and a process exit. Its cost, a rewrite of the printing
sites, some inside a write loop, with the order of what `check --fix` lists at risk, is met by an
outcome that lists the files a command wrote in the order it wrote them.

**Relies on:**

- `principle@integrated-test-through-public-api`
- `principle@exit-code-ladder`

### A combination of arguments the domain refuses is a type of the domain, refused while parsing and again by `cli::run` `##a-refused-argument-combination-is-a-domain-type`

A command is parsed in `cli` and its logic takes a domain's types, per
`design@cli@command-parsing-home`. A combination of arguments the domain refuses is a type of the
domain that cannot hold it, as `design@check@fix-with-staged` is, and `cli`'s declaration refuses it while parsing.
`cli::run` refuses a value of an `*Args` struct that holds one, since those structs are public and a value of one can
reach it without clap, with exit 2 before any work, as `principle@a-refusal-by-arguments-writes-nothing` has an invocation refused, and a test holds
the declaration and the conversion each, so a drift between them fails one.

**Relies on:**

- `design@cli@command-parsing-home`
- `principle@a-refusal-by-arguments-writes-nothing`

### A check the value alone decides is made by the declaration while parsing, unless the value names something in the project or is what the command is asked about `##a-value-alone-is-checked-while-parsing`

**A check that needs the value alone is made by the declaration, while parsing**, as
`design@agent-skills@top-level-binary-crate` has `cli` apply the checks that can be made while parsing: a date an
argument takes, a regular expression an argument takes, the form of the name of a project a command creates. Whether a
value is valid in the project is the tool's to answer, since finding out may take the tool's own logic; so is a value
that names something in the project, or that the command is asked about, whatever its form. A rule the tool's own type
holds stays in the tool's crate: the declaration spells it, as a value parser that calls the rule does.

**Relies on:**

- `design@agent-skills@top-level-binary-crate`

### A crate of commands that may not depend on the checks holds a copy of the writer to stdout, rather than a crate of its own holding it `##a-copy-of-the-writer-per-crate`

Whatever prints a command's output, the command as it works or a renderer, needs what ends a run
with exit 2 on a closed stdout, per `principle@exit-code-ladder`. `query`, `transcript`, `worktree-pool` and `history` may depend on nothing of the checks, per `design@query@query-depends-on-no-check`, `design@knowledge-architect@transcript-crate`, `design@worktree-pool@pool-depends-on-git-alone` and `design@history@history-depends-on-git-alone`, and the one crate
below them is `git`, which `principle@an-operation-in-git-s-terms-is-the-library-s` keeps to operations stated in git's own terms. So `check`, whose copy is its renderer's, `query`, `transcript`, `worktree-pool` and `history` each hold the writer, with a test per copy, and `create`, which
depends on `check`, a macro over `check`'s.

A copy per crate over a crate of its own for that one function, which no goal ranks: the session ranked the rival's
cost, the fixed cost of a published crate, a placeholder, a changelog and a version in lockstep, for a name no plan
proposed, and the move of every copy into it, above the choice's cost, one reason at five sites, which a test per copy
holds. The component-creation skill's default, printing in the Component that defines the data, leans against the
rival by a default, not a rule. A copy that serves commands still printing as they work, per
`issue@knowledge-architect@a-typed-command-prints-and-exits-rather-than-returning-data`, becomes its crate's renderer's
when those commands return outcomes, per `design@knowledge-architect@a-typed-command-returns-its-outcome`.


**Relies on:**

- `principle@exit-code-ladder`
- `design@query@query-depends-on-no-check`
- `design@knowledge-architect@transcript-crate`
- `design@worktree-pool@pool-depends-on-git-alone`
- `design@history@history-depends-on-git-alone`
- `principle@an-operation-in-git-s-terms-is-the-library-s`

### No binary restores `SIGPIPE`'s default action, so each write handles a closed pipe itself `##sigpipe-stays-ignored`

The Rust runtime ignores `SIGPIPE` before `main`, as
`cargo test -p knowledge-architect --test closed_stderr` measures: its run of `klarch` with stderr
on a pipe whose reader has closed exits 2, where a process killed by the signal would have no exit
code. The test measures the runtime only while the standard library's `Command` resets `SIGPIPE`
to its default action in the child, as it does today; without that reset the child would inherit
the test harness's ignored signal. No binary of the workspace restores its default action, so a write to a pipe whose reader
has closed returns `ErrorKind::BrokenPipe`, and each write handles that failure itself. A write to stdout goes through a writer that ends the run
with exit 2, per `design@knowledge-architect@a-copy-of-the-writer-per-crate`; a write to stderr
ignores its error, per `design@knowledge-architect@stderr-written-with-its-error-ignored`.

The nearest rival restores `SIGPIPE`'s default action at start. It loses on two facts. The process
then dies by a signal, with no exit code of its binary's contract: `principle@exit-code-ladder` for
`klarch`, and, for a project's maintenance tool, `design@gates@verdict-from-each-gate-s-own-result` and
`design@mutate@report-not-gate`. And the signal would also kill the process on a write to a git
child that exited early, where `path@git@src/invocation.rs` reads the error and reports git's own
message.

**Relies on:**

- `principle@exit-code-ladder`
- `design@gates@verdict-from-each-gate-s-own-result`
- `design@mutate@report-not-gate`

### A write to stderr ignores its error, never through `eprintln!` or `eprint!` `##stderr-written-with-its-error-ignored`

A write to stderr is `let _ = writeln!(std::io::stderr(), ...)`, its error ignored. A write to a
closed pipe returns an error, since no binary restores `SIGPIPE`'s default action, per
`design@knowledge-architect@sigpipe-stays-ignored`. A message lost on a closed stderr is lost to no
reader, since none reads it.

The nearest rival writes with `eprintln!` and `eprint!`, the standard macros. They panic where
their write fails: the process then exits 101, a code that none of the contracts below holds.

The rule follows the binary rather than the crate: it binds every write to stderr in the code a
binary runs under a contract on its exit code, which a panic's 101 breaks. Each crate whose code
writes stderr runs under one:

- `cli`, `check`, `query`, `create`, `transcript`, `worktree-pool` and `history` run in `klarch`,
  whose exit code `principle@exit-code-ladder` governs;
- `gates` runs in a project's maintenance tool, this repository's included, where every stdout and
  stderr write of a gates run is best-effort, so a write error never changes the exit code, per
  `design@gates@verdict-from-each-gate-s-own-result`; the maintenance tool writes stderr through the gates'
  `complain`;
- `mutate` runs in the maintenance tool, whose exit code says whether the run started and whether
  the tree is owed a look, per `design@mutate@report-not-gate`, and where a panic between the
  mutation and the restore would leave the target mutated, as `path@mutate@src/print.rs` states;
- the setup snippet of `agent-skills` is the main of a project's maintenance crate, which exits 2
  where it finds no project, per `design@gates@a-refusal-exits-two`.

Test code is outside the rule, since no decision governs the exit code of a test. A doc example a
binary copies, and the setup snippet, state the reason in their own comment rather than citing this
head, since they land in another project, where no reference to this one resolves.

**Relies on:**

- `design@knowledge-architect@sigpipe-stays-ignored`
- `principle@exit-code-ladder`
- `design@gates@verdict-from-each-gate-s-own-result`
- `design@mutate@report-not-gate`
- `design@gates@a-refusal-exits-two`

### The gates runner is a published library, and a project keeps a small binary of its own `##gates-crate`

The runner is the package knowledge-architect-gates. A project's maintenance crate, a crate named
xtask run through a cargo alias, which every Rust target project has, per
`design@agent-skills@maintenance-crate-ask`, hands it the project root, its gate list and the
flags it parsed. How the gates run is `register@gates@design`. The runner is, almost line for line, the gates code thaum holds at its commit e98e296, as a comparison of
`git -C <thaum checkout> show e98e296:tools/xtask/src/gates.rs` with this crate shows. It serves
`goal@generic-tools-and-procedures-are-shipped`, under which the generic part
of a tool that knowledge-architect's owner has taken in is shipped so that it serves each target
project that carries out its activity: the runner is the generic part of a project's gates, and a project
that runs the recommended gates command gets gates refined over two projects instead of writing its own. A `gates` command of
`klarch` lost: it would make that binary run cargo, the linter and the tests, and a tool whose
result does not exist without running the project's build or its tests is no command of `klarch`,
per `design@knowledge-architect@build-or-test-tools-outside-klarch`. A published binary configured by a file lost because it leaves the project no place for its
other repeated tasks, and adds a configuration format a list in Rust does not need.

The design this decision did not keep: `rejected@knowledge-architect@each-project-writes-its-runner`.

Against the default criteria of a Component, `skill@knowledge-architect-component-creation@component-criteria`: its one purpose, running a project's merge gates,
pays because each project then keeps its list and nothing of the runner. Its interface, the runner a
maintenance crate calls with its root, its gate list and its flags, the flags themselves included,
per `design@gates@the-library-owns-the-flags`, changes on its own when how a gate runs changes, and
stays as it is when the checker changes. Its own tests are the unit tests beside the runner, and
`path@xtask@tests/gates_bin.rs` drives this repository's binary over it, which pays because the
runner is judged apart from any project's list of gates. It takes the decisions of one domain, how
the gates run, in `register@gates@design`, which pays because a project that adopts the runner reads
how a gate runs with none of the checker's rules. Of the signals of `skill@knowledge-architect-component-creation@split-signals`: it depends on one
crate of the workspace, `git`, for the clean gate, per
`design@knowledge-architect@gates-asks-git-through-the-git-library`, and `git` depends on none, so
no cycle forms; a gate a project adds
changes that project's list alone, per `design@gates@a-project-holds-its-gate-list`, and what of a
gate's behaviour a project may keep in its own code is `design@agent-skills@upstream-tool-loop`,
which that head cites as its exception.


**Relies on:**

- `design@agent-skills@maintenance-crate-ask`
- `design@knowledge-architect@build-or-test-tools-outside-klarch`

### The gates library asks git for the clean tree through the git library, never through its own spawn helper `##gates-asks-git-through-the-git-library`

The clean gate of `design@gates@the-clean-gate` asks git through the git library's `worktree_clean`
and `hidden_index_entries`, and `worktree_prefix` for the project's directory from the worktree's
top, so `gates` depends on `git`. Through the git library,
those questions get the environment the library sets for every question, the repository variables
dropped and the per-user ignore file pinned, per `design@git@repository-variables-dropped` and
`design@git@per-user-ignore-file-pinned`, and its refusal of `GIT_INDEX_FILE` for them, per
`design@git@index-file-variable-kept`. The nearest rival, two git commands started through the
gates' own spawn helper, `design@gates@one-spawn-helper`, would get none of it unless the helper
copied the git library's rules into a second home; the helper's merge of stdout and stderr alone
would be answered by extending it. The dependency is pinned at the exact version, as every crate of
the workspace pins another, per `design@knowledge-architect@version-lockstep`, and `git` depends on
no crate of the workspace, so no cycle forms.


**Relies on:**

- `design@gates@the-clean-gate`
- `design@git@repository-variables-dropped`
- `design@git@per-user-ignore-file-pinned`
- `design@git@index-file-variable-kept`

### The hand mutation is a published crate of its own, which a project's maintenance crate depends on, and no crate of the checker or the gates links `##mutation-command-host`

The hand mutation is the package `knowledge-architect-mutate`, the Component `mutate`, in
crates/mutate. A project's maintenance crate depends on it, pinned as
`design@agent-skills@xtask-pins-checker` says, and exposes it as `cargo x mutate`; this repository's xtask does
the same. The crate takes the project's root from its caller, so it links neither the checker nor
the gates library, and neither of them links it.

The maintenance crate holds the project's repeated tasks beside its gates, per
`design@agent-skills@xtask-pins-checker`, and every Rust target project has one. The gates library
runs a project's merge gates, per `design@knowledge-architect@gates-crate`, and a mutation is no gate: hosted
there, every user of the gates would build the mutation code.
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

**Relies on:**

- `design@agent-skills@xtask-pins-checker`
- `design@knowledge-architect@gates-crate`
- `design@knowledge-architect@build-or-test-tools-outside-klarch`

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
repository's sources in every binary, as a source view of the shipped text would. And `gates` and `mutate` run the project's build or its tests, which no command of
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
`agent-skills` and `transcript` with `#[path]`, per `design@knowledge-architect@internals-included-not-exported`;
no crate depends on it, so no cycle forms; a task added changes its own module alone.

**Relies on:**

- `design@xtask@a-local-task-is-the-maintenance-tool-s`
- `design@knowledge-architect@mutation-command-host`
- `design@agent-skills@maintenance-crate-ask`

### A command of the maintenance tool reaches a published crate's internals by including their file with `#[path]`, and the crate exports nothing for it `##internals-included-not-exported`

`path@xtask@src/skill.rs` includes `path@agent-skills@src/render.rs` with `#[path]`, as
`path@agent-skills@build.rs` does, so the source view that `cargo x skill` prints calls the readers of
`design@agent-skills@one-placeholder-reader-per-kind`. The library of the agent-skills crate
declares the file for its own tests alone. `path@xtask@src/main.rs` includes
`path@transcript@src/reader.rs`, `path@transcript@src/inventory.rs` and
`path@transcript@src/kinds.rs` the same way, so
`transcript-kinds` reads and labels the transcripts as every verb of `klarch transcript` does, and
the transcript library declares `kinds.rs` for its own tests alone. The rival, the function
exported from the library, would make public, in a library that publishes what its dependents meet, a function outside that library's
purpose, the transcript library being a facade per `design@knowledge-architect@api-facade`: the
agent-skills library publishes the shipped files and the snippets, which the install and the checks read, and the
transcript library the verbs of `klarch transcript` for `cli`, while the source view and the inventory of line
kinds serve the maintenance tool alone. The owner reported that the agent-skills crate could later
be split into a bundling utility that publishes the bundling method and the skills themselves,
`issue@knowledge-architect@the-skill-bundling-passes-are-tied-to-this-project-s-skills`, which would
change how the source view reaches the bundling passes, so an export from the agent-skills library
could have to move again at that split, where the include follows the file.

The costs: each file's tests also run in the maintenance tool's test binary, and each include allows dead
code, since each uses part of the file. The crate's own test build allows none, so an item that no unit
uses still warns there.

**Relies on:**

- `design@knowledge-architect@api-facade`
