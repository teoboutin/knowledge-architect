# Changelog of knowledge-architect-model

This file holds the entries of this crate only. The changelog of the whole project is CHANGELOG.md in its repository.

Categories, in order: Migration, New features, Workflow.

Versions with no category and no class: 0.1.0.

## Next release

- Migration, major: `[changelog] assembled` and `[changelog] assembled-url` holding a line break
  are refused, each a complaint of the manifest that shows the value as written, its line break
  escaped, and the key declares nothing, as a category holding one was already refused: write the
  value on one line, in the project and in every project the consumer's tests build.
- Migration, major: `changelog::Refused::repair` is a `String`; a program that held it as
  `&'static str` takes `&refused.repair`.
- New features, minor: `changelog::no_place` gives why the assembled changelog has no place for an
  entry of a crate's changelog, a `changelog::NoPlace`, or `None` where it writes the entry; and
  `NoPlace::texts` gives that cause's statement and repair, as the `changelog` check and the
  writers' refusal state them.
- Migration, major: `declared::Register` gains the public field `search_whole_for`; a program that
  builds a `Register` names it.
- New features, minor: a declared register takes the manifest key `search-whole-for`, a list of
  Component names, read into `Register::search_whole_for`: the record search selects every entry of
  the register where the work touches a Component it names. An empty list, a name that is no
  Component, and the key on a built-in register are each a finding on the manifest.
- New features, minor: `declared::Components` and `declared::Component`, which
  `Manifest::components` returns, every Component, the root first, each with its name and its path;
  `Components::owning` gives the deepest Component holding a project-relative path, whether or not
  the tree holds it.
- New features, minor: the built-in register `principle`, carried by the project's root alone, as
  `goal` is: `declared::PRINCIPLE_REGISTER` names it, `Registers::all` lists it after `goal`, and
  `Registers::is_root_register_name` answers true for it. `table::labelled_lists`, with
  `table::LabelledList`, `table::ListItem`, `table::CONSTRAINS_LABEL` and
  `table::RELIES_ON_LABEL`, reads the labelled bullet lists of a heading entry's section, each with
  the first line that follows it in the section and is not blank, `LabelledList::followed_by`; a
  label followed on its line by an HTML comment alone is a label, and a line right after an item
  continues it, as markdown's lazy continuation does, unless it opens a heading, a block quote or
  an ordered list item. `table::labelled_lists_in` reads them over a whole document, and
  `table::near_labels` gives the lines a reader takes for a label that the parse reads as none.
- New features, minor: `declared::LOCAL_AGENT_DOCUMENT`, the machine-local instruction file
  `CLAUDE.local.md`; `foundation::local_document_ignored`, whether the `.gitignore` files cover it
  at the project's root under the `claude` harness, and `foundation::Gathered::local_document_ignored`,
  that answer as the gathering of the working tree took it.
- New features, minor: `FindError` and `Manifest::find_typed`, the walk up to the nearest
  manifest with its error typed: `FindError::NotFound` where no directory at or above the start
  holds one, `FindError::Unreadable` where one found cannot be loaded or a directory's entry for it
  cannot be read for a reason other than its absence, such as a directory that cannot be searched;
  its text is the text `Manifest::find` gives. `Manifest::find` now stops at such an entry with
  that error, where it walked past it, and walks up from the absolute form of a relative start,
  where it stopped at the start's first component.
- Migration, major: `[history]` is a built-in table of the manifest, which
  `knowledge-architect-model` parses, so an extension that registers a top-level table `history`
  no longer receives it: every run reports "[history] is missing, and an extension this binary
  registers reads it", and a `[history]` holding a key other than `base` fails the parse of the
  manifest. Rename the extension's table.
- New features, minor: the manifest's table `[history]` and its key `base`, a revision, which
  `Manifest::history_base` returns; the table refuses every other key.

## 0.11.0

- Migration, major: `[changelog]` is a built-in table of the manifest, which
  `knowledge-architect-model` parses, so an extension that claimed a top-level table `changelog` no
  longer receives it: the manifest's resolve reads the table, whose
  key `categories` is required, and refuses one that does not deserialise.
- Migration, major: `declared::Shape` gains the variant `Plan(PlanKind)`, which the registers `spec`
  and `milestone` now have, where they had `File` and `Directory`; `table::Constructed::Spec` is
  replaced by `Constructed::Plan(PlanKind)`, which a milestone's anchor also is, where it was
  `Constructed::Entry`; `table::Resolution` gains the variant `Harvested { form }`; and
  `resolve::Cause` gains the variant `Harvested`. A program that matches any of the four
  exhaustively adds the new arms, and one that tells a plan register by its shape
  reads `Shape::Plan`.
- Migration, major: `declared::Walk` gains a field private to the crate, the table
  `[walk.citation-free]` as written, so a program that builds a `Walk` by a struct literal, or
  destructures one without `..`, no longer compiles: it takes the value `Manifest::walk` returns, or
  matches with `..`.
- Migration, major: `generated::generated_paths` takes the tree's changelog crates as its second
  argument, what `Model::changelog_crates` returns, or `changelog::changelog_crates` before a model
  is built from a snapshot. A program that calls it adds the argument.
- New features, minor: `[walk.citation-free]` declares files free of citations, by two lists of
  globs. A file `all` matches holds no reference: every span that parses as one is a finding,
  whether or not it resolves, and every finding in the file names a rewrite in words or a
  placeholder. A file `entries` matches, an installed copy under .claude included, holds no
  reference to the project's own entries or anchors: it may cite a skill, an agent or a section of
  the primer, a `path` or `register` reference under `*`, `plans` or `elsewhere`, and the root's
  goals home, and no finding in it names a repair the level refuses. A placeholder in angle brackets passes at both levels. A glob's `*` matches within one path segment, a segment
  `**` any number of segments, and a trailing `/` every file under a directory; a glob that matches
  no file, a glob of `entries` that matches only installed files other than markdown, which no
  level reads, and a file both levels match, are findings. A manifest that declares no such table is
  checked as before.
- New features, minor: `[changelog]` declares the changelog crates, by `components` or, where it
  lists none, every Component whose `Cargo.toml` Cargo would publish; `categories`, in their order;
  `[changelog.category-components]`, the Components a category is restricted to; `unclassed`, the
  versions whose entries carry no category and no class; and `assembled` and `assembled-url`, the
  path of the assembled file, `CHANGELOG.md` by default, and the link each preamble gives for it.
- New features, minor: `declared::PlanKind`, `declared::DELIBERATION_FILE`,
  `declared::DELIBERATION_SECTIONS`, `listing::frozen_file`, `listing::frozen_at`,
  `listing::frozen_document`, `listing::Frozen`, `Model::frozen`, `Model::set_frozen` and `table::Anchor::is_milestone` in
  `knowledge-architect-model`.
- New features, minor: `slashed` in `knowledge-architect-model`, and in the module `extension` of
  `knowledge-architect-check` and `knowledge-architect`, spells a project-relative path with `/` on
  every system, as the checker spells every such path it prints or writes in a repair; an extension
  that writes one into a finding or a generated file calls it, where `Path::display` would write
  `\` on Windows.
- New features, minor: every published crate compiles for Windows, where `knowledge-architect-git`, and
  each crate that depends on it, did not.
- New features, minor: `Manifest::citation_free`, `declared::CitationFree`, `declared::Glob`,
  `declared::Level` and `table::INSTRUCTIONS_KIND` in `knowledge-architect-model`.
- New features, minor: `Manifest::changelog`, `declared::ChangelogTable`, `Model::changelog_crates`,
  `Model::set_changelog_crates`, `listing::keeping_row`, and the module `changelog` in
  `knowledge-architect-model`: the changelog crates read from Cargo, the parse of a crate's
  changelog, its expected preamble and its read with no manifest, `read_preamble`, the assembled
  file's text, its layout with no header over crates each placed by a table of its own,
  `assembled_body_by_table`, the entries of a section it has no place for, `unplaced`, and the
  refusal its writers share.

## 0.10.0

- Migration, patch: a backticked `#<id>` or `<word>#<id>` is read by no lint, where it was reported
  as the slug form the `@` grammar replaced wherever its id was an entry or its word an anchor or a
  kind. The dump of `Model::canonical_with` loses its `retired-slug-ref` rows. A consumer's test
  that pins that finding or those rows changes.
- Migration, major: a location that declares the register `goal` in its `registers` list is refused
  that register, a finding; a manifest that names it there stops being accepted as it was. A project
  removes `goal` from the row and moves the location's goals to the root's goals home.
- Migration, major: `RetiredForm` and the variant `Observation::Retired` leave the `document`
  module of `knowledge-architect`, since no scanner rule reads the form they carried. A program
  that names either drops it.
- Migration, major: `Parsed::trouble` holds an `Option<Trouble>`, where it held an
  `Option<String>`. `Trouble`, exported by the `document` module, holds the statement, `what`, and
  its repair, `action`. A program that read the string reads `what`, and `action` for the repair.
- New features, minor: the package `knowledge-architect-testing` holds what an extension's tests need to run the checks over a
  mock project, and `Entities::definition_findings` of `knowledge-architect-model` reads phase 3's findings.
- New features, minor: the package `knowledge-architect-model` holds what knowledge-architect reads of
  a project, the manifest, the walk, the parse, the entity table, phases 1 to 3 and the resolver, for a
  tool that needs them and no check. Every public path of `knowledge-architect` stays. `Model` and
  `Manifest` are that crate's types, so the methods of theirs the checker calls, such as
  `Model::listing`, are public through `knowledge-architect` too. The summary's checker-source line and
  the `cargo clean` of the foreign-build refusal name the crate.

## 0.8.0

- Migration, major: `rejected` is now a built-in register, so a manifest that names a Component or
  a location `rejected`, sets a key in a table `[registers.rejected]`, or declares a register of
  `scope = "component"` whose directory is `rejected` is refused. Rename the Component or the
  location, or give the declared register another name and directory.
- Migration, major: `document::Observation` gains the variants `UnquotedReference` and
  `PlainWord`, and `BareName` is no longer recorded inside a quotation. A `match` over it adds the
  two arms.
- New features, minor: a register declares `shape = "directory"` and `carries = [...]`: one directory
  per entry, each an anchor named by its basename that carries the one named `opt-in` register at
  its own directory, so an entry of it is cited `<kind>@<entry>@<id>`, as a milestone's slice specs
  are.
- New features, minor: an `opt-in` register declares `dir = "."` to keep its home at the own
  directory of the location that carries it, or of each entry of a directory register that carries
  it, as `<location>/<entry>/`. A Component cannot carry such a register.
- New features, minor: an `opt-in` register names in `components = [...]` the Components that carry
  it, the root included, each at its own `docs/<dir>/`.

## 0.7.0

- Migration, major: a register named `register`, and a Component, a location or a plan named
  `register`, are refused. A project renames it.

## 0.6.0

- Migration, major: a Component, a location or a plan named after a kind, such as `design`,
  `issue`, `path`, a declared register or one of `skill`, `agent`, `primer` and `instructions`, is
  refused, and so is a register named after one of those four. A project renames it.
- Migration, major: `document::Observation` has a variant `BareName`, a backticked span that is
  one word in the id grammar. Code that matches the enum exhaustively adds an arm.

## 0.4.0

- Migration, major: a register named `planned` is refused, as one named `path` is, since
  `planned` is now a kind of the reference grammar. A project that declares `[registers.planned]`
  renames it.
- New features, minor: `Finding` implements `Hash`, so findings can be collected in a set.

## 0.3.0

- Migration, major: every manifest carries `[project] checker-version`: the exact version of the
  checker the project runs, `"fixture"` in a mock project inside the directory of a library the
  binary links, and in a manifest a test only parses, or `"self"` where the checker is built from
  the project's own tree; it holds for mock projects too, an extension's included. A manifest
  without it, or a binary of another version, refuses every command with exit 2. A binary
  released before this one refuses a manifest carrying the key, as an unknown field.

## 0.2.0

- Migration, major: a declared anchor named `plans` and a `[registers.spec]` or
  `[registers.milestone]` table are refused, and so is `spec` or `milestone` in a location's
  `registers` list.
- Migration, major: a `[registers.thread]`, `[registers.argument]`, `[registers.criterion]` or
  `[registers.acceptance]` table is refused, and so is any of those names in a location's
  `registers` list. Rename a register of the project that carries one of them.
- Migration, major: a location declared at docs/plans/, and a component register whose `dir` is
  `plans`, are refused, because the tool constructs the anchor `plans` there. Move the location
  elsewhere, or give the register another `dir`.
- New features, minor: `[commits] refuse-branch-shas`, off when absent.

## 0.1.0

- the manifest file is `knowledge-architect.toml`.
- `[project] command` declares the command a project runs the checker by; `klarch`
  when absent. It is printed in messages and in generated index headers.
- `[agents] harness` declares the agent harnesses a project serves; `["claude"]` when
  absent. An empty list drops the CLAUDE.md requirement.
- a `command` that is empty or holds a line break or a backtick is refused.
