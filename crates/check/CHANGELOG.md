# Changelog of knowledge-architect-check

This file holds the entries of this crate only. The changelog of the whole project is CHANGELOG.md in its repository.

Categories, in order: Migration, New features, Workflow.

Versions with no category and no class: 0.1.0.

## Next release

- Migration, patch: each finding of the manifest that names a keyed table, `[locations.<key>]`,
  `[registers.<key>]` or an extension's top-level table, prints its key as TOML writes it: bare
  where it is a bare key, ASCII letters, digits, `-` and `_`, and otherwise a basic string with
  its `"`, `\` and control characters escaped, so a key such as `"a b"` or `"a.b"` is shown quoted where it
  was shown bare. A consumer whose tests pin those findings' texts changes them.
- Migration, major: `check` reports a `[changelog] assembled` path and a `[changelog]
  assembled-url` holding a line break, findings of the manifest in its first phase that stop the
  run: write the value on one line, in the project and in every project the consumer's tests build.
- Migration, minor: under the `claude` harness, `check` reports, in its last phase and on the path
  `CLAUDE.local.md`, a project whose `.gitignore` files do not cover `CLAUDE.local.md` at its root,
  the machine-local instruction file the harness loads: add the line `CLAUDE.local.md` to
  `.gitignore`, in the project and in every project serving `claude` that the consumer's tests
  build. A line of the clone's `.git/info/exclude` or of the per-user excludes file covers
  nothing, nor a line in another case than the name's, whatever case folding the clone declares.
  `commits` reports it on each commit it judges while the working tree's `.gitignore` files do not
  cover the file, and reports each judged commit whose tree holds the file.
- Migration, patch: the repair of a path-shaped span that names no anchor names the anchored form
  for a path of this project its ignore rules cover too, a directory with its trailing slash, which
  resolves whether or not the path exists, and the escape for any other path this tree does not
  hold, a file of another project included. A consumer whose tests pin that repair's text changes
  them.
- Migration, major: every project carries the home of the built-in register `principle` at its
  root, docs/principles.md or a docs/principles/ directory behind a `README.md` that links
  every subdocument, a heading register whose entries are level-three headings; a project creates
  it, with a title and no entry, and so does every project the consumer's tests build, mock projects
  included. An existing docs/principles.md or docs/principles/ at the root becomes that home and is
  judged as one: each level-three heading in it is a principle and owes its slug and a
  `**Constrains:**` list. The same file or directory in another Component is refused, a finding of
  phase 2 that stops the run. A location that names `principle` in its `registers` is refused, and
  so is a register the manifest declares under the name `principle` with a storage of its own.
- Migration, major: `CHECKS` of the module `run` gains `lists`, its type `[&str; 6]`. A program that
  names its type changes it.
- Migration, patch: a `rejected` entry cited by a principle is no longer reported as cited by no
  design entry, and the finding on one cited by neither reads "is cited by no design entry and no
  principle". A consumer whose tests pin that finding's text changes them.
- Migration, patch: a goals home in a Component other than the root that holds a slugged heading at
  another level than two is told to have each entry moved, where it was told to be deleted as
  holding no entry. A consumer whose tests pin that repair text changes them.
- Migration, patch: each finding that names a `[project] components` row, as the declaration of
  an anchor, shows the row as the manifest writes it, such as `./x` or `x/`, where it showed the
  row as git lists the path, and `""` for the empty string. An anchor given no name is said to
  have none, in words, where the name showed as an empty span: a row that spells the project's
  root, such as `.`, "spells the project's root", an empty `[project] name` "is empty", and an
  empty location key, shown as `[locations.""]`, "is an empty key". A consumer whose tests pin
  those findings' texts changes them.
- Migration, patch: under the lockstep, where every changelog crate inherits its version from the
  workspace, the finding on a version that does not follow the next lower one by its highest class
  reads "the highest class of its entries over every changelog crate, <class>, in `<component>`",
  naming the first crate in the manifest's order whose entry carries that class, where it read
  "the highest class of its entries, <class>" at a file that could hold a lower one. The finding
  sits where it sat, and its text outside the lockstep is unchanged. A consumer whose tests pin
  that finding's text changes them.
- Migration, patch: the finding on an entry whose category's `[changelog.category-components]` row
  names no Component reads "the category `<category>` is admitted for no Component by
  [changelog.category-components]", with the repair "add this Component to the category's row",
  where it named the Components as an empty list and offered to move the entry to the changelog of
  a Component the category admits. A consumer whose tests pin that finding's text changes them.
- New features, minor: a principle is cited `principle@<id>`, and the principles home by a
  `register` reference that names the register `principle` and no anchor; either reference written
  with an anchor is malformed.
  The check `lists` reports a principle whose body carries no `**Constrains:**` list or two, a
  list with no item, and an item that is not one Component's name or `*`, in backticks. A design
  head or a principle may end with a `**Relies on:**` bullet list naming the design heads and
  principles it stands on, and `lists` reports an item that is not one reference to a design head
  or a principle, an item the entry's body above the label does not cite, an item naming the entry
  itself or named a second time, a list with no item, a list that is not the entry's last block,
  and a list on an entry of any other register; and a `**Constrains:**` list on an entry of any
  register but `principle`. For both labels, `lists` reports a list outside
  every entry of every register, and a line a reader takes for the label that the parse reads as
  none, such as `**Relies on**:`, a label in a block quote, or a label with text after it on its
  line.
- New features, minor: `FindError`, the typed error of `Manifest::find_typed`, re-exported beside
  `Manifest`. `Manifest::find` now stops at a directory's entry for the manifest that cannot be
  read for a reason other than its absence, such as a directory that cannot be searched, where it
  walked past it, and walks up from the absolute form of a relative start, where it stopped at the
  start's first component.
- Migration, major: `[history]` is a built-in table of the manifest, which
  `knowledge-architect-model` parses, so an extension that registers a top-level table `history`
  no longer receives it: every run reports "[history] is missing, and an extension this binary
  registers reads it", and a `[history]` holding a key other than `base` fails the parse of the
  manifest. Rename the extension's table.

## 0.11.0

- Migration, patch: the repair of the finding on an id written as a plain word, where the word is
  meant as an ordinary term, asks for the entry to be renamed so that its slug is not an ordinary
  word whatever its kind, a design entry included, where it asked a design entry's slug to state its
  decision. A consumer whose tests pin that repair text changes them.
- Migration, major: every plan document is a directory. A spec `docs/plans/specs/<id>.md`, in a group
  of specs/ or not, moves to `docs/plans/specs/<id>/README.md`, and a slice
  `docs/plans/milestones/<milestone>/<slice>.md` to `docs/plans/milestones/<milestone>/<slice>/README.md`;
  a spec file, or a slice file beside a milestone's `README.md`, is a finding naming the directory. A
  subdirectory of specs/ that holds a `README.md` is a spec, and any other is a group, as before. The
  sections Threads and Arguments of a plan's `README.md`, a milestone's and each slice's included,
  move with their items to a `deliberation.md` beside it, which holds those two sections: a
  `README.md` holding either is a finding. A plan's directory holds nothing else but `search/`,
  with `discussion-<n>.txt` and `design-audit-<n>.txt` alone, and `transcripts/`, with `<n>.txt`
  alone, `<n>` a number from 1 with no leading zero; a milestone's holds besides its `index.md`, its
  slices' directories and `harvested/`. The `.txt` files are never parsed. No citation changes: `spec@plans@<id>`, `spec@<milestone>@<slice>` and every item
  reference resolve as before, and a `path` reference to a plan document's directory or to a file in
  it is refused, its finding naming the plan's reference. A project moves each file with `git mv`,
  moves the two sections by hand, then runs `klarch index`, all in the commit that moves the pin,
  per the primer's section "Every commit of a branch is judged by the checker at its tip". This holds for every project the consumer's tests build, mock
  projects included. `init` writes the homes of specs/ and milestones/ with a text that states the
  new layout.
- Migration, patch: the repairs of the finding on a span shaped like a path that names no anchor,
  and of the finding on a `path` reference whose anchor is no anchor of the project, name the form
  of a file of another project, `path@elsewhere@<project>/<path>`, the project's name as its first
  segment. A consumer whose tests pin those repair texts changes them.
- Migration, patch: the check named `generated` reports less: a generated file that differs from what
  it would be generated as by its line endings alone is current, as an installed file already was, so
  a clone under `core.autocrlf=true` passes with no declaration of its own. `check --fix` neither
  writes nor refuses over such a file, and `index --staged` does not name its working copy; `index`
  still writes where the bytes differ. A consumer whose tests pin the finding on such a file changes them.
- Migration, patch: the finding that a span "is shaped like a path and names no anchor" reports
  less: a spec's or a milestone's directory, and every directory under it, is no place it reads a
  span's first segment from, so a span whose first segment names a file or a directory only there,
  such as a milestone's `index.md`, is no longer reported. A consumer whose tests pin that finding
  on such a span changes them.
- Migration, major: `[changelog]` is a built-in table of the manifest, which
  `knowledge-architect-model` parses, so an extension that claimed a top-level table `changelog` no
  longer receives it: the manifest's resolve reads the table, whose
  key `categories` is required, and refuses one that does not deserialise.
- Migration, major: `CHECKS` of the module `run` gains `changelog`, its type `[&str; 5]`. A program
  that names its type changes it.
- New features, minor: a landed slice is harvested by moving its directory under its milestone's
  `harvested/`. A harvested slice's files leave the walk and are parsed for their definitions
  alone, a definition there still counting against a live one of the same id; a harvested slice,
  or an item it defines, is cited from inside its milestone's directory only, and a relative link
  into `harvested/` from outside it is refused.
- New features, minor: where the manifest declares `[changelog]`, the check named `changelog` judges
  each changelog crate's `CHANGELOG.md`: its preamble, which the manifest determines and which a
  finding gives whole; then `## Next release`, required and possibly empty; then one section per
  released version, in descending order, none empty, its heading three numbers with no leading
  zero, a heading of a pre-release or with build metadata being a line of no grammar; each entry
  `- <category>, <class>: <text>`, of a category declared and admitted for its crate, and a class
  among patch, minor and major, or `- <text>` in a version `unclassed` lists; each released version
  following the next lower one by its highest class, as Cargo's semver reads it, over every crate
  together where every one inherits the workspace's version: under `0.y.z` with `y` at 1 or more, a
  minor release bumps `y` and a major one bumps `y` or gives `1.0.0`, and under `0.0.z` every
  release bumps `z`, a major one also admitting `0.1.0` or `1.0.0`; a crate's package holding its
  changelog, as Cargo lists the files it packages, by `include`, or by `exclude` where no `include`
  is set, with the files `readme` and `license-file` name, a pattern Cargo refuses being a finding;
  and a changelog crate with no `CHANGELOG.md`, one whose `CHANGELOG.md` or `Cargo.toml` a `[walk]`
  row keeps out, and one whose `Cargo.toml` cannot be read, is refused by
  `knowledge-architect-cargo-reader`, or, where `components` lists it, is missing or declares no
  package. A line of no grammar is the last phase's finding, so `id` and `worklist` answer over it.
  With two changelog crates or more, the assembled file of the whole project is a generated file,
  written by `index`, `index --staged` and `check --fix`, which write no byte of a crate's
  changelog, and refuse, writing nothing, over a directory at its path, over a file there without
  the generated header or that is not text, while a line would be omitted, a line of a preamble
  that the preamble the manifest determines lacks included, and while a changelog
  crate's `CHANGELOG.md` or `Cargo.toml` above cannot be read; the finding over a file without the
  header names moving it away. An assembled path that is empty or `.`, in the installer's
  namespace, or the path of another generated file, is a complaint of the manifest or a finding of
  phase 2, and one that is a changelog crate's own `CHANGELOG.md` is a finding. With one changelog
  crate, nothing is assembled, and a file at the assembled path that opens with the generated
  header is a finding naming its deletion. A manifest that declares no such table is checked as
  before, and its `checked:` line names no `changelog`.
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

- Migration, patch: the findings on the installed agent files, one missing, differing or unshipped, a
  deletion of one not staged, and a root CLAUDE.md that does not import the primer, no longer stop a
  run in phase 2: the last phase reports them, beside every other finding, in a check named `agents`
  on the `checked:` line, and a reference to what a missing file defined is reported beside them.
  `index`, `index --staged`, `id`, `worklist`, `new-component`, `check --fix`'s generated files and
  an extension's `prepare` no longer wait for them. A consumer's test that pins a stop in phase 2 on
  such a file changes.
- Migration, minor: `commits` reports a commit's tree whose `[walk]` rows, or an extension's generated list, keep the root CLAUDE.md out under the `claude` harness, as `check` reports it, in phase 2. A branch holding such a commit
  repairs it: no row may keep that file out.
- Migration, minor: the goals home, its goals and its head alike, cites only a goal or a register's
  home of the root; every other reference written there is a finding, a register's home of another
  Component, a design head, an issue, a path and a skill or an agent among them. A project rewords each goal that cites
  such an entry through goal-setting, its owner ruling each rewording, the draft mode of
  the goal-setting skill's section "Drawing out the owner's intent" serving where the citations touch few
  goals, and never by removing the backticks; the review of the whole goal set the standard's entry
  names may follow as work of its own.
- Migration, major: the register `goal` is carried by the project's root alone. A goals home in any
  other Component, docs/goals.md or docs/goals/, is a phase-2 finding that stops the run: a project
  deletes it where it holds no goal, and otherwise moves each goal to the root's goals home or turns
  it into a design head, by the goal-setting skill's section "Reviewing the whole goal set". This holds for
  every project the consumer's tests build, mock projects included. `init` and `new-component` write
  no goals home for a Component.
- Migration, minor: a goal is cited `goal@<id>` and the root's goals home by the kind `register` and the register `goal` alone, with no anchor. `goal@<anchor>@<id>`, `register@<anchor>@goal` and the same form with the anchor `*` are malformed, each
  finding naming the form with no anchor. A project respells its goal references, in its documents,
  its Rust comments and its mock projects, for instance with
  `perl -pi -e 's/\bgoal\@[A-Za-z0-9*_-]+\@/goal\@/g; s/\bregister\@[A-Za-z0-9*_-]+\@goal\b/register\@goal/g'`
  over its tracked Markdown and Rust files, its installed agent files apart, which the install
  rewrites.
- Migration, minor: a reference whose id, or whose path after its anchor, ends in a line number or a
  fragment, as `:<line>`, `:<a>-<b>` or `#<heading>`, and whose written form resolves to nothing,
  is judged again without the suffix: where that form resolves, the finding names it and asks to
  drop the suffix, and where it does not, the finding is the one that form meets, its repair saying
  to drop the suffix too. A suffixed reference whose written form resolves still passes, and a
  `planned` path whose path before the suffix exists is still told it points into it. One span
  that passed is now a finding: a suffix with no path before it, such as `planned@<anchor>@:12` in
  a plan document, which names no path. A project writes the path it means, and names the point
  inside the target in prose.
- Migration, minor: `commits` reports a commit whose message's ignore batch git refuses, as for a
  span naming a path beyond a symbolic link of the working tree, as a finding naming that commit;
  the run exits 1, where it printed the commit failed above `PASSED: no findings` and exited 0.
  Where a tree the span is judged in holds the path, the span is correct and the project runs
  `commits` again from a working tree that holds the path as that tree does; otherwise it rewords
  the span, as the finding says.
- Migration, minor: a register's `register.toml` whose bytes are not UTF-8 is one finding, under
  `check`, `check --staged` and `commits`, where it was read as absent; its group directories are no
  longer reported as undeclared, and an instance with none, which got no finding, gets this one. A
  project re-encodes the file as UTF-8.
- Migration, minor: the primer's import line counts only as the root CLAUDE.md's first line, exactly,
  with no space before or after it; anywhere else, the check `agents` reports that the root
  CLAUDE.md does not import the installed primer on its first line. A project moves the line to the
  top of the file, above its title. This holds for every project the consumer's tests build, mock
  projects included. `init` writes the import line first, then the title.
- Migration, patch: a backticked `#<id>` or `<word>#<id>` is read by no lint, where it was reported
  as the slug form the `@` grammar replaced wherever its id was an entry or its word an anchor or a
  kind. The dump of `Model::canonical_with` loses its `retired-slug-ref` rows. A consumer's test
  that pins that finding or those rows changes.
- Migration, patch: a register's `register.toml` that does not parse is one finding, and its group
  directories are no longer each reported as undeclared. A consumer's test that pins those
  findings changes.
- Migration, patch: a directory at a register instance's `README.md` or `index.md` path is no longer
  also reported as an undeclared group; the finding on the missing file names moving out what the
  directory holds, then its removal. A consumer's test that pins the group finding changes.
- Migration, patch: a `path@elsewhere@<path>` whose last segment, `.` apart, is `..` or absent, as
  `.`, `<dir>/..`, `/`, `:12` or `#x`, is no longer reported as resolving in this tree, as a
  directory of that tree. A consumer's test that pins that finding changes.
- Migration, patch: `commits` no longer reports a message's `path` reference to a target git ignores
  as not existing where no document of the commit's tree cites that target, as `check` already
  exempted such a reference in a file. A consumer's test that pins that finding changes.
- Migration, major: `CHECKS` holds four names, so its array type changes, and `foundation` no longer stops on the
  installed files. A consumer's test over the installed set asserts it in the report of `run_with`.
- Migration, major: `RetiredForm` and the variant `Observation::Retired` leave the `document`
  module of `knowledge-architect`, since no scanner rule reads the form they carried. A program
  that names either drops it.
- Migration, major: `Parsed::trouble` holds an `Option<Trouble>`, where it held an
  `Option<String>`. `Trouble`, exported by the `document` module, holds the statement, `what`, and
  its repair, `action`. A program that read the string reads `what`, and `action` for the repair.
- New features, patch: a finding names the repair its cause needs, and each case with its repair where
  the causes need different ones, in every family below; under `check --staged`, a missing or
  out-of-date register index names `index --staged`.
- New features, patch: the reference findings: a suffixed `path@*@<file>:<line>` names the form without
  the suffix; a `planned` path outside the plans directory whose target exists names its `path`
  form; a target that does not resolve is told "repair the pointer, or delete it"; a link target
  refused for a `..`, a `.` or a leading `/` names the plain link where the target lies under the
  file's directory and a `path` reference otherwise; an unanchored path that reaches an existing
  file through a `..` or a leading `/` is no longer offered the `planned` form; the plain-word
  lint's repair for a design entry names the rename alone.
- New features, patch: a slug defined twice names, beside keeping one definition, the new id two
  distinct entries that share it need; a slug written where it defines nothing names the
  reference form of what it resolves to; a slug inside a plan's item sections is told its site.
- New features, patch: the manifest's complaints name the edit each needs: a register's `dir` outside
  the id grammar, an opt-in register's `components` row, each complaint on a register's
  declaration, and an anchor name refused, as reserved, as a kind's name, as shared or as one no
  reference can spell, each renamed where that name is declared, and a `[project] components` row
  that spells the root deleted.
- New features, patch: phase 2 names the repair of each cause: a document whose parse cannot be
  trusted, by its cause, a deletion not staged, a directory in its place, bytes that are not UTF-8,
  an HTML comment that never closes, a Rust source the parser cannot read; a blob git's object store
  lacks; a README.md that is a directory; a line of `-` or `=` under a paragraph meant as no
  heading; a root CLAUDE.md kept out of the walk, by a walk row, an extension's table, or
  `harness = []`; a symlink at a generated path, removed so the file is generated in its place.
- New features, patch: the `agents` findings name the step before the install: a shipped file git does
  not list, by a directory in its place or an ignore rule; a directory in an installed file's
  place, whose content is moved out before its removal; an unshipped file of the namespace that is
  the project's own, renamed out of it first.
- New features, patch: the `generated` and `registers` findings: a generated file that cannot be read
  as UTF-8, or a directory at its path, is named as such, the directory's content moved out before
  its removal; a missing index names one repair in both
  families; a file of another suffix in an instance names a rename; a declared group with no
  directory names its first entry; a frontmatter block that does not parse, a missing block, an
  undeclared key and a misplaced owed subsection name the repairs their register admits; a
  `register.toml` that does not parse names its one valid shape.
- New features, minor: the package `knowledge-architect-check` holds the checks and the logic of the commands that run them
  or install the workflow as typed functions, with no clap in them, in its module `commands`. A project keeps naming
  `knowledge-architect`, whose every public path stays, and which still holds the binary `klarch`.
- New features, minor: the package `knowledge-architect-model` holds what knowledge-architect reads of
  a project, the manifest, the walk, the parse, the entity table, phases 1 to 3 and the resolver, for a
  tool that needs them and no check. Every public path of `knowledge-architect` stays. `Model` and
  `Manifest` are that crate's types, so the methods of theirs the checker calls, such as
  `Model::listing`, are public through `knowledge-architect` too. The summary's checker-source line and
  the `cargo clean` of the foreign-build refusal name the crate.

## 0.9.0

- Migration, minor: a string literal of Rust source that no `let`, `const` or `static` binds is read
  whole, its text after an escape such as `\n`, `\"` or a line continuation included, so a
  reference or a lint there is reported as anywhere in prose. A finding it brings is repaired as
  the finding says.
- Migration, minor: a `path@elsewhere@<path>` whose path names a file of this tree relative to
  the document that writes it is reported, as one read from the root or an anchor's directory is;
  the finding names the reference at the deepest anchor that holds the target, and the repair is
  to write it so.

## 0.8.0

- Migration, major: every Component carries the home of a built-in heading register, `rejected`, its home in every Component, a file rejected.md or a directory rejected/ under its docs/, and its
  rejected-alternatives.md under docs/ is no longer a required document. Move each Component's rejected-alternatives document to its
  `rejected` home and turn each entry into a level-three heading that names the design not kept,
  its slug last, its body opening with its `live` or `void` marker, its "lost to" clause dropped;
  then cite each entry, `rejected@<anchor>@<slug>`, from the design heads whose argument covers it.
  A new check reports an entry that no design entry cites. Choosing the slugs and the citing heads
  can be handed to subagents, one per Component, that propose them for review and then apply them.
  This holds for every project the consumer's tests build, mock projects included. A plan named
  `rejected` is now refused, as any kind's name is. Run `cargo klarch check` after the move: its
  findings name a missing home, an unslugged heading and an uncited entry. Then run the
  design-record axis of the audit, the project-audit skill's section "The design-record axis".
- Migration, minor: every id the checker defines has two segments or more, `[a-z0-9]+(-[a-z0-9]+)+`:
  a register entry's id, a plan document's, a plan item's, a skill's or an agent's name and a
  section slug. A slug of one segment is reported where it is defined, and an issue file, a
  milestone, a spec, a skill or an agent named by one word is refused. Rename each such id with a
  second segment, and every reference to it; a plan document numbers its argument items `arg-1`,
  `arg-2`, and so on. A register's name and its directory keep the grammar of one segment or more.
  This holds for every project the consumer's tests build, mock projects included.
- Migration, minor: a defined id written outside its reference form is reported, by three lints of
  the last phase: a reference-shaped token outside backticks, an id in backticks alone, which was
  reported for a skill's or an agent's name only, and an id written as a plain word. Each finding
  names the reference to write, or every candidate where several entries define the id; a plain
  word meant as an ordinary term shows a slug that names a subject, and the entry is renamed to
  state its decision. Text inside double quotes, typographic or straight, or on a blockquote line,
  is read by none of the three, and a token beside a backticked reference to an issue entry in its
  paragraph is not reported. Run `cargo klarch check` and repair each finding. Commit messages are
  judged too, by `commits`.
- Migration, major: `document::Observation` gains the variants `UnquotedReference` and
  `PlainWord`, and `BareName` is no longer recorded inside a quotation. A `match` over it adds the
  two arms.

## 0.7.0

- Migration, minor: a `path` reference whose target is a register's home is reported: a heading
  register's file, its directory or that directory's `README.md`, a file register's directory, and
  the plans directory's `specs/` and `milestones/`. A project writes it as
  `register@<anchor>@<register>`, as the same form with the anchor `*` and the register `goal` for every Component's goals home; this holds
  for mock projects too. The finding's repair names the form, and no `check --fix` writes it. A
  file-or-directory pair in one sentence becomes one span, a span with a line number or a fragment
  is repaired by hand, and a project's root CLAUDE.md that restates a home is among the sites. This
  command rewrites the common forms in the files it is given:

  ```sh
  perl -pi -e 's{\x60path\@([^\@\x60]+)\@docs/(design|goals|tripwires)(?:\.md|/README\.md|/)?\x60}{"\x60register\@$1\@".{design=>"design",goals=>"goal",tripwires=>"tripwire"}->{$2}."\x60"}ge; s{\x60path\@([^\@\x60]+)\@docs/open-issues/?\x60}{\x60register\@$1\@issue\x60}g; s{\x60path\@plans\@(spec|milestone)s/?\x60}{\x60register\@plans\@$1\x60}g' <files>
  ```
- New features, minor: a register's home is cited `register@<anchor>@<register>`, at a Component, a
  location, `plans`, or `*` for every Component's own; it names the home in whichever shape it has,
  so a home that outgrows one file breaks no reference.

## 0.6.0

- Migration, minor: under the `claude` harness, every level-two heading of the root CLAUDE.md, of
  each project skill, `.claude/skills/<name>/SKILL.md`, and of each project agent,
  `.claude/agents/<file>.md`, ends with a slug, two hashes and the id in backticks. A project adds
  one to each such heading; this holds for mock projects serving `claude` too.
- Migration, minor: a project skill's directory and a project agent's file are named in lower-case
  words joined by hyphens, and a frontmatter `name`, where one is set, equals that name. A
  skill's directory is not `synced`, nor begins `anthropic-skills`, which the harness does not
  load. A project renames a skill's directory, an agent's file or a frontmatter `name` that breaks
  one of these rules.
- Migration, minor: under the `claude` harness, a backticked span that is exactly the name of a
  skill or an agent, installed or the project's own, is reported. A project writes it as the
  reference, `skill@<name>` or `agent@<name>`; this holds for mock projects serving `claude` too.
- Migration, minor: the installer's namespace holds every
  `.claude/workflows/knowledge-architect-<name>.js`: `install-agent-skills` writes and removes
  those files, and `check` compares them byte for byte with the shipped set, as it does the skills
  and agents. A project renames its own saved workflow of such a name.
- Migration, patch: under the `claude` harness, a slug at a level-two heading of the root
  CLAUDE.md, of a project skill or of a project agent is no longer reported as a misplaced
  definition; it defines a section. A project whose tests pin the misplaced-definition findings of
  the core's checks removes those it expected there.
- Migration, major: `document::Observation` has a variant `BareName`, a backticked span that is
  one word in the id grammar. Code that matches the enum exhaustively adds an arm.
- Migration, major: `extension::Tree::Commit(&CommitTree)` is `Tree::Snapshot(&Snapshot)`, and
  `Snapshot::revision` says whether the snapshot is a commit's tree or the one git's index would
  commit. An extension renames the variant and the type; under `check --staged` it is prepared
  over a snapshot with `Purpose::Check`, and under `index --staged` and the comparison of
  `check --fix` with `Purpose::Index`.
- New features, minor: under the `claude` harness, a skill, an agent and their sections, and a section
  of the primer or of the root CLAUDE.md, are cited with no anchor: `skill@<name>`,
  `skill@<name>@<slug>`, `agent@<name>`, `agent@<name>@<slug>`, `primer@<slug>` and
  `instructions@<slug>`. Each resolves against the installed copies and the project's own files,
  and `show` prints each.
- New features, minor: `extension::Tree` is `Clone` and `Copy`.

## 0.5.0

- Migration, minor: the second section every spec of specs/ and every milestone document owes is
  titled `How the work is done`, where it was `How a step is worked`. A project renames that
  heading in each of its plan documents; this holds for mock projects too.

## 0.4.0

- Migration, minor: a heading that markdown reads and the checker does not is reported in phase 2:
  a setext heading, a line underlined with `=` or `-`; a heading after a list or block-quote marker
  on its line; and a heading with no text. A slug on a line indented four spaces or more, or by a
  tab, or after `#` marks followed by a no-break space, defines nothing and is reported as written
  in the middle of a line. A project rewrites each such heading as a line that opens with `#`
  marks, a space and text.
- New features, minor: a plan document cites a path its work will create as
  `planned@<anchor>@<path>`. The anchor and path follow the rules of a `path` reference, and the
  target must not exist; once it does, the finding asks for the `path` form. The form is legal in
  the plans directory only, and the repair of an unanchored path in a plan document names it.
- New features, minor: `Finding` implements `Hash`, so findings can be collected in a set.
- New features, minor: `CHECKER_VERSION` is the version of the core library, the value a project's
  `[project] checker-version` must hold. A test that copies a mock project out of its library's
  directory writes it into the copy's manifest.

## 0.3.0

- Migration, minor: a generated index with one row says `1 entry`, not `1 entries`. A project with
  such an index runs `index`, or `check --fix`, once after moving to this version.
- Migration, minor: `cli::refuse_another_version` refuses a run over a project whose
  `[project] checker-version` the binary does not satisfy. A project's maintenance crate or
  extension binary calls it in its `main`, after `cli::refuse_a_foreign_build` and before its
  match on the command, as the crate's template shows; without the call, that binary enforces no
  pin.
- New features, minor: a backticked path-shaped span is reported only when its first segment names a
  file or a directory the tree's listing holds, read from the root, from every anchor that is a
  directory and from the document's own directory. A media type, a unit, a git ref or another
  machine's path, such as `application/json` or `origin/main`, can be written in backticks.
- New features, minor: the retired slug reference is reported only when its id is an entry of the
  project, or its word an anchor or a kind. An issue number `#123` or a directive `#include` can be
  written in backticks.

## 0.2.0

- Migration, major: every project carries docs/plans/ at its root, holding a `README.md`, specs/ and
  milestones/, and each of the two holds a `README.md` and a generated `index.md`. Move each spec
  into specs/ as one file, and each milestone into milestones/ as a directory holding its
  `README.md`; then run `index`. Any other file or directory directly under docs/plans/ is a
  finding.
- Migration, major: a `path` citation of a plan document is refused. Cite a spec as
  `spec@plans@<id>`, a milestone as `milestone@plans@<id>` and a step of a milestone as
  `spec@<milestone>@<step>`. A citation from outside the plans directory of a file inside it is
  refused as reaching inside the anchor `plans`.
- Migration, major: a plan document owes its sections: a spec of docs/plans/specs/ and a milestone's
  README the plan sections, in order, and a step spec the step sections. Add the missing ones.
- Migration, minor: a `path@*@<path>` reference that only a declared location carries is reported,
  as the design of the generic form always said; anchor it at the location instead.
- Migration, major: an item of a plan cited from outside it is refused; cite the plan whole. A
  backticked span whose head, before its first at sign, is `spec`, `milestone`, `thread`,
  `argument`, `criterion`, `acceptance`, `plans`, or the id of a spec or a milestone, is now a
  reference candidate.
- New features, minor: the plan items, `thread`, `argument`, `criterion` and `acceptance`: a
  level-three heading with its slug under the section of its kind, cited
  `<kind>@<plan>@<id>` from inside its plan, where each spec file and each milestone is an anchor.
- New features, minor: the reference kinds `spec` and `milestone`, carried by the anchor `plans`, and
  one anchor per milestone directory, carrying `spec` for its step specs. `show` prints a spec
  or a milestone document, and every reference to it.
- New features, minor: `commits` refuses a citation of a commit of its range by SHA, in a message or in
  a document of a commit's tree, where the manifest turns it on.

## 0.1.0

- phase 2 reports an installed agent file missing, differing or unshipped, its deletion
  not staged, and a root CLAUDE.md that does not import a shipped primer or that the walk keeps
  out. `commits` does not compare installed files.
- `cli::Gathered` gathers what a run reads before any check; `complete_working_tree`
  returns it.
- `cli::Command`, `extension::Inputs`, `extension::ExtensionReport` and
  `extension::Resolution` are non-exhaustive.
