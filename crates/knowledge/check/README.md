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
projects. See `design@knowledge-architect@development-scope` for the
conditions of the development workflow.

**It needs `git` 2.38 or newer on the path, and a project inside a git worktree.** What the tool reads is what
`git ls-files` reports from the project root, so every pattern git honours decides the walk,
nested `.gitignore` files included, and a file git tracks is read whatever the ignore rules say.
A file whose name holds a line break, or a name Windows cannot create, is read by nothing and
reported once with the reason, any line break escaped: name it in `[walk] skip-files` or in an
ignore rule to keep it.
Neither failure is silent: no binary and no worktree are both exit 2 naming the reason, never an
empty walk. `commits` reads a commit's tree through `cat-file --batch -z`, which is where the
version floor comes from. `check --staged` reads the tree git's index would commit the same way:
HEAD's tree with the staged changes, a file added with `git add -N` left out, as `git commit`
leaves it out. The decisions are `design@model@git-supplies-the-walk`,
`design@git@failed-git-is-an-error`, `design@git@git-floor-for-commit-trees` and
`design@check@staged-tree-source`.
Git is asked about the repository the project's directory lies in, whatever `GIT_DIR`,
`GIT_WORK_TREE` or a variable like them names in the environment, and through the index
`GIT_INDEX_FILE` names where it is set. So `check --staged` runs as a pre-commit hook and judges
the tree the commit records, `git commit -a` included, per
`design@git@repository-variables-dropped` and `design@git@index-file-variable-kept`.

## `check`

**A run prints the summary first, its findings under it, and its verdict on the last line** —
`PASSED: no findings`, `FAILED: 1 finding above`, or `FAILED: n findings above`. The verdict is
derived from the finding list rather than tracked beside it, so it cannot disagree with the exit
code. **The verdict is the last line**, a printed form
`design@knowledge-architect@printed-output-internal-unless-named` names; the summary lines and the
finding lines are internal. The summary block prints on a failing run as well as a passing one, so
a reader taking the tail of the output has to reach the verdict rather than the counts. When a finding sits in a
file git does not track, one note naming each such file follows the findings, above the verdict:
the walk reads untracked files, and a scratch file left in the tree fails the run like any other.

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
declares `[changelog]`, `changelog`, each a module under
`path@check@src/check/`, then each registered extension's, per
`design@check@an-extension-plugs-in-through-phased-hooks`. `agents` checks the managed introduction in
AGENTS.md, project additions, private paths and their ignore rules. Historical commits
before adoption use their own installed definitions for resolution. `references` judges
every `` `<kind>@<anchor>@<id>` `` reference against the entity table — a register kind against the
entries its home defines, the `path` kind against the tree, the `planned` kind against its absence
from the tree, the `register` kind against the anchors that carry the register — and reports the unanchored path shape
where its first segment names something of this project, and a defined id written outside its reference form: a reference-shaped token outside backticks, per
`design@check@reference-shape-outside-span`, an id written in backticks alone, per
`design@check@backticked-bare-id`, and an id written as a plain word, per
`design@check@plain-word-lint`. An id several entries define gets one finding listing each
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
  cite a path under the anchor `*`, `plans` or
  `elsewhere`, a register's home under `*` or `plans`, the goals home, `register@goal`, the
  principles home, `register@principle`, and the assumptions home, `register@assumption`; a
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
register's optional introduction, reserved paths, groups and entry shapes, and a directory home's links. A check the tree
gives no input to is printed as not run rather than counted. There is no way to select a subset:
the checks cross the phases, and a run over a passing tree costs under a second. The argument is
`design@check@no-check-selected`.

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
  and `0.1.0` from `0.0.z`. Where every changelog crate sets
  `version.workspace = true`, the versions of every file are judged together, and a crate's file
  may skip a version. An `unclassed` version, and the oldest, are not judged.
- **With two changelog crates or more, the assembled file** at `assembled` is a generated file,
  outside the walk: each version, then each category, then each crate, then its entries, per
  `design@model@assembled-changelog-layout`. Its path is no other generated path, no path of the
  installer's namespace, and not a crate's own changelog, per
  `design@model@assembled-path-taken-by-no-other-file`. `generate`, `generate --staged` and `check --fix` write
  it, and refuse, writing nothing, over a file at its path without the generated header, and while
  the file would omit what a changelog crate holds: a line of no grammar, an entry it has no place
  for, one with no tag in a version `unclassed` does not list or one whose category is not declared
  or not admitted for its crate, a line of a preamble that the preamble the manifest determines
  lacks, or a crate whose `CHANGELOG.md` or `Cargo.toml` cannot be read, per
  `design@model@assembled-file-not-overwritten`.
  With one changelog crate, nothing is assembled, per
  `design@model@assembled-changelog-from-two-crates`, and a file at the path that opens with the
  generated header is a finding, per `design@check@generated-header-at-an-unassembled-path`.

`generate`, `generate --staged` over the staged tree, `check --fix`, `new-component` and a writing
command of an extension run the first three phases too, and
write no generated file while one of them holds anything; `init`, which writes where no project
exists yet, checks every destination before its first write instead, and writes the indexes only
once the three phases find nothing. `generate` and an extension's command refuse
with exit 2; `check --fix` prints the stopped report and exits 1, with nothing written: an index generated over an incomplete model lists rows nobody asked for.

**`check --fix` applies the safe fixes `design@check@fix-scope` admits, then runs the check**, per
`design@check@check-fix-flag`. A fix is safe, per `design@check@safe-fix-definition`, when its
bytes are determined by the tree and the pinned version, and it writes only a generated file. A file differing by line
endings alone is current. The report lists each write. Use setup for the project entry.
Review other findings before changing any project input.

- The order, per `design@check@fixes-after-a-full-check`: a manifest holding a refused declaration
  writes nothing; then the full check, whose stop at the first three phases writes nothing; then
  every refusal, the partial commit's mismatch below among them, before the first write; then the
  fixes the findings carry, the generated files; then the full check again,
  whose report and exit code are the run's. With nothing to fix, the output is a plain `check`'s.
- **A partial commit's mismatch is refused**, per `design@check@fix-refusal-mixed-state`. Where the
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
- **An upgrade that removes a shipped file leaves its deletion to stage.** The install deletes the
  file, git still lists it, and the last phase reports the deletion as not staged, after the
  generated files are written. Stage it with `git add`: no fix touches git.
- A write that fails exits 2 when nothing was written yet, and 1 after any write, as `generate` does.
- `--fix` belongs to `check` alone. `commits` judges history and takes no `--fix`, and the gates
  run `check` without it, so continuous integration judges the tree as committed.

## Registers

Every component carries `design`, `grounding` and `issue`. A missing
grounding directory represents an empty register. During an upgrade set
`legacy-records = true` in `[project]` to keep existing `rejected` and
`tripwire` homes readable while moving arguments into the decisions they inform.
Each home can disappear independently. Update its callers and remove obsolete
location opt-ins before removing the flag. The flag also accepts old instruction
pointers for migration. They supply no active guidance or checked dependency.
The checker reads this setting from the tree being checked, including the Git index.

`goal`, `principle` and `assumption` are the root's alone: a
goals, a principles or an assumptions home in any other Component, and a location that declares any
of these registers, is refused. A goal is cited `goal@<id>`, its home `register@goal`, a principle
`principle@<id>`, its home `register@principle`, and an assumption `assumption@<id>`, its home
`register@assumption`, with no anchor. The principles home, docs/principles.md or a docs/principles/
directory, holds defeasible guidance for design decisions on its subject. The assumptions home,
docs/assumptions.md or a docs/assumptions/ directory, holds the operating premises shared by
several decisions. Each principle and each assumption is a level-three heading whose body carries
one `**Applies to:**` bullet list, one or more Component names in backticks, or `*` in backticks
alone, for every Component. The `lists` check reports a principle or an assumption with no such
list, a second list, a list with no item, an item that is not one Component's name or `*` in
backticks, and `*` beside another item. The label `**Constrains:**` is retired. The `lists` check
reports it, or a near spelling of it, wherever it stands, with the repair of replacing it by
`**Applies to:**` alone on its line and keeping its items. A design head, a principle or an
assumption may end with a `**Relies on:**` bullet list, the label alone on its line, naming the
design heads, principles and assumptions it stands on. The list alone can supply the citation.
The `lists` check reports an item that is not one reference to a design head, a
principle or an assumption, an item naming the entry itself or named
a second time, a list with no item, a list that is not the entry's last block, and a list on an
entry of any other register. It reports an `**Applies to:**` list on an entry of any register but
`principle` and `assumption`. For both labels, it also reports a list outside every entry, and a
line a reader takes for the label that is none, such as `**Relies on**:`, a label in a block quote or
a label with text after it on its line. A label followed on its line by an HTML comment alone is the
label. During migration, `rejected` holds the designs a Component did not keep,
per `design@check@rejected-register`, each cited by the design entries whose argument covers it, and an entry that no design entry, no
principle and no assumption cites is a finding, per `design@check@orphan-rejected-entry`. `spec` and `milestone` are the plan documents, and `thread`,
`argument`, `criterion` and `acceptance` their items, described under "Plan documents" below. A project declares further ones in its
`knowledge-architect.toml`. The first two tables are from thaum, whose `rules` location carries
an `interpretation` register:

```toml
[locations.rules]              # a directory carrying a subset of the registers
path = "docs/rules"
description = "Interpret rules and track outstanding questions"
registers = ["issue", "interpretation"]

[registers.interpretation]
scope = "opt-in"               # `component` (every component carries it) or `opt-in` (those naming it)
shape = "file"                 # file, heading, subject or directory
dir = "interpretations"        # the basename of the home; defaults to the register's name
sections = ["Rules", "Reading", "Consequences"]

[registers.interpretation.metadata.status]
values = ["settled", "interpretation", "ambiguous", "cr-gap"]

[registers.note]
scope = "opt-in"
shape = "heading"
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
```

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

Try `klarch show game-design@gdd@player-momentum`. Moving this subject
into movement/feel.md and listing that area in movement/README.md as
`game-design-area@gdd@movement/feel` leaves the subject citation intact.
Use material/ for supporting files.

A **heading register** keeps its entries as slugged headings, in `<dir>.md` or in `<dir>/` behind
a `README.md` that links every subdocument. It declares `level`, from 2 to 6: every heading at that
level in its home is an entry and carries a slug, per
`design@model@an-entry-is-a-heading-at-the-register-level`, and a slug at any other level defines
nothing, per `design@model@a-slug-elsewhere-defines-nothing`. The built-in levels are 3 for
`design`, `goal`, `principle` and `assumption`. During migration `rejected` uses level 3 and `tripwire` level 2. A heading is a line that opens with `#` marks, at most
three spaces in, followed by a space or a tab and text. A setext heading, a heading after a list or
block-quote marker on its line, and a heading with no text are reported in any markdown document,
per `design@model@headings-open-with-hash-marks`.

The **design register** requires a directory in strict mode. Its
`README.md` lists the areas in reading order with typed references.
Begin one bullet per local area with its citation. Use a dash, plus
or asterisk followed by whitespace. A mention later in a sentence or
a fenced example leaves the order alone. The first navigation row or
level-two heading ends the introduction.
For example, a component can list its storage area and
write the following group within it.

```markdown
- `design-area@<component>@storage` — Storage and recovery
```

```markdown
# Storage and recovery

## Commit boundaries `group:commits`

### Recover after an interrupted write `##interrupted-write`

#### What survives a restart
```

Cite these with the corresponding component and name.

```markdown
`design-group@<component>@commits`
`design@<component>@interrupted-write`
```

Area names come from
the relative path without the extension. Each path segment and group
identifier uses lowercase ASCII letters and digits in hyphen-separated
words. Area and group names share a namespace within the component.
Groups are optional. Each subject needs an internal heading at level
four through six. Append `tag:warning` or `tag:alternative` in separate
code spans to mark relevant subsections. Reserve these markers for
the ends of headings inside subjects and group markers for the ends
of level-two area headings. Give each area at most one opening title.

With `legacy-records = true` a project can convert existing files with
`klarch migration design`, then `klarch migration design --apply`, and
use `klarch migration` to locate the remaining editorial work.

A **file register** takes no `level`. It keeps one file per entry under `<dir>/`, beside an
optional `README.md` and an optional `register.toml` declaring the
group subdirectories. An entry opens with frontmatter carrying each declared metadata key, then a
level-one title, then the declared sections.

For an `issue`, give a `kind` and write an introduction immediately below the title.
The introduction can stand alone. Further sections are optional and freely named.
During migration `legacy-records = true` also accepts the old Summary and Details
format with its required subsections, and original kinds. The old defaults
`todo`, `deferred` and `design` are available only for old bodies. Explicit kind lists still replace the defaults.

An issue may end with a `## Supplement`,
which holds what a reader fixing the issue needs and a reader judging it against a piece of work
does not; the check reports a heading of level two or one after it, since `show
--without-supplement` and the record search give the entry up to that heading alone.

A **directory register** keeps one directory per entry under `<dir>/`, beside an optional
`README.md`. Each entry directory holds a `README.md`, the entry's
document, which owes a level-one title, beside the files of what it carries, and holds no
subdirectory and no `register.toml`. Each entry is an anchor named by its basename, cited as a
whole `<register>@<parent>@<id>`, the parent being the anchor that carries the home, and it carries
the one register `carries` names, an `opt-in` heading or file register, with its home at the
entry's own directory: a carried heading register's README is the entry's README, which links
every file and defines no slug. A `register` or a `path` reference to an entry's directory or to
its README is a finding naming the entry's reference. Choose at least two lowercase words joined by hyphens for the entry
name. Avoid kinds, component and location names, reserved words and
names already taken by plans or earlier entries. Plans are considered
first, then declared directory registers by name and their entries by path. The argument is `design@model@declarable-directory-register`.

**`dir = "."` puts a register's home at its carrier's own directory**, for an `opt-in` register
only: the location carrying it carries no other register, since every other home would sit inside
that one, per `design@model@home-at-the-carrier-path`.

**`components = [...]` attaches an `opt-in` register to the Components it names**, the root's name
included, each keeping its home at `<component>/docs/<dir>/`, per
`design@model@a-component-carries-what-a-project-attaches`. The game design above could sit at
`<root>/docs/game-design/` with no location: `dir = "game-design"` and
`components = ["<root>"]`, the root being named by `[project] name`, in place of the location and
`dir = "."`, each subject then cited `game-design@<root>@player-momentum`. A name that is no Component is a finding, and so is a home at the
Component's `docs/` itself, at the root's plans directory, or at the directory of another register
the Component carries.

`[registers.issue]` accepts `kinds` and nothing else; the design, goal, principle, assumption,
tripwire and rejected registers accept nothing, `level`, `carries` and `components`
included, and a table for a plan register or an
item register is refused whole. The
arguments are `design@model@registers-are-declared` and
`design@check@a-file-register-is-a-directory-of-entries`.

## Plan documents

The anchor `plans` lives at docs/plans. Create a directory for each plan. The plans introduction is optional. Give each plan a unique identifier
and a README with a level-one title. Organize further Markdown documents
as the work requires.

Use `plan@plans@<id>` to refer to the whole plan. Any heading in its authored
documents can end in a backticked double-hash slug. The slug identifies
one item across the entire plan. From a plan document use
`item@<plan>@<slug>` to refer to it.

Put supporting files in the plan's material/ directory. A relative link
into material still has to resolve. Its contents contribute no definitions
or references to the project. This lets a plan retain an old survey or
an earlier version of the plan without treating it as current guidance.

**A path a plan's work will create is cited `planned@<anchor>@<path>`**, from a document of the
plans directory only. Its anchor and path follow the rules of a `path` reference, and the target
must not exist: once it does, the finding asks for `path@<anchor>@<path>`, which the change that
creates the file writes. `*` and `elsewhere` are refused for it, and a register named `planned` is
refused like one named `path`.

**A register's home is cited `register@<anchor>@<register>`**, as `register@check@design` or
`register@*@issue`, and names the home in whichever shape the tree holds, so a home that outgrows
one file breaks no reference. The anchor is a component, a declared location or `plans`, or `*`
for a component-scoped register. A `path` reference to a home, a heading register's file, its
directory or that directory's `README.md`, a file register's directory, or a directory register's
directory, is a finding whose repair names this form; a `path` reference to an entry's directory or
its `README.md` names the entry's own reference. A register named `register` is refused like one named `path`.

Choose a plan identifier of at least two lowercase words separated by
hyphens. Check for collisions with other anchors and register names.
The checker reports duplicate items across files within the same plan.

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
`design@check@message-judged-byte-for-byte`. **A commit whose tree does not load or carries findings
fails the run**, the range's last commit included, with its tree's findings named by the commit and
the file, and its message is still judged where its tree reached the last phase, per
`design@check@every-commit-judged-by-the-tip-checker`. The summary block counts the commits, how many passed and how many failed, and a commit
fails on any finding of its tree, of its message or of a citation by SHA. A change of a frozen file
under a milestone's harvested/ is none: the review before a merge judges it, per
`design@check@a-frozen-file-is-guarded-by-the-review`:

```
commits in origin/main..HEAD: 2 commits, 1 passed, 1 failed
  <sha> passed
  <sha> failed: its tree fails 1 finding(s); its message carries 2 finding(s)
```

A generated file that two or more commits of the range fail on gets one more line in the block,
naming the file and the repair that reaches each of them, since `generate` at the tip rewrites the
last commit's file alone:

```
  CHANGELOG.md: 3 commits fail on this generated file; regenerate it at each of them and fold each regeneration into its commit
```

The checker that judges every commit is the one built from the working tree, so a branch
that makes it stricter puts that change in its first commit or is squashed before review, per
`design@check@every-commit-judged-by-the-tip-checker`. A message's references resolve against its
commit's tree **or its first parent's**, which is what lets a commit that closes an issue name it; a
parent whose manifest fails phase 1 is not read, and serves as no parent, per
`design@check@message-references-resolve-in-either-tree`. No hook judges a message before the
commit exists: `commits` with no range, which judges HEAD alone, is run after each commit, and a
finding in the newest commit is repaired by an amend, per
`design@check@one-command-judges-messages-after-the-commit`. `commits HEAD`, one revision, is
every ancestor of HEAD, as git reads it.

**A project whose merges rewrite SHAs refuses citations of its branch's own commits.** Under
`[commits] refuse-branch-shas = true`, `commits` reports every run of 7 to 64 lowercase hex digits
that prefixes the SHA of a commit of the branch, `merge-base(<base>, <tip>)..<tip>`, `<tip>` the
newest commit judged, whatever range it judges, in a message or in a document of a judged commit's tree: a rebase merge gives those
commits new SHAs, and the citation would then name nothing. Name such a commit by its subject. A
SHA already on the main branch may be cited. The option is off when absent, and is read from each
commit's own manifest, with the base, `[project] base`, which `--base <rev>` overrides:

```toml
[project]
base = "origin/main"   # the revision the branches merge into, named alike in every clone

[commits]
refuse-branch-shas = true
```

The option with no base is a finding of the manifest, and so is a base that is empty, opens with
`-` or holds whitespace; `--base` overrides a declared base and stands in for no absent one. A base
that names no commit, or that shares no history with the tip, as a shallow clone whose boundary lies above the branch's start gives, refuses
the run, exit 2. Where the cited commit is already on the main branch, the base is stale: fetch it.
The argument is `design@check@branch-shas-are-refused`.

`check` reads no range of history, and `commits` judges the range it is given, or HEAD alone, per
`design@check@check-reads-no-range-of-history`. `cargo x gates` runs
`commits origin/main..HEAD` as a gate.

**The range need not end at the checkout.** Any range `git rev-list` resolves is judged, commit by
commit, and where HEAD sits changes nothing. The uses a range serves:

| use | range |
| --- | --- |
| the commit just made, before it is amended or built on | none: HEAD alone |
| a branch's own commits, before review and merge | `<base>..HEAD` |
| CI over a pull request, which checks out the branch's head | `<base>..HEAD` |
| a pre-push hook: git gives it, per pushed ref, the local and the remote sha, and with `git push origin other-branch` the local sha is not HEAD | `<remote sha>..<local sha>` |
| a branch that is not checked out, reviewed locally | `<base>..<branch>` |
| an audit of old history, such as the commits made before a manifest migration | `<first>^..<last>` |

`<base>` is the branch the work merges into, as the remote holds it.

Two things are still read from the working tree, whatever the range: the binary that judges, per
`design@check@every-commit-judged-by-the-tip-checker`, and git's ignore rules, which `git check-ignore` answers for the files on disk only, per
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
