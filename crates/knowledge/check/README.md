# The checker

How a project's knowledge is checked: its documents, the references between them and the registers
they carry. This Component is the generic part. A subject that belongs to one project is an
extension of it, per `design@check@extensions-compiled-into-the-binary`.

The package is `knowledge-architect-check`, and a project that runs the checker or writes an extension does not name it: it pins
`knowledge-architect`, whose binary `klarch` and library are built on this one. Installing, the usage of each command but `check` and `commits`,
and the exit codes are `path@cli@README.md`. This file holds the rules a project's documents are
checked by. Its commands are written `cargo klarch <command>`, the command this repository declares.

## Who it serves

We focus on substantial Rust and Cargo projects, including mixed-language
projects. See `design@knowledge-architect@built-for-rust-projects-developed-by-agents` for the
conditions of the development workflow.

**It needs `git` 2.43 or newer on the path, and a project inside a git worktree.** What the tool reads is what
`git ls-files` reports from the project root, so every pattern git honours decides the walk,
nested `.gitignore` files included, and a file git tracks is read whatever the ignore rules say.
The walk covers Markdown and Rust files, and the comments of TOML and YAML files, per
`design@model@comments-of-configuration-files`.
A file whose name holds a line break, or a name Windows cannot create, is read by nothing and
reported once with the reason, any line break escaped: name it in `[walk] skip-files` or in an
ignore rule to keep it.
Neither failure is silent: no binary and no worktree are both exit 2 naming the reason, never an
empty walk. `check --staged` reads the tree git's index would commit the same way:
HEAD's tree with the staged changes, a file added with `git add -N` left out, as `git commit`
leaves it out. The decisions are `design@model@git-supplies-the-walk`,
`design@git@failed-git-is-an-error`, `design@version-control@git-floor` and
`design@check@staged-tree-source`.
Git is asked about the repository the project's directory lies in, whatever `GIT_DIR`,
`GIT_WORK_TREE` or a variable like them names in the environment, and through the index
`GIT_INDEX_FILE` names where it is set. So `check --staged` runs as a pre-commit hook and judges
the tree the commit records, `git commit -a` included, per
`design@git@repository-variables-dropped` and `design@git@index-file-variable-kept`.

## `check`

**A run prints the summary first, its findings under it, and its verdict on the last line** —
`PASSED: no findings in the structure of the project and its record`, `FAILED: 1 finding above`, or `FAILED: n findings above`. The verdict is
derived from the finding list rather than tracked beside it, so it cannot disagree with the exit
code. **The verdict is the last line**, a printed form
`design@knowledge-architect@printed-output-internal-unless-named` names; the summary lines and the
finding lines are internal. The summary block prints on a failing run as well as a passing one, so
a reader taking the tail of the output has to reach the verdict rather than the counts. When a finding sits in a
file git does not track, one note naming each such file follows the findings, above the verdict:
the walk reads untracked files, and a scratch file left in the tree fails the run like any other.
In a project that serves `codex`, another note there says when AGENTS.md exceeds 30,000 bytes, since
Codex reads 32,768 by default. It does not fail the run, and `generate` prints it too. See
`design@check@handbook-must-match-its-sources-and-the-running-tool`.

**The `checker source:` line names the binary's own source directories**, compiled into it, and
counts the walked files under them whose string literals are read as data rather than prose, per
`design@check@checker-directories-are-compiled-in`. A directory inside the tree is printed relative to
the root, and one outside it as an absolute path. A binary installed with `cargo install` names its
source in cargo's registry, outside the tree, so its count is 0 and nothing of the project is read
differently. A maintenance crate that runs the checker names its own directory, as the setup
scaffold's `main` does, so the literals of that crate's Rust files are data, and its comments stay
prose.

**A run is four phases, and it stops at the first that finds anything.** Phase 1 resolves the
manifest: a declaration the tool refuses is reported and acted on by nothing. Phase 2 reads the
tree against what the manifest declares: a file the walk could not read, a name it refuses, an
anchor or a register home that is not there, a home a walk row keeps out, a declared path that
does not exist, a file git both tracks and ignores, a symlink or a submodule, a heading markdown
reads and the checker does not. Phase 3 builds the entity table: a slug or an entry id where none may sit, or
defined twice. Each of these says the model is incomplete, and a finding computed from the model
afterwards would be unreliable in both directions, so the run prints that phase's findings, says
which phases were not judged, and exits 1. Phase 4 is every check, over the complete model:
`check`'s `agents`, `generated`, `registers`, `lists`, `references` and, where the manifest
declares `[changelog]`, `changelog`, and, where a lock file holds the tools, `versions`, each a module under
`path@check@src/check/`, then each registered extension's, per
`design@check@an-extension-plugs-in-through-phased-hooks`. `agents` checks that the project
has adopted the handbook, private paths and their ignore rules. It asks for the
adoption in a run that stops in phase 2 or 3 too. `references` judges
every `` `<kind>@<anchor>@<id>` `` reference against the entity table — a register kind against the
entries its home defines, the `path` kind against the tree, the `planned` kind against its absence
from the tree, the `register` kind against the anchors that carry the register — and reports the unanchored path shape
where its first segment names something of this project, and a defined id written outside its reference form: a reference-shaped token outside backticks, per
`design@check@a-citation-without-backticks-is-reported`, an id written in backticks alone, per
`design@check@backticked-bare-id`, and an id written as a plain word, per
`design@check@an-id-used-as-a-plain-word-is-reported`. An id several entries define gets one finding listing each
reference, and a quotation, between double quotes or on a blockquote line, is read by none of the
three, per `design@check@quotation-read-by-no-id-lint`.
In the goals home, which the root alone carries, its goals and its head alike, `references`
refuses every reference that is not a goal or a register's home of the root, per
`design@check@goals-home-cites-only-goals-and-root-homes`.

**A file that faces readers no reference reaches is declared free of citations**, in the
manifest's `[walk.citation-free]` table, by two lists of globs, each empty when absent; a key other
than these two is refused:

```toml
[walk.citation-free]
all = ["crates/*/CRATES-IO.md"]
entries = ["templates/*.md"]
```

- **`all`**: the file holds no reference. Every span that parses as one is a finding, whether or
  not it resolves, and no span of the file is resolved. Every other finding in the file, of a
  lint, a malformed span, an anchor where the kind goes or a link, names a rewrite in words, so
  such a file cannot print a path of the tree in backticks. Such a glob is matched against the
  files the walk reads.
- **`entries`**: the file holds no reference to an entry or to an anchor of the project. It may
  cite a path under the anchor `*` or `elsewhere`, a register's home under `*`,
  the goals home `register@goal` or the list of working documents `register@work`. A
  reference to an entry of any register, a `path` or `register` reference under an anchor the
  project declares or constructs, a `planned` reference and an `instructions` reference are
  findings. A refused span is not resolved; an admitted one is resolved as anywhere else. Every
  other finding in the file names a rewrite in words, or a form the level admits. Such a glob is
  matched against the files the walk reads.

A placeholder in angle brackets passes at both levels, and a commit message is matched by no
glob. The dialect has three rules: `*` matches any run of characters within one path segment,
never a `/`; a segment that is exactly `**` matches any number of whole segments, none included;
and a glob ending with `/` names every file under each directory it matches. Every other
character is itself, `?` and `[` included. A glob is spelled as git lists a path, relative to the
manifest's directory, with no leading `/`, no `.` or `..` segment and no empty segment; a glob
spelled otherwise is a phase-1 finding, and declares nothing. Phase 2 reports a glob that matches
no file it is matched against, and a walked file a glob of each level matches, which is read at
`all` until one glob is narrowed.
The directory of an anchor other than the root has no spelling under its own name, so a reference
names it from the anchor above it, as `path@<parent-anchor>@<dir>/`, per
`design@check@deepest-anchor-wins`. An illustration of a form writes its id as a placeholder
in angle brackets, as `path@*@<path>`, per `design@model@a-reference-is-live-in-every-prose`: a span
with an empty id is malformed.
`registers` judges the shape of what each anchor carries: a file
register's optional introduction, reserved paths, groups and entry shapes, a directory home's links, and the
internal headings of subjects. A check the tree
gives no input to is printed as not run rather than counted. There is no way to select a subset:
the checks cross the phases, and a run over a passing tree costs under a second. The argument is
`design@check@a-single-check-cannot-be-run-alone`.

**`versions` compares the tools a project builds with the version it pins.** It reads
`knowledge-architect` and its libraries for gates, mutation and tests in each Cargo.lock
of the tree being judged, and reports a version other than `checker-version`:

```text
Cargo.lock  `knowledge-architect-gates` is 0.11.0, and checker-version in knowledge-architect.toml is 0.12.0
    → require version `=0.12.0` in the Cargo.toml that `cargo tree -i knowledge-architect-gates@0.11.0` names, run `cargo fetch`, and commit both files
```

It says nothing without a lock file, or where the pin is `"self"` or `"fixture"`. To keep
another version on purpose, list the lock file under `skip-files` in `[walk]`. None of its crates is then
compared, and extensions do not receive the file. See `design@check@library-versions-compared`.

**A project that keeps one changelog per published crate declares `[changelog]`**, and the check
`changelog` judges them; a project that declares none is asked nothing:

```toml
[changelog]
assembled = "CHANGELOG.md"
categories = ["Migration", "New features", "Workflow"]
unclassed = ["0.1.0"]

[changelog.category-components]
Workflow = ["methodology"]
```

- **The changelog crates** are the Components `components` lists, or, where it lists none, every
  Component whose `Cargo.toml` Cargo would publish: a `version` set, its own or inherited from the
  workspace Cargo uses for it, and `publish` absent, `true` or a list naming a registry, per
  `design@model@changelog-crates-are-listed-or-published`. Each holds a `CHANGELOG.md` in its
  directory, which its package holds as Cargo lists the package's files, whether it sets `include`
  or `exclude`, per `design@check@changelog-include-check`.
- **A crate's changelog** opens with the preamble the manifest determines, which a finding gives
  whole and `check --fix` does not write, per `design@check@category-order-in-preamble`; then
  `## Next release`, required and possibly empty; then one `## <version>` per released version with
  an entry in the crate, in descending order, a version being three numbers with no leading zero and
  no pre-release or build metadata, per `design@model@changelog-version-is-a-release-version`. An entry is
  `- <category>, <class>: <text>`, of a category declared and admitted for the crate, a class among
  patch, minor and major, its text continuing on the lines indented under it, or `- <text>` in a
  version `unclassed` lists, per `design@model@changelog-entry-categories`. A line of no grammar is
  a finding of the last phase, so a command that asks for a complete model answers over it.
- **Each released version follows the next lower one by its highest class**, as Cargo's semver
  reads the three numbers, per `design@check@changelog-bump-check`: under `0.y.z`, major and minor
  both bump `y`, and under `0.0.z` every class bumps `z`, a major release also admitting `1.0.0`,
  and `0.1.0` from `0.0.z`. Where the step is `z`, a higher `z` follows too, since a patch released without an
  entry has no section. Where every changelog crate sets
  `version.workspace = true`, the versions of every file are judged together, and a crate's file
  may skip a version. An `unclassed` version, and the oldest, are not judged.
- **With two changelog crates or more, the assembled file** at `assembled` is a generated file,
  outside the walk: each version, then each category, then each crate, then its entries, per
  `design@model@assembled-changelog-layout`. Its path is no other generated path, no path of the
  installer's namespace, and not a crate's own changelog, per
  `design@model@assembled-changelog-location`. `generate`, `generate --staged` and `check --fix` write
  it, and refuse, writing nothing, over a file at its path without the generated header, and while
  the file would omit what a changelog crate holds: a line of no grammar, an entry it has no place
  for, one with no tag in a version `unclassed` does not list or one whose category is not declared
  or not admitted for its crate, a line of a preamble that the preamble the manifest determines
  lacks, or a crate whose `CHANGELOG.md` or `Cargo.toml` cannot be read, per
  `design@model@assembled-changelog-written-only-if-nothing-is-lost`.
  With one changelog crate, nothing is assembled, per
  `design@model@assembled-changelog-from-two-crates`, and a file at the path that opens with the
  generated header is a finding, per `design@check@a-leftover-assembled-changelog-is-reported`.

`generate`, `generate --staged` over the staged tree, `check --fix`, `new-component` and a writing
command of an extension run the first three phases too, and
write no generated file while one of them holds anything; `init`, which writes where no project
exists yet, checks every destination before its first write instead, and generates only after those phases succeed.
`generate` and an extension's command refuse with exit 2. A stopped
`check --fix` prints the report and exits 1 without writing.

**`check --fix` applies the safe fixes `design@check@fix-scope` admits, then runs the check**, per
`design@check@check-fix-flag`. A repair can write exact generated output or remove unlisted files
from the directories the generator owns: .knowledge-architect/handbook/,
.claude/agents/knowledge-architect/ and .codex/agents/knowledge-architect/.
Keep notes, other working files and agents of your own outside them. Even
an untracked file there can disappear.
Inspect the report from `check` first. See `design@check@safe-fix-definition`.
A file differing by line endings alone is current.

- The order, per `design@check@fixes-after-a-full-check`: a manifest holding a refused declaration
  writes nothing; then the full check, whose stop at the first three phases writes nothing; then
  every refusal, the partial commit's mismatch below among them, before the first write; then the
  fixes the findings carry, the generated files; then the full check again,
  whose report and exit code are the run's. With nothing to fix, the output is a plain `check`'s.
- **A partial commit's mismatch is refused**, per `design@check@fix-refuses-to-spoil-a-partial-commit`. Where the
  index differs from HEAD, and a generated
  file `--fix` would write differs from the one the tree git's index would commit needs, `--fix`
  writes no generated file and names each such file, with the two repairs: `generate --staged`, then
  `check --staged`, to commit the staged changes; `generate`, to fix the working tree as a whole.
  Staged with a partial commit, the files `--fix` writes would make a commit whose tree fails. A
  file already current on disk is not written, so it is not refused, and after `generate` the run
  writes nothing and refuses nothing. The refusal comes before the first write, so it exits 2.
  Where no staged tree is there to commit, an unmerged index, a staged tree holding no manifest or
  one stopped in phases 1 to 3, `--fix` compares nothing and runs; any other failure to compute the staged side,
  such as an extension that cannot prepare over a snapshot, refuses the same way, naming it.
- **`--fix` with `--staged` is refused** while parsing, exit 2: `--fix` repairs the working tree.
  For the staged tree, run `generate --staged`, then `check --staged`.
- Stage intended changes, including deletions, after inspecting the result.
  The working-tree repair leaves the index alone.
- A write that fails exits 2 when nothing was written yet, and 1 after any write, as `generate` does.
- `--fix` belongs to `check` alone. `commits` judges history and takes no `--fix`, and the gates
  run `check` without it, so continuous integration judges the tree as committed.

## Registers

Every component carries `design`, `grounding` and `issue`. A missing
grounding directory represents an empty register. The registers `rejected` and
`tripwire` of version 0.12.0 have retired. The checker names a home that
is still there, so that someone reads it before deleting it, and reports
citations into it. Their entries define nothing.

The root holds the goals. Cite a goal as `goal@<id>` and the register as
`register@goal`. Principles and assumptions live in design subjects in
any component. Cite them as `principle@<id>` and `assumption@<id>` across
the project. Read the collections with `klarch show principles` and
`klarch show assumptions`.

Subjects and embedded declarations can rely on one another. This covers
design, grounding and any register you declare with the subject shape. Write a bullet such as ``- `relies-on` `principle@<id>``
at the point of use. An optional explanation follows on lines indented
two spaces. A bullet within an embedded declaration belongs to it.
Elsewhere it belongs to the subject. The checker reports malformed,
duplicate and self-directed claims and unresolved citations.

A working document is a directory of Markdown files. Give a heading an identifier
when another working document or another part of this one needs to cite it.
A project can declare additional registers in its
`knowledge-architect.toml`. The first two tables are from thaum, whose `rules` location carries
an `interpretation` register. They show every key. Prefer the subject shape described
below for a collection of explanations, since other arguments can then
declare that they rely on them:

```toml
[locations.rules]              # a directory carrying a subset of the registers
path = "docs/rules"
description = "Interpret rules and track outstanding questions"
registers = ["issue", "interpretation"]

[registers.interpretation]
scope = "opt-in"               # `component` (every component carries it) or `opt-in` (those naming it)
shape = "file"                 # file, heading or subject
dir = "interpretations"        # the basename of the home; defaults to the register's name
sections = ["Rules", "Reading", "Consequences"]

[registers.interpretation.metadata.status]
values = ["settled", "interpretation", "ambiguous", "cr-gap"]

[registers.note]
scope = "opt-in"
shape = "heading"              # still read, and to be retired for explanations
dir = "decisions"
level = 2                      # a heading register only: the heading level its entries sit at
```

Use a **subject register** for a collection of explanations. For
example, a game team can describe the intended player experience
independently of the components that implement it.

```toml
[locations.gdd]
path = "game-design"
description = "Describe the game and intended player experience"
registers = ["game-design"]

[registers.game-design]
scope = "opt-in"
shape = "subject"
dir = "."

[registers.game-design.discovery]
question = "What experience should the player have?"
name = "Game design"
revisit = "When changing a game system or its intended feel."
```

The generated introduction lists custom registers by component
attachment or named location. The optional discovery table gives
readers a question leading to all the attached homes. Supply a question and a name. Omit
`revisit` if there is no useful general occasion to suggest.

Start game-design/README.md with a title. Introduce the game, then
list its areas in reading order. For example, the following bullet
points to movement.md or, after subdivision, movement/README.md.

```markdown
- `game-design-area@gdd@movement` covers movement and controls.
```

A leaf file has a title and level-two subjects. Each subject needs
an identifier unique within the register at this location and at
least one internal heading.

```markdown
# Movement

## Changing direction at speed `subject:player-momentum`

### Give the player time to anticipate a turn

At full speed the character slides before reversing direction.
```

End an internal heading with `tag:warning` to name something that could show
the explanation no longer holds. A design can declare that it relies on
`game-design@gdd@player-momentum`, and `klarch show` of that subject then
lists the design. Mark an implementation gap in the design, which is where
the software falls short.

Try `klarch show game-design@gdd@player-momentum`. Moving this subject
into movement/feel.md and listing that area in movement/README.md as
`game-design-area@gdd@movement/feel` leaves the subject citation intact.
Use material/ for supporting files.

A **heading register** keeps its entries as slugged headings, in `<dir>.md` or in `<dir>/` behind
a `README.md` that links every subdocument. It declares `level`, from 2 to 6: every heading at that
level in its home is an entry and carries a slug, per
`design@model@an-entry-is-a-heading-at-the-register-level`, and a slug at any other level defines
nothing, per `design@model@a-slug-elsewhere-defines-nothing`. Goals use level 3. A heading is a line that opens with `#` marks, at most
three spaces in, followed by a space or a tab and text. A setext heading, a heading after a list or
block-quote marker on its line, and a heading with no text are reported in any markdown document,
per `design@model@headings-open-with-hash-marks`.

A **subject register** has a directory with a README.md listing its
immediate areas in reading order. Each area is a file or a directory
with its own README.md listing child areas. Use full paths relative
to the register, without file extensions. Each path segment uses
lowercase ASCII letters and digits in hyphen-separated words.

For example, the design map lists storage with a bullet beginning
with `design-area@<component>@storage`. In storage/README.md list
the child with the following bullet.

```markdown
- `design-area@<component>@storage/commits` — Commit boundaries
```

In storage/commits.md write the subject.

```markdown
# Commit boundaries

## Recover after an interrupted write `subject:interrupted-write`

### What survives a restart

### One writer per store `assumption:single-writer`
```

Cite this subject as `design@<component>@interrupted-write`. Subject
identifiers are unique within the component's register. Design subjects
need internal headings. An internal heading takes one marker at most.
End a level-three heading with a `principle:` or `assumption:`
identifier, or end any internal heading with `tag:warning` or
`tag:implementation-gap`. To qualify a principle or an assumption,
give the qualification its own heading inside it.

**Upgrading an older design register**

1. Move an old storage file's commits group to storage/commits.md as
   above. Keep shared context in storage/README.md. Redirect citations
   of the old group to the new area.
2. Move the old level-three subject to level two and change its marker
   from the old double-hash form to `subject:interrupted-write`. Move the
   interior headings up one level too.
3. Place each shared principle or assumption under the subject explaining
   its reasons. Explain scope in prose. Reassess old reliance lists and
   mark actual dependencies on the appropriate subject or declaration.
4. Review the introductions and subdocuments of any former docs/principles/
   and docs/assumptions/ directories as well as single files. Preserve
   useful context and move authored originals aside. `klarch generate`
   owns docs/principles.md and docs/assumptions.md once marked. Run
   `klarch check` to find broken references.

A **file register** takes no `level`. It keeps one file per entry under `<dir>/`, beside an
optional `README.md` and an optional `register.toml` declaring the
group subdirectories. An entry opens with frontmatter carrying each declared metadata key, then a
level-one title, then the declared sections.

For an `issue`, give a `kind` and write an introduction immediately below the title.
The introduction can stand alone. Further sections are optional and freely named.
Version 0.12.0 began an issue with a Summary section. Move that text under the
title. Its kinds `todo`, `deferred` and `design` are gone.

An issue may end with a `## Supplement`,
which holds what a reader fixing the issue needs and a reader judging it against a piece of work
does not; the check reports a heading of level two or one after it, since `show
--without-supplement` gives the entry up to that heading alone.

**`dir = "."` puts a register's home at its carrier's own directory**, for an `opt-in` register
only: the location carrying it carries no other register, since every other home would sit inside
that one, per `design@model@register-in-a-location-s-own-directory`.

**`components = [...]` attaches an `opt-in` register to the Components it names**, the root's name
included, each keeping its home at `<component>/docs/<dir>/`, per
`design@model@a-component-carries-what-a-project-attaches`. The game design above could sit at
`<root>/docs/game-design/` with no location: `dir = "game-design"` and
`components = ["<root>"]`, the root being named by `[project] name`, in place of the location and
`dir = "."`, each subject then cited `game-design@<root>@player-momentum`. A name that is no Component is a finding, and so is a home at the
Component's `docs/` itself, at the root's docs/work/, or at the directory of another register
the Component carries.

`[registers.issue]` accepts only `kinds`. Design, grounding, goal,
principle and assumption have no configurable fields. Declaring a
table for `work` is an error. The
arguments are `design@model@registers-are-declared` and
`design@check@a-file-register-is-a-directory-of-entries`.

## Working documents

Working documents live in docs/work/, at the root of the project. Create a
directory for each undertaking, with a README.md and a level-one title. Its
name is the identifier, of at least two lowercase words separated by hyphens.
It may be the name of a component too. An introduction in docs/work/README.md is
optional. Organise further Markdown documents as the work requires. The tools
do not ask whether a document is a plan, a survey or an assessment.

Use `work@<id>` to refer to one working document and `register@work` for the
list. Any heading in its files can end in a backticked double-hash slug, unique
across the document. From docs/work/, cite that heading as `work@<id>@<slug>`.
Elsewhere cite the whole document, since it leaves when the work ends.

Put supporting files in the material/ directory of the document. A relative link
into material still has to resolve. Its contents contribute no definitions
or references to the project. This lets a working document retain an old survey or
an earlier version of itself without treating it as current guidance.

The version 0.12.0 kept these documents in docs/plans/. `check` reports that
directory and the old citations, and names the new ones. If docs/plans/ has another
purpose in your project, declare a location there or list it in `[walk] skip-dirs`.

**A path that the work will create is cited `planned@<anchor>@<path>`**, from a document of
docs/work/ only. Its anchor and path follow the rules of a `path` reference, and the target
must not exist: once it does, the finding asks for `path@<anchor>@<path>`, which the change that
creates the file writes. `*` and `elsewhere` are refused for it, and a register named `planned` is
refused like one named `path`.

**A register's home is cited `register@<anchor>@<register>`**, as `register@check@design` or
`register@*@issue`, and names the home in whichever shape the tree holds, so a home that outgrows
one file breaks no reference. The anchor is a component or a declared location, or `*`
for a component-scoped register. The registers of the whole project take none, as in
`register@goal` and `register@work`.

## Commit messages

**A commit message is a document under the regime.** It is parsed as one markdown document —
subject line, blank line, body — and every rule runs over it: every
`` `<kind>@<anchor>@<id>` `` reference resolves, and each registered extension judges it against
its commit's tree. The argument is
`design@check@a-commit-message-is-a-document`.

```sh
cargo klarch commits                     # the commit just made, HEAD alone
cargo klarch commits origin/main..HEAD   # the branch's own commits
```

`commits` reads everything from each commit's own tree through git objects — the manifest, the
documents, the generated files, every file an extension reads — so a message is judged against the tree it
was written against, byte for byte and cleaned of nothing, per
`design@check@a-commit-message-is-a-document`. **The files of the newest commit get the checks of `check`,
except the comparison with the current edition of the handbook, and those of earlier commits get none**, per `design@check@only-the-newest-files-are-judged`. So a branch can bring its code first and
the design that explains it later. A file that belongs to one machine is reported in any commit, since every clone receives
it. The summary block counts the commits, how many passed and how many failed, and names the one whose files were judged. If the record of the newest commit cannot be
read, no message is judged, and the block says so. A range with several ends has no newest commit and is refused, as `main...HEAD` with three dots once main has moved.

Reviewers judge changes to evidence in a plan's material/ directory.
See `design@check@a-frozen-file-is-guarded-by-the-review`.


```
commits in origin/main..HEAD: 2 commits, 1 passed, 1 failed
  <sha> passed
  <sha> failed: its tree fails 1 finding(s); its message carries 2 finding(s)
```

The checker built from the working tree judges the whole range.
A message's references resolve against its
commit's tree, **its first parent's or that of the newest commit judged**. So a commit that closes an issue can name it, and a commit of code can
name a design that a later one brings. A tree whose manifest is missing or refused serves for none of these, per
`design@check@a-message-may-cite-what-its-commit-removes-or-a-later-one-adds`. An extension judges a message against the files of its commit, or the newest ones if those could not be read in full. Whenever something that was not read could show that
the message is right after all, the line of the commit names the tree and the reason. No hook judges a message before the
commit exists: `commits` with no range, which judges HEAD alone, is run after each commit, and a
finding in the newest commit is repaired by an amend, per
`design@check@one-command-judges-messages-after-the-commit`. `commits HEAD`, one revision, is
every ancestor of HEAD, as git reads it.

**No message or document may cite a commit of its own branch by SHA.** `commits` reports every run of 7 to 64 lowercase hex digits
that prefixes the SHA of a commit of the branch, `<base>..<tip>`, `<tip>` the newest commit judged, whatever range it judges, in a message or in a document of the newest commit: a rebase gives those
commits new SHAs, and the citation would then name nothing. Name such a commit by its subject. A
SHA already on the main branch may be cited. The base is `[project] base` of the
newest commit's manifest, which `--base <rev>` overrides:

```toml
[project]
base = "origin/main"   # the revision the branches merge into, named alike in every clone
```

Without a base, `commits` cannot tell which commits belong to the branch. The same holds for a declared base
that names no commit in this clone or shares no history with the tip, and for a shallow clone that may lack commits of the branch. It then judges
the rest, says why this was not checked and what to do, and a pass ends with what was left out:

```
PASSED: no findings in the form and citations of the messages and of the newest commit's files. Not checked: SHAs of the branch's own commits
```

The same with a base given by `--base` refuses the run, exit 2. The gate `commits` of the gates library passes one, so it refuses too. A declared base that is empty, opens with
`-` or holds whitespace is a finding of the manifest. Where the cited commit is already on the main branch, the base is stale: fetch it.
The argument is `design@check@branch-shas-are-refused`.

**A message that names a commit which was amended or rebased away is a finding, if this clone still has that commit.** No branch or tag holds it
then, and other clones never receive it. Name by its subject the commit that replaced it. This is a help and no guarantee: a fresh clone, a shallow
one, or one where Git has deleted the commit passes the same message, and documents are not searched. If you had pushed the commit before you amended it, the message passes
until you push again, since the remote-tracking branch still holds the old one. See `design@check@lost-commits-in-messages`.

`check` reads no range of history, and `commits` judges the range it is given, or HEAD alone, per
`design@check@check-reads-no-range-of-history`. The recommended Rust gates include
`commits origin/main..HEAD --base origin/main`.

**The range need not end at the checkout.** Any range `git rev-list` resolves is judged if it has one newest commit, and where HEAD sits changes nothing. The uses a range serves:

| use | range |
| --- | --- |
| the commit just made, before it is amended or built on | none: HEAD alone |
| a branch's own commits, before review and merge | `<base>..HEAD` |
| CI over a pull request, which checks out the branch's head | `<base>..HEAD` |
| a pre-push hook: git gives it, per pushed ref, the local and the remote sha, and with `git push origin other-branch` the local sha is not HEAD | `<remote sha>..<local sha>` |
| a branch that is not checked out, reviewed locally | `<base>..<branch>` |
| the messages of old history | `<first>^..<last>` |

`<base>` is the branch the work merges into, as the remote holds it.

Two things are still read from the working tree, whatever the range: the binary that judges, per
`design@check@only-the-newest-files-are-judged`, and git's ignore rules, which `git check-ignore` answers for the files on disk only, per
`design@check@a-commit-message-is-a-document`.

## What to respect

**Nothing about a project is compiled into the tool.** Every list a check reads comes from the
project's `knowledge-architect.toml`, or, for the changelog crates, from the `Cargo.toml` of each
Component it declares; the manifest is both the manifest and the marker that makes a
directory a project root. So one binary checks any project, a copy of a mock project included, with no special case. A path that should not be checked says so
there, in one place, with a reason beside it. What is compiled in describes the tool, not a tree:
the directory of each Component a binary's libraries belong to, so that the string literals of
the tool's own source are read as data. The decision is
`design@model@nothing-of-a-project-is-compiled-in`.

Read `register@check@design` before changing how it works.
