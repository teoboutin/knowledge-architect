# Model design: the crate and its interface

## The crate and its interface `group:the-crate-and-its-interface`

### The public API is one file of role modules, each naming its items `##model-facade`

`path@model@src/lib.rs` names every public item, in the root or in a role module whose body is in that
file, and every other module is private. So the surface is read in one file, and moving an item between
files changes no public path. The rival, the implementation's module tree as the public API with only its
visibility narrowed, would teach a consumer the internal layout, as thaum's rules extension at its e98e296 named 13 of
the 16 modules public at 465ff35, would make moving an item between files a library break, and would compute the
surface from the whole module tree rather than read it in one file.
`unreachable_pub` refuses a `pub` item no role module names, and a unit test refuses a `pub mod <name>;`
and a glob, on which the lint is silent. A method of a named type is public through its type, and the
facade does not list it.

### An item of `model` is public because a dependent needs it across a crate boundary, never for this crate's own tests `##public-for-a-dependent-across-a-crate-boundary`

Nothing is public for this crate's own tests: an item becomes public because a dependent of this project needs it across a crate boundary, such as `check` or `query`, or an intended consumer through the re-export of `cli` or `testing`, per `design@knowledge-architect@this-repository-s-consumer-interface`, which an integrated test can show, and a claim no dependent could observe is a unit test's, per
`principle@test-observable-behaviour`.

**Relies on:**

- `principle@test-observable-behaviour`
- `design@knowledge-architect@this-repository-s-consumer-interface`

### The resolver says what a reference names or why it names nothing, with no finding attached `##resolver-outcome`

The function of each kind, in `model::resolve`, returns a `Target`, or a `Cause` holding what its
texts need. A site renderer needs the resolution and no finding, per
`goal@discover-and-use-project-knowledge`, and the lints of `check` need a finding at a site, so they write
one from `Cause::texts_at`, or from `Cause::texts` where the goals home gives its own repair, and
this crate writes none, per `design@model@what-the-model-represents`. `reference` takes a
candidate of an anchored kind to the function of its kind, and `harness` takes one of a historical harness kind.

### The words of a cause, and the two texts of every finding of phases 1 to 3, are `model`'s, so a tool that links no check prints them `##cause-words-in-the-resolver`

A cause's two texts, what is wrong and what repairs it, per `design@check@finding-names-the-repair`,
are given in `model`: a reference's by the resolver's `Cause::texts`, which `show` prints, or by
`Cause::texts_at` where the document that writes the reference is known, as at a finding, so a
repair names a form legal at that document alone; why the assembled changelog has no place for an
entry by `NoPlace::texts`; and the repairs of an unread line of a crate's changelog, `Unread::REPAIR`,
of a `Cargo.toml` the changelog checks cannot use, `CargoTrouble::repair`, and of a crate's
`CHANGELOG.md` a `[walk]` row keeps out. The writers' refusal of `generate`, `generate --staged` and
`check --fix` states the texts of `NoPlace::texts` and these three repairs, and the `changelog`
check states the same texts in its findings, so a refusal that runs no check names the repair
itself.
The same holds for every variant of `ModelFinding`, per
`design@knowledge-architect@a-finding-is-an-enum-of-kinds`: `model` builds the two texts of each from
its bricks, so a refusal of a writer that runs no check, or a tool over `model` alone, prints them.
A tool over the documents needs them and no check, per `design@knowledge-architect@model-crate`.
These items are named in prose, per `issue@model@a-rust-item-named-in-prose-has-no-checked-form`.
The nearest rival, the words of a cause in the lints of the checks, would leave a tool that prints
a refusal to link the checks or write the words again.

**Relies on:**

- `design@knowledge-architect@model-crate`
- `design@knowledge-architect@a-finding-is-an-enum-of-kinds`

### A finding's source is data: a file or a commit message, of a commit or of the tree judged, with a region `##finding-source-is-data`

A finding carries an `Option<Source>`, per `design@knowledge-architect@a-finding-is-an-enum-of-kinds`.
`Source::File` names a path, which may not exist, as a missing home's, and a region, none for a
whole file; `Source::Message` names a commit message. Each holds the commit it was read in, or none
for the tree a run judges: `commits` sets the commit of every finding of a commit's tree or message,
an extension's included, and gives an extension's finding with no place, raised
over a message, that whole message as its source. A region runs from a start to an end `Position`, so a finding over several
lines, such as an HTML comment that never closes, says so; a column is a byte offset in its line,
filled where the producer knows it. A finding with no place, such as git failing, has no source.
`CommitId` holds the full SHA. A path is spelled as its producer spells it: with `/` by
`Custom::at` and `Custom::in_file`, and as git listed it by `Custom::of_a_listed_name`, whose name on
Windows can hold a `\` of its own.

The rival, a path and one line, loses: a finding over several lines, a commit message and a file of
a commit's tree have no faithful form in it, and under it `commits` writes a label into the path
to name the commit, which a consumer then has to parse.

### What a tool reads of the working tree for phases 1 to 3 and the resolver is gathered in `model`, the ignore batch included `##tree-inputs-gathered-here`

`Gathered` reads it from the working tree: one survey and the two git batches. The
resolver reads the ignore answers, so a tool that links no check needs the batch here, or it reads a
target the rules cover as absent, against `design@model@ignored-targets-are-not-asserted`. A run over a
tree git holds gathers its own in `check`, per `design@check@staged-tree-source`, since no working tree
holds what it reads. The nearest rival, the batch gathered with the checks, would leave a tool that
reads a project through the resolver and links no check, as `query` does, reading each such target
as absent.

A successful structural check returns the anchors and entity table it checked. Rebuilding
them in a query repeats work on a checkout and can give a different answer in memory.
A model built from documents has an empty listing even when the caller supplied the
paths of a complete tree to the check. The view borrows the model and manifest together so
that an extension cannot change the declarations while a caller still uses the view.
It says nothing about a later checkout or the validity of the content.

**Relies on:**

- `design@model@ignored-targets-are-not-asserted`

### An extension's phase-1 contribution reaches the model as data `##contribution-is-data`

`model::extension::Contribution` holds the tables a binary's extensions claim, their complaints, their
declared paths and their generated files, and `contribute` records them. `check` computes the value
from each extension's `tables` and `resolve`, per
`design@check@an-extension-plugs-in-through-phased-hooks`. Phase 1 is then a pure function a test drives
with a value, and a tool with no extension has no trait to name. The nearest rival, the
contribution as a second trait, would have phase 1 call an extension's code, so a test of phase 1
would need an extension.

**Relies on:**

- `design@check@an-extension-plugs-in-through-phased-hooks`

### An extension claims the manifest tables it reads, and `model` refuses a table nobody claims `##an-extension-claims-its-manifest-tables`

`model` parses the built-in tables, `[changelog]` among them, each a field of its own in `Declared`,
an item named beside `issue@model@a-rust-item-named-in-prose-has-no-checked-form`, so no extension
can claim a built-in table's name. Every other top-level table goes to the registered extension
that claims it. A table that no registered extension claims is a phase-1
finding, and so is a table a registered extension claims that the manifest does not hold.

**Both refusals serve `design@check@the-regime-has-no-opt-out`.** An unclaimed table is a
declaration nothing reads, which a session would take for a regime in force. A missing claimed
table would let a manifest switch an extension off by leaving its table out. So the binary decides
which extensions run over a tree, and the manifest cannot remove one: `klarch` run over a
manifest that declares thaum's `[rules]` table reports the table as unclaimed, rather than
skipping the regime in silence.

**A table keeps the extension's own name at the top level.** A namespace for extension tables,
`[extensions.<name>]`, loses because the refusal of an unclaimed table already reports a table
nobody owns.

**Relies on:**

- `design@check@the-regime-has-no-opt-out`

### The manifest is found by a walk up that stops at an entry it cannot read `##the-manifest-walk-stops-at-what-it-cannot-read`

`Manifest::find_typed` of `path@model@src/manifest.rs` walks up to the nearest directory holding a manifest file, and
answers `FindError`: `NotFound` where none lies on the walk, `Unreadable`, with the path and the reason, where an entry on
it cannot be read, such as a directory that cannot be searched. `Manifest::find` gives the same walk as text. A binary
hands `history` over without the version refusal where the walk answers `NotFound`, per
`design@cli@history-is-handed-over-where-no-manifest-of-the-repository-is-found`, so a manifest the walk cannot see must
never read as none: the rival, a walk that goes past an entry it cannot read, would run `history` unrefused inside a
project whose pin it never read.

**Relies on:**

- `design@cli@history-is-handed-over-where-no-manifest-of-the-repository-is-found`

### The walk for the manifest starts from the absolute form of its start `##the-manifest-walk-starts-from-the-absolute-form`

`Manifest::find_typed` walks from `std::path::absolute(start)`. The rival, a start taken as given, would walk a relative
start's own ancestors alone, so `find(".")` inside a project would answer `NotFound`.

### The walk for the manifest goes past a path that holds no manifest `##the-manifest-walk-goes-past-what-holds-no-manifest`

`Manifest::find_typed` walks past a path that holds no manifest: a missing entry, a start under a file, and a symbolic
link that cannot be followed, dangling or in a loop, unless following it is denied. The rival, a stop at a file or an
unfollowable link, would refuse every command below it, where no manifest can lie.

### This crate depends on no code that judges a document's content `##no-check-below-the-model`

A tool over the documents needs the model and no check, per `design@knowledge-architect@model-crate`, so
such a dependency would put every check into the build of each of those tools. `cargo tree -e normal -p
knowledge-architect-model` lists no such crate; a dev-dependency builds into no consumer. Phases 1 to 3 read no shipped text either, so
`methodology` is no dependency of this crate.

**Relies on:**

- `design@knowledge-architect@model-crate`

### Nothing about a project is compiled into the tool, and the project's own files declare every list a check reads `##nothing-of-a-project-is-compiled-in`

Every list a check reads comes from the project's `knowledge-architect.toml`, or from a file of the
project that already declares it: the components, the locations, the registers and the walk's
exclusions are the manifest's; the changelog crates are the Components `[changelog] components`
lists, or, where it lists none, those whose `Cargo.toml` declares a package Cargo would publish,
since a second list by hand beside the `Cargo.toml` files would drift, per
`design@model@changelog-crates-are-listed-or-published`. The manifest is also the marker that makes a
directory a project root. So one binary checks any project, a copy of a mock project included, with no special case in the code. A path that must not be
checked is declared in the manifest, in one place, with its reason beside it.

The constraint derives from `goal@accessible-adoption`. A list
compiled in for one project is a list every other project is checked against. It also keeps the
tests honest: a mock runs the same code path as a real tree, so a test over a mock tests the
code that checks the real tree.

These are compiled in, and none of them describes a project:

- **What the word _component_ means**: the documents a component carries, the built-in
  component registers and the registers `goal`, `principle` and `assumption` the root alone carries, per
  `design@model@components-carry-the-same-documents`, `design@model@registers-are-declared`,
  `design@model@goal-register-carried-by-the-root-alone` and `design@model@design-principles`, and
  the starting text
  `init` and `new-component` write in each document and home: a title and a line on what it
  holds, or that it holds no entry yet, with no entry, no reference and no link, so it passes every check in any project, and no
  goal, which is the owner's to state, per goal-setting guidance;
  the shared root introduction carries the command declared by each project
  under `design@methodology@root-introduction`.
- **Where plan documents live** and which material is outside the walk,
  per `design@model@plans-dir-fixed`. The layout is a convention of the reader.
- **The directory of each Component of the tool's own source**, so that its string literals are
  read as data, per `design@check@checker-directories-are-compiled-in`.
- **Each crate's own directory and package name**, so that a binary built from another checkout
  is refused, per `design@check@a-foreign-build-is-refused`.
- **The supported harnesses and their formats** under `design@check@agents-table`.
  These include transcript layouts and historical instruction paths used
  to resolve references in older commits. The Rust scaffold is likewise
  project-independent and fills the version and project-specific names
  at creation.
- **The grammar of a crate's changelog and the classes of its entries**, per
  `design@model@changelog-entry-categories`. The classes are patch, minor and major, following the version changes Cargo projects use. The grammar is the tool's
  convention for a kind of document, as the plans layout is. The categories are the project's,
  declared by `[changelog] categories`, which is required.

### Represent what the sources establish and preserve gaps `##what-the-model-represents`

Use a common reference grammar and explicit identities across projects so
the same spelling has a single interpretation in its declared context.
Represent the declarations, observed documents, definitions and references,
including ambiguous or incomplete inputs. A caller must be able to tell
what it can rely on before acting. Keep observation distinct from judging
conformance and from deciding whether a claim is true. Otherwise a tool
can silently act on an empty answer after a failed read.
