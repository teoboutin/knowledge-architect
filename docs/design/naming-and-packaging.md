# knowledge-architect design: Naming, facades and what a package ships

## 2. Naming, facades and what a package ships `group:2-naming-facades-and-what-a-package-ships`

### No Component's directory is named after the project, and a published crate's directory may differ from its package's name `##no-component-directory-named-after-the-project`

A Component is named by the basename of its directory, and the project root by the project's name,
per `design@model@components-carry-the-same-documents`, so a directory named `knowledge-architect`
would collide with the root: a run over a scratch project
laid out that way stopped in phase 1, reporting that the name "names 2 anchors". So a published
crate may sit in a directory named by what it does rather than by its package, crates/cli for the
package knowledge-architect. The cost: a reference says `cli` where cargo says
`-p knowledge-architect`.

The checker's crate in crates/knowledge-architect was refuted by that run, not by argument: the
directory's basename and the project's name are the same anchor.

**Relies on:**

- `design@model@components-carry-the-same-documents`

### The package that holds the binary keeps the name `knowledge-architect`, whichever crate holds the checks `##the-binary-crate-keeps-the-package-name`

A project that runs the checker or writes an extension names this package alone of the checker's for what it builds: its dependency line, its `cargo install` and an extension's imports
all spell it, and an extension's tests add `knowledge-architect-testing`, per `design@knowledge-architect@testing-crate`. So `cli` has that name and keeps every path such a build names, re-exporting what the checks' crate holds, as
`design@check@the-facade-publishes-what-a-consumer-needs` lists, and the crate of the checks is `knowledge-architect-check`,
which such a project's build does not name.
The rival, a new name for the top-level crate, changes every project's dependency line and every extension's imports
to gain a name, and a scaffold template would change with them; a migration is its whole cost, per
`design@knowledge-architect@capability-cost-before-migration`, and the name buys a consumer no capability.

**Relies on:**

- `design@knowledge-architect@capability-cost-before-migration`

### Publish the interfaces adopters actually use and keep other crates internal `##this-repository-s-consumer-interface`

The goals identify uses. This decision selects the interfaces through which
we support them. Publishing an internal dependency to make installation
possible creates no promise that its Rust API will remain available to callers.

| Package | Consumer interface | Use |
| --- | --- | --- |
| `knowledge-architect` | Commands and options of `klarch`, manifest keys, output named by `design@knowledge-architect@printed-output-internal-unless-named` and the library facade below | Inspect and maintain project knowledge, apply shared methods and add project checks under `goal@project-specific-capabilities`. The history commands also serve Git repositories without a manifest under `goal@git-history-tools`. |
| `knowledge-architect-testing` | Library | Exercise project checks against the same interface used by the checker. |
| `knowledge-architect-gates` | Library and designated printed forms | `goal@common-verification-gates`. A project can supply its own list without using the default Rust gates or the checker. |
| `knowledge-architect-mutate` | Library and designated printed forms | `goal@targeted-mutation-testing`. A project chooses the target, build probe and test command. |
| `knowledge-architect-methodology` | Delivered guidance, managed introduction and project addition format | `goal@usable-development-methods`. Projects supply additions and act on the guidance. |

The library at `knowledge_architect::…` is the list of `path@cli@tests/public_paths.rs`, every public
path a consumer names, whose build fails when a path leaves the facade; this head cites that list
and does not copy it. An item a crate of the consumer interface re-exports is in the consumer
interface at the path the consumer uses, with every method a consumer can call on it there. Among the items that list
holds, `Model`, `Manifest`, `Finding`, `Document` and `FindError` are defined in `model` or `check`,
and `Entry` and `EntryKind` in `git`, which `check`'s module `extension` re-exports; and `testing`
re-exports the items of `check`'s module `run` at its crate root. Of `Finding` and `ModelFinding`,
every variant but `Custom` is internal, per `design@knowledge-architect@an-extension-builds-only-custom`.

Every other crate is internal: `check`, `model`, `git`, `cargo-reader`, `query`, `transcript`,
`worktree-pool`, `local-state`, `execution`, `journal`, `agents`, `methodology` as a library, `orchestration`, `claude`, `codex`, `create`, `history`, and `xtask`, the maintenance
tool, never published, per `design@knowledge-architect@xtask-crate`. No goal requires a consumer
to depend on any of them directly: the projects that build their own tools using the knowledge
model, under `goal@project-specific-capabilities`, reach it through the items of `model` that
`knowledge-architect` re-exports. For `check`, `model` and `git`, whose items `cli` and `testing` re-export,
`design@knowledge-architect@the-binary-crate-keeps-the-package-name` adds that a project's build
names `knowledge-architect` and no crate of the checks, so a consumer meets their items at the
re-exporting path alone. That the adopting projects depend on `knowledge-architect`,
`knowledge-architect-gates`, `knowledge-architect-mutate` and `knowledge-architect-testing` alone is
an observation that agrees, and grounds no line here, since `design@knowledge-architect@development-scope` rules
out narrowing what knowledge-architect covers on what the projects that exist today need.

The nearest rival makes `model` a crate of the consumer interface, since it defines the types an
extension reads. It loses: no goal requires a consumer to depend on `model` as a crate, and an
extension, like a project's own tool under `goal@project-specific-capabilities`, is written against
`knowledge_architect::…`, the package a project's build names, per
`design@knowledge-architect@the-binary-crate-keeps-the-package-name`.

#### When a test needs access across a crate boundary

For Model and Check, expose an item when a dependent needs it.
Their own tests alone do not justify making an item public. Exercise
an adopter's use through the facade the adopter actually receives.
For an internal distinction, a unit test in the defining crate can
inspect it without expanding the interface.

A public method added for a test can become callable through a type
another crate already re-exports. An extension may then use it without
leaving any call site in this workspace. Check the reachable paths
before adding or narrowing an item. Conversely, an item used only
between internal crates need not become a supported extension API.

**Relies on:**

- `design@knowledge-architect@the-binary-crate-keeps-the-package-name`

### Name the public output contracts of the checker, workflow tools, gates and mutation runner `##printed-output-internal-unless-named`

What a tool knowledge-architect ships prints is internal, so its wording changes with no changelog
entry and no bump, except the forms this head names, each with the crate whose interface a consumer
meets it through:

- through `cli`, what `klarch` prints: the exit codes of each command, per
  `design@cli@exit-code-ladder`; and the last line of `check`, `check --staged`, `check --fix` and
  `commits`, `PASSED: no findings`, `FAILED: 1 finding above` or `FAILED: <n> findings above`.
  The versioned workflow envelope and tool schemas documented in `path@cli@README.md`
  are also public under `design@cli@workflow-interface`. A project client can
  consume them independently of shared guidance. Other forms, including the finding lines, are internal;
- through `gates`, a project's gates command: its exit code, and the complete output of each gate
  under target/gates/;
- through `mutate`, `cargo x mutate run`: its verdict word, `caught`, `SURVIVED` or
  `unmutatable here`, its exit codes, and its line `mutation applied to <file>, first changed line
  <n>`.

**A form of `klarch` that only shared guidance reads is internal**, because the shared guidance and the
binary ship in one version, at the exact pin required at setup: a change of
the form and of the text that reads it reach a project together, so no project relies on the form
apart from that text. **The exit codes and the verdict line stay named**, because what a project
writes itself, its gates, its CI and its own instructions, reads them, and moves with no pin.
**The forms of the gates runner and of `cargo x mutate` stay named**, because their libraries are
pinned in a project's maintenance crate apart from the binary, and nothing compares the pins, as
`issue@knowledge-architect@nothing-compares-the-pins-of-the-checker-and-its-two-libraries` records:
the premise of one version does not hold for them, and the shared guidance has agents read and act
on each form listed.

**A change of an internal form that changes what agents do in a project still takes its changelog
entry**, as a change of guidance does, per `design@knowledge-architect@skill-change-is-a-patch`: it
is owed for what agents do, not for the form. General checker diagnostics stay outside the workflow protocol. Data a consumer needs is offered by the Rust library, as the finding types are, per
`design@knowledge-architect@a-finding-is-an-enum-of-kinds`, and
no machine-readable form of the checker's output, such as JSON, is consumer interface: no goal
names a consumer that reads the checker's output from another language, the library already gives
a consumer every finding as data, and the owner reported, as a judgement of expected use, that such
a form would serve little or no purpose.

The nearest rival names each form the shared guidance has an agent read and act on, since a change
of such a form would change what a project's agents do. It loses because the form and the text ship
in one version, so that change reaches a project only with the text that reads it, and the
changelog entry such a change needs is owed under the row of what agents do differently, per
`design@knowledge-architect@skill-change-is-a-patch`. The owner reported, as a judgement of expected use, that a command's
output is usually no stable interface, with documented exceptions left open, which agrees; the
verdict line is one such exception.

### The crates of the checker's tools are facades, every module but a role module private `##api-facade`

Each crate root, with the role modules beside it where
`design@knowledge-architect@facade-role-modules-per-kind-of-use` gives the crate any, publishes what
its consumers meet, and every other module is private: in `check`, `cli`, `query`, `transcript`,
`create`, `worktree-pool`, `local-state`, `execution`, `journal`, `agents`, `methodology`, `orchestration`, `claude`, `codex`, `history`, `git`, `cargo-reader`, and `testing`, which holds what an extension's tests are written
against, its crate root re-exporting the items of `check`'s module `run`. `model` has a facade of its own, per
`design@model@model-facade`.

- **The public surface is read in one file**, the crate's lib.rs, and the role modules beside it. It is not computed from
  the implementation's module tree, so moving an item between files changes no public path, and is no library break under
  `design@knowledge-architect@versioning-policy`.
- **A `pub` item no consumer can reach is refused.** Each lib.rs carries `#![warn(unreachable_pub)]`, and the clippy gate
  runs with `-D warnings`, so an item is public only through the facade.
- **A public signature keeps its types public**, or the compiler reports it.

The nearest rival, the implementation's module tree as the public API with only its visibility
narrowed, would teach a consumer the internal layout and compute the public surface from the whole
tree: thaum's rules extension at thaum's e98e296 named 13 of the 16 modules public at 465ff35, the
distinct names `git grep -o "documentation::[a-z_]*"` prints over its tools/rules-corpus, the
function `component_dir` aside.

### A crate an extension is written against groups its facade in role modules, one per kind of use `##facade-role-modules-per-kind-of-use`

`check`, `cli` and `testing` hold what an extension and its tests are written against: `check` defines it, and `cli`
and `testing` re-export it at the paths an intended consumer names, per
`design@knowledge-architect@this-repository-s-consumer-interface`. Each crate root re-exports the nouns every consumer meets,
and role modules hold the rest, one per kind of use: `check`'s are `commands`, `extension`, `document` and `run`, for
the kinds of use `design@check@the-facade-publishes-what-a-consumer-needs` lists, `cli` re-exports `extension`
and `document` beside its module `cli`, and `testing` re-exports `check`'s `run` at its crate root, with no role
module, since it serves one kind of use alone.

Among internal libraries, `agents` separates process supervision for
adapter implementers from requests and events for callers. The review
modules of methodology and orchestration separate verification from
guidance selection and grounding respectively. Snapshot and audit
interfaces within verification serve callers constructing evidence and
planning assignments. These internal boundaries confer no extension
contract. The remaining tool crates expose their common operations at
the root. An extension reaches the Git types `Entry` and `EntryKind`
through `check`'s module `extension`. See `design@knowledge-architect@api-facade`.

Role modules over a flat facade at the crate root, which no goal ranks: the session ranked each consumer reading its
contract as one module above one path segment fewer for every consumer and a choice of module for each new item of
`check`. An extension's author finds the items of `extension` as one module, where under a flat root they would sit
among the public names of all four role modules, on one page, with nothing marking which consumer needs which. No name
sits in two of the four role modules, so the module an item sits in names the kind of use it serves. This command
writes to stderr one line per public name of each role module, its file first, and to stdout each name that sits in
two of them, of which it prints none:

```sh
for f in crates/knowledge/check/src/{commands/mod,document,extension,run}.rs; do perl -0ne 'while(/^pub (?:use [^{;]*\{([^}]*)\}|use [^;]*::(\w+);|(?:fn|enum|struct|trait|mod|const|type) (\w+))/mg){print "$_\n" for grep length, map {s/\s//gr} split /,/, ($1//$2//$3)}' "$f" | sed "s|^|$f |"; done | tee /dev/stderr | awk '{print $2}' | sort | uniq -d
```

The ranking reopens if a name comes to sit in two role modules, or if `extension` comes to hold most of the names of
the four, since then a flat root costs its author little.

### A public type is non-exhaustive only where no consumer can usefully match or build it `##ne-minimal`

`#[non_exhaustive]` sits on `cli::Command`, `extension::Inputs`, `extension::ExtensionReport`
and `extension::Resolution`. Every other public enum and struct is exhaustive on purpose.

| | consumer matches exhaustively | consumer uses `if let`, `==`, `matches!` or `_` |
| --- | --- | --- |
| enum without the attribute, variant added | compile error at the match | compiles, nothing changes |
| enum with the attribute, variant added | impossible: the attribute forced `_` | compiles, nothing changes |

- **Without the attribute, a new variant breaks only a consumer who chose an exhaustive match**,
  which is a consumer asking to be told. The attribute takes that choice from every consumer. The
  lint that would warn on a wildcard hiding a new variant, `non_exhaustive_omitted_patterns`, is
  unstable on the pinned toolchain.
- **For an enum `check` hands an extension, the compile error is wanted.** A third
  `extension::Tree` must make every extension say how it reads it. A wildcard would read the
  working tree while the run judges another tree: a wrong verdict, with exit 0. The tree git's
  index would commit is no third kind, since it is read from the same git objects as a commit, per
  `design@check@an-extension-reads-a-snapshot`, which records the cost.
- **The attribute's gain is the library's:** a variant added to an enum without it is a breaking
  change under Rust's semver rules. Under 0.x that gain is nil, because major and minor both
  bump 0.MINOR, per `design@knowledge-architect@zero-x-minor-takes-the-second-number`. Every variant now foreseen
  comes with a change that already bumps 0.MINOR: a stricter or added check, a new command, a
  new run mode.
- So the attribute goes only where no consumer can usefully match or build a literal: a binary
  hands a `Command` to `cli::run` unmatched, `Inputs` comes from `Gathered`, and an extension
  fills the two reports from `Default`, which the attribute allows.
- `Generated`, `DumpRow` and `Library` stay constructible by literal. A new field there is a new
  obligation on the extension or the binary that builds the value, and the compile error says
  so.

After 1.0 the attribute decides minor against major for every added variant, so this decision is
re-examined before the project leaves 0.x. When it leaves is
`design@knowledge-architect@stays-at-zero-x`.

The nearest rival, `#[non_exhaustive]` on every public enum expected to grow, assumed the attribute
prevents breakage: it relabels a break that hits only the consumers who opted into an exhaustive
match, and removes that option from every consumer.

**Relies on:**

- `design@knowledge-architect@zero-x-minor-takes-the-second-number`

### A finding is an enum of kinds whose text the crate holding the kind builds from its bricks `##a-finding-is-an-enum-of-kinds`

`model`'s `ModelFinding` holds the findings of phases 1 to 3, and `check`'s `Finding` holds
`Model(ModelFinding)`, the findings of the last phase and of `commits`, and `Custom`. Each holds one
variant per family, wrapping an enum of that family's kinds, and a variant `Custom`, which holds a
check's name, a kind's name, a source, two texts and a fix. A kind's variant holds the bricks its
text needs, and the crate that holds the variant builds the two texts of
`design@check@finding-names-the-repair` from those bricks and a render context, the command and the
tree judged. A repair that depends on the cause is a brick, or one variant per cause. No family of
knowledge-architect raises `Custom`. The enums are exhaustive, per
`design@knowledge-architect@ne-minimal`.

- **A kind, as a string `{ check, name }` or as an enum, beside a text built at the site, loses**:
  the site writes both, so a kind can disagree with its text, and a test of the kind passes over a
  wrong text; a kind held as a string also fails silently when it is renamed, as the classifiers
  that told a finding by its text did.
- **One renderer of every variant, in `check` or in `cli`, loses**: it would put the words
  of a cause in the lints of the checks, since `show` and a writer's refusal print the words of
  `model`'s variants with no check linked, per `design@model@cause-words-in-the-resolver`; and in
  `cli` it would make a cycle, since `model` and `query` render causes and `cli` depends on both.


**Relies on:**

- `design@model@cause-words-in-the-resolver`

### An extension builds only the variant `Custom` of a finding, and every other variant is internal `##an-extension-builds-only-custom`

An extension builds a finding as `Custom`, with its check's name, its kind's name, its source, its
two texts and its fix, per `design@knowledge-architect@a-finding-is-an-enum-of-kinds`. The consumer
interface, per `design@knowledge-architect@this-repository-s-consumer-interface`, is `Finding` and
`ModelFinding` read through their methods, every one a consumer can call at
`knowledge_architect::`, per the consumer’s use of that path,
such as those that return a finding's check, its source, its fix, its two texts and its `Custom`,
the text a method returns being internal; the trait `Display` of each, which prints a finding's two
lines as `render` does, so that a consumer's test that compares a finding's `to_string()` still
builds, as the tests of `path@elsewhere@thaum/tools/rules-corpus/tests/mock_projects.rs` do, where
dropping it, since its text is internal, would break that build; and the types `Custom`, `Source`, `Region`, `Position`,
`Fix` and `CommitId` at `knowledge_architect::`. Every other variant, the family enums and their
bricks are internal: `pub`, so this repository's tests match them, and documented as internal, as
the text a variant renders is, per `design@knowledge-architect@printed-output-internal-unless-named`;
a brick that is also the type of an item of the interface elsewhere, as `Trouble` is of a document's
parse at `knowledge_architect::document`, is interface there. So a check removed with its variant, or a variant whose bricks change, changes no consumer
interface.

The rival, an extension that builds the checker's variants and gets their text, loses on a ranking: the
session ranked a check removed or a variant reshaped with no change of the consumer interface above
one text per kind for an extension, which no goal ranks. The owner reported, as a judgement of
expected use, little reason for now for an extension to match on the checker's variants.

**Relies on:**

- `design@knowledge-architect@a-finding-is-an-enum-of-kinds`
- `design@knowledge-architect@printed-output-internal-unless-named`

### Each published crate ships a whitelist of files `##package-include-whitelist`

Each crate under crates/ declares `include` in its Cargo.toml, listing its sources, its Cargo.toml,
its README, its license files and its CHANGELOG.md, and nothing else. Cargo adds the file `readme`
names, its CRATES-IO.md, whatever `include` says, per
`design@knowledge-architect@crates-io-page-file`, and the three files it generates for every
package, `.cargo_vcs_info.json`, `Cargo.lock` and `Cargo.toml.orig`;
`cargo package --list -p <crate>` re-takes it, and the release procedure runs it. A new directory is
shipped only once it is listed, so the test fixtures and the design documents never reach a package,
and their growth cannot push a package past the crates.io size limit. The cost, that `cargo test`
cannot run from a downloaded package, follows from `design@knowledge-architect@adopter-upgrades`, as the
last sentence states it: the tests and their fixtures are this repository's own. The license files
sit at the root and as copies
in each directory under crates/, because an `include` path cannot reach outside the package
directory; a crate's CHANGELOG.md is its own, no copy, per
`design@knowledge-architect@changelog-per-published-crate`. tools/xtask is never published, so it
carries none of these files. This keeps out of every package what is particular to this
repository, itself a target project, per `design@knowledge-architect@adopter-upgrades`: what
knowledge-architect provides holds nothing particular to one target project.

### A published crate's package holds the changelog of that crate's entries alone, never the whole project's `##changelog-per-published-crate`

Each changelog crate, per `design@model@changelog-crates-are-listed-or-published`, every crate
under crates/ here, holds a CHANGELOG.md in its directory, listed in its `include`, per
`design@check@changelog-include-check`, that holds that crate's entries alone: `Next release` first,
then each released version with an entry in that crate, per `design@model@absent-version-section`;
an internal crate keeps its file, with no section for a version with no entry, since a change no
consumer meets has none.
An entry goes to the crates that `design@knowledge-architect@entry-owning-component` names. The
changelog of the whole project is one file, CHANGELOG.md at the root, generated from the crates'
files, per `design@model@assembled-changelog-location`; no package holds it, and no second copy of
it exists.

A pin move reads no crate's file alone: `klarch changelog` reads every package of the project's
graph that shares the named package's repository, per `design@query@changelog-selects-by-repository`.
The reader of one crate's file is a reader of that crate's package by hand, as of a package of a
project, such as a tool of its own, that depends on `gates` or on `mutate` and on no other crate of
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
which holds whoever reads it; the first fact adds the reader by hand. A doubt remains on this
design: an entry placed in a crate whose consumers do not meet the change is seen by none of them,
and no check tells a misplaced entry from a placed one, where the shared file put every entry
before every reader. A copy of the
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

The README stays the crate's home for how a user uses it, per recording guidance, with
the references the checker resolves. The rival, a README rewritten for crates.io with its
repository-facing text moved elsewhere, lost: it moves the most text, it changes what a
Component's required README holds, and the README would lose its references, which the checker
resolves and crates.io renders as code that names nothing. Every published crate gets the page,
so the rule has no exception. This serves `goal@accessible-adoption`: a person or an agent adopting
a crate who looks for it on crates.io finds there what to do with it, where its documentation is,
in plain words that name nothing the page cannot show.

### One executable carries checks and guidance `##binary-bundles-workflow`

The pinned executable supplies common guidance over CLI and MCP. A project commits
the checked introduction, which names its command, and its own additions.
`design@knowledge-architect@version-lockstep` keeps the procedure with the commands
it describes. The rival, the workflow as a Claude Code plugin published on a marketplace, the harness's way to
distribute skills, was designed in full: a marketplace in this repository, the plugin pinned to
each release's tag and sha, and a hook printing the primer and warning on a version mismatch. It
lost on three facts. Two artifacts, the crate and the plugin, had to be released in step, against
`design@knowledge-architect@adopter-upgrades`, and a release had to edit the marketplace after
tagging. The harness's plugin cache is per user, so two projects on one machine needing two
versions was never shown to work. And a version mismatch could only be warned about, where an
installed file can be checked. A custom marketplace gave no discoverability in exchange.

**Relies on:**

- `design@knowledge-architect@version-lockstep`
