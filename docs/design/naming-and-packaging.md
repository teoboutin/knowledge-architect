# knowledge-architect design: Naming, facades and what a package ships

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

**Relies on:**

- `design@model@components-carry-the-same-documents`

### The package that holds the binary keeps the name `knowledge-architect`, whichever crate holds the checks `##the-binary-crate-keeps-the-package-name`

A project that runs the checker or writes an extension names this package alone of the checker's for what it builds: its dependency line, its `cargo install` and an extension's imports
all spell it, and an extension's tests add `knowledge-architect-testing`, per `design@knowledge-architect@testing-crate`. So `cli` has that name and keeps every path such a build names, re-exporting what the checks' crate holds, as
`design@check@the-facade-publishes-what-a-consumer-needs` lists, and the crate of the checks is `knowledge-architect-check`,
which such a project's build does not name.
The rival, a new name for the top-level crate, changes every project's dependency line and every extension's imports
to gain a name, and an installed setup snippet would change with them; a migration is its whole cost, per
`design@knowledge-architect@capability-cost-before-migration`, and the name buys a consumer no capability.

**Relies on:**

- `design@knowledge-architect@capability-cost-before-migration`

### The crates of the checker's tools are facades, every module but a role module private `##api-facade`

Each crate root, with the role modules beside it where
`design@knowledge-architect@facade-role-modules-per-kind-of-use` gives the crate any, publishes what
its consumers meet, and every other module is private: in `check`, `cli`, `query`, `transcript`,
`create`, `worktree-pool`, `history`, `git`, `cargo-reader`, and `testing`, which holds what an extension's tests are written
against, its crate root re-exporting `check`'s module `run`. `model` has a facade of its own, per
`design@model@model-facade`.

- **The public surface is read in one file**, the crate's lib.rs, and the role modules beside it. It is not computed from
  the implementation's module tree, so moving an item between files changes no public path, and is no library break under
  `design@knowledge-architect@versioning-policy`.
- **A `pub` item no consumer can reach is refused.** Each lib.rs carries `#![warn(unreachable_pub)]`, and the clippy gate
  runs with `-D warnings`, so an item is public only through the facade.
- **A public signature keeps its types public**, or the compiler reports it.

The design this decision did not keep: `rejected@knowledge-architect@module-tree-as-public-api`.

### A crate an extension is written against groups its facade in role modules, one per kind of use `##facade-role-modules-per-kind-of-use`

`check` and `cli` hold what an extension is written against. Each crate root re-exports the nouns every consumer meets,
and role modules hold the rest, one per kind of use: `check`'s are `commands`, `extension`, `document` and `run`, for
the kinds of consumer `design@check@the-facade-publishes-what-a-consumer-needs` lists, and `cli` re-exports `extension`
and `document` beside its module `cli`. `query`, `transcript`, `create`, `worktree-pool`, `history`, `git` and `cargo-reader` hold what no extension
is written against, each crate root re-exporting its typed functions, with no role module: the gain ranked below is a
consumer of one kind finding its contract apart from those of the other kinds, and the kinds are those of a crate an
extension is written against, as `design@check@the-facade-publishes-what-a-consumer-needs` lists them for `check`; no
extension is written against any of them. The facade of each is the one `design@knowledge-architect@api-facade`
states.

Role modules over a flat facade at the crate root, which no goal ranks: the session ranked each consumer reading its
contract as one module above one path segment fewer for every consumer and a choice of module for each new item of
`check`. An extension's author finds the items of `extension` as one module, where under a flat root they would sit
among the public names of all four role modules, on one page, with nothing marking which consumer needs which. No name
sits in two of the four role modules, so the module an item sits in names the kind of use it serves. This command
writes to stderr one line per public name of each role module, its file first, and to stdout each name that sits in
two of them, of which it prints none:

```sh
for f in crates/check/src/{commands/mod,document,extension,run}.rs; do perl -0ne 'while(/^pub (?:use [^{;]*\{([^}]*)\}|use [^;]*::(\w+);|(?:fn|enum|struct|trait|mod|const|type) (\w+))/mg){print "$_\n" for grep length, map {s/\s//gr} split /,/, ($1//$2//$3)}' "$f" | sed "s|^|$f |"; done | tee /dev/stderr | awk '{print $2}' | sort | uniq -d
```

The ranking reopens if a name comes to sit in two role modules, or if `extension` comes to hold most of the names of
the four, since then a flat root costs its author little.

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

A pin move reads no crate's file alone: `klarch changelog` reads every package of the project's
graph that shares the named package's repository, per `design@query@changelog-selects-by-repository`.
The reader of one crate's file is a reader of that crate's package by hand, as of a package of a
project, such as a tool of its own, that depends on `git` or on `gates` and on no other crate of
this repository, while the project pins the checker, per
`design@knowledge-architect@version-lockstep`. A changelog shared by every crate gives that reader
the entries of every crate, most of them about a surface it never meets. And since no released
section is ever removed, per `design@knowledge-architect@changelog-section-fixed-at-release`, a
shared file grows with every release, in every package. The changelog model the checker reads,
declared by `[changelog]`, per `design@check@changelog-opt-in`, is offered to every adopting
project, and most projects need to publish and maintain changelogs, the owner reported, as a
judgement of expected use. A project whose published crates are each consumed on its own meets the
first fact as this repository does, so the model holds one changelog per published crate.

The nearest rival is the incumbent of this shape: one changelog shared by every crate, copied into
each package, which keeps one file to write and gives each crate the whole history. The decision
stands against it on the second fact, a shared file that grows in every package at every release,
which holds whoever reads it; the first fact adds the reader by hand,
`rejected@knowledge-architect@shared-changelog-in-every-crate`. A copy of the
whole project's changelog in one package alone, the binary's, as its CHANGELOG.md or as a second
file beside it, keeps the crates' own files and loses on the second fact: it is a second copy of a
file that grows with every release, and the pin move does not read it, per
`design@knowledge-architect@changelog-the-pin-reads`. The cost: an entry that concerns several
crates is written once in each.

**Relies on:**

- `design@knowledge-architect@changelog-section-fixed-at-release`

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

**Relies on:**

- `design@knowledge-architect@version-lockstep`
