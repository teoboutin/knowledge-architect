# Model design: Registers and their homes

## Registers and their homes `group:registers-and-their-homes`

### What can a reader trust about an area hierarchy? `##establish-subject-structure`

Suppose a contributor adds a document and forgets to mention it
in the parent map. Traversing the map alone would hide the document.
Reading the files alphabetically could present a specialised case
before the explanation it uses.

#### Discover files first and take reading order from maps

The subject reader in `path@model@src/subjects/read.rs` collects files
by register-relative path. It checks each map against the immediate
children it found. It visits an unlisted child too, so a missing
navigation line cannot hide a duplicate subject identifier. A parent
map and its children can replace a leaf at the same path. Seeing both
at once leaves that area's identity ambiguous.

A successful read gives callers one hierarchy. Each area contains
either subareas or subjects. Specialise the type of the internal
headings so a caller examining grounding can find applicability
conditions without having to interpret design declarations.
Keep the original explanation alongside those landmarks.

An intended heading can fail to open a Markdown section. For example,
omitting the space after the hashes leaves the text inside the previous
subject, so an inventory can appear complete even with a missing
explanation. Report a trailing declaration on a hash-prefixed line
that opens no section. Leave examples in code blocks and ordinary
mentions of the marker in prose available to authors.

#### What this establishes

A malformed register can still supply locations and reasons for repair.
Withhold the hierarchy if its structure fails validation. Another
register can remain usable. A reference to a missing premise requires
resolution across registers. Readers may need the explanation itself
to repair the reference. Keep that question separate from establishing
local structure and from judging the argument on its merits.

#### Which explanation makes a claim about a premise?

A contributor can cite a trial in an assumption inside a design subject.
If we assign every claim to the subject, someone reading just the
assumption will miss the reason to check that trial. If we use the
closest heading, a heading such as “Measurements” can take the claim
despite having no identity readers can follow.

In the recursive reader, record the extent of each subject and each
declaration within it. Attribute a `relies-on` bullet to the innermost
identity enclosing its line. A new sibling heading can end an embedded
declaration and return ownership to the subject. Reject a repeated
premise from the same source but allow the two identities to rely on
the same finding separately. See `design@knowledge@direct-reliance`.

For a grounding subject the whole account makes the claim. An
applicability heading draws attention to a condition without giving
that condition a separate identity. Keep the claim visible when the
target is missing. Resolving it requires other registers and can
fail even though the source is readable.

#### What happens halfway through splitting an area?

If a contributor copies a leaf into a child document before removing
the original, choosing either layout can conceal duplicate subjects.
Inspect both and retain all recognised definition sites separately
from the validated hierarchy. This lets a diagnostic identify the
competing sources even when consultation must wait for repair.

Key subjects and areas by their owning anchor. A principle declared
inside a component belongs to the project. Index it under the root
so the same name used in another component can be recognised as a
collision when the project combines the registers.

#### What establishes that a register exists?

The files of a subject register can all be supporting material.
The scanned documents alone would then make a populated register
look absent and excuse a missing map. Use the same listing that
establishes anchors in the working tree or a Git revision. Retain
the files for path lookup even when excluding their contents from
the scan. Limit that exclusion to material belonging to the anchor
so a nested component can still be checked in its own right.

#### What can wait for an editorial visit?

A missing internal heading makes the outline less useful. It leaves
the identity, text and boundaries of a design subject intact. Many
short explanations need reconsideration alongside related subjects.
Forcing a heading during a layout change can encourage repeating the
title just to pass the check.

The recursive reader collects those sites even if another problem
prevents consultation. The selected manifest's `legacy-records` flag
lets design defer that repair. The reader still requires the same
map, subject identities and section boundaries. Grounding needs
editorial work to identify its subjects in the first place, and a
project choosing the custom subject shape starts with that convention.
Both require internal headings immediately.

### A tree opts into old record forms independently of its instruction layout `##record-migration-window`

A project may replace its harness setup before revisiting hundreds of old arguments.
The manifest of the tree under inspection selects temporary compatibility through
`[project] legacy-records = true`. Inferring it from a binary version, an installed
handbook or the checkout would let one revision change how another is checked.

Disabling the flag here leaves the released checker available to adopters
still migrating. Revisit retirement after both this project and Thaum
have upgraded. See `issue@model@retiring-legacy-records`.

- Read earlier design homes while the project converts its navigation
  and writes useful headings for existing subjects. See
  `design@check@design-layout-migration`.
- Keep old rejected alternatives and tripwires addressable where their homes still
  exist, including explicit locations. Discover each from the observed paths so a
  component can retire its last entry without leaving an empty home behind.
- Reserve the retired kind names in strict mode. Otherwise an old reference could
  silently disappear from checks or resolve to an unrelated project declaration.
- Recognize old instruction pointers separately from live entities in a
  project with shared instructions. Their text identifies migration work. It establishes no dependency on
  instructions that are no longer installed. Historical installed suites still have
  their own definitions.

### Which registers exist beyond the built-in ones is the manifest's `##registers-are-declared`

`[registers.<name>]` declares a register's `scope`, `shape`, `dir`, `level`, `sections`,
`metadata.<key>.values`, for a Directory register `carries`, per
`design@model@declarable-directory-register`, for an `opt-in` register the `components` that
carry it, per `design@model@a-component-carries-what-a-project-attaches`.
`[locations.<name>]` declares a directory and the registers it carries.
The built-in registers include `design`, `grounding` and `issue` for every component, `goal`, carried by the project's root alone, per
`design@model@goal-register-carried-by-the-root-alone`; `principle`, carried by the root alone too,
per `design@model@design-principles`; `assumption`, the root's alone as well, per
`design@model@assumption-register`; and `plan` and `item`, carried by the plans
directory and each plan respectively, per `design@model@plan-register`. A
declaration for a built-in register accepts `kinds` on `issue` and nothing else, because the
storage of the first three is what the word component means, and the goals, principles and
assumptions homes are what the root holds for the whole project. A table for a plan register or an
item register is refused whole, and so is any of their names in a location's `registers` list, as
are `goal`, `principle` and `assumption` there, and a
component register whose home at the root would be the plans directory: the plans layout is the
tool's, and a declaration that changes it changes nothing a project can rely on. A declared
register named `path`, `planned`, `register` or a harness kind is refused too: a reference whose
kind segment is that word never reaches the register. Setting `scope`, `shape`, `dir`, `level`,
`sections`, `metadata`, `carries` or `components` on a built-in is a finding,
and the compiled value stands.

**Declarations go in the manifest because its header promises that what is checked is said in one
place.** Its bulk is comments, which is what a declaration owes a reader.

### The register `goal` is carried by the project's root alone, by a scope compiled in that no declaration gives or changes `##goal-register-carried-by-the-root-alone`

A goal is what the project is for, so it names no part of the project, and which
Components exist is a design choice that a goal would otherwise follow, per
goals guidance. A goals home in a Component other than the root
is refused in phase 2, with the repair of its case: where it holds no goal, its content inspected and
any useful part kept before the home is removed; each goal moved to the root's home, or turned into
a design head, where it holds one. Since the tool fixes the
register's one carrier, a goal is cited with no anchor, per
`design@model@root-register-reference-has-no-anchor`.

### Design principles are a register the project's root alone carries, cited with no anchor, each principle naming the Components it applies to `##design-principles`

The register `principle` is compiled in, carried by the root alone, its home `register@principle`, a
heading register whose entries are level-three headings, in one file or in a directory behind a
`README.md` that links every subdocument, per `design@check@heading-register-two-shapes`. A
principle is cited `principle@<id>`, with no anchor, as a goal is, per
`design@model@root-register-reference-has-no-anchor`, a `principle` span with an anchor being
malformed; a principles home in another Component is refused in phase 2, its repair naming the
recording guidance. Each principle carries one `**Applies to:**` bullet list: one or more
Component names in backticks, or `*` in backticks alone for every Component, which the model reads,
per `design@model@foundations-read-typed`, and the checker judges, per
`design@check@labelled-lists-checked`. The design and recording methods explain
how to recognize and apply a principle.

A principle states the reasoning that guides future decisions on its subject, and such reasoning
spans Components: one rule, that every reference in every prose is judged with no opt-out, was stated
piecewise by 13 heads across `check`, `model` and `agent-skills`, counted over the search whose generated lines the commit "[plans] The milestone on split guidelines, splits planned before the work, and plan documents as directories" records, and no
head stated it as one. A home in each Component, or a mark on heads left in
their Component's design home, keeps such a rule piecewise, so no reader sees it whole, and either would change the document
grammar of a register every Component carries. The root is where design crossing Components lives,
per session guidance, so a root-only register refines that rather than adding a place; and
since the tool fixes its one carrier, the reference names no anchor. The list of Components a
principle applies to replaces the placement by Component that a design home gives a head, since a
principle bound to the Components of its home would miss the Components it binds elsewhere.

**Relies on:**

- `design@model@root-register-reference-has-no-anchor`

### Assumptions are a register the project's root alone carries, cited with no anchor, each assumption naming the Components it applies to `##assumption-register`

The register `assumption` is compiled in, carried by the root alone, its home
`register@assumption`, a heading register whose entries are level-three headings, in one file or
in a directory behind a `README.md`, as `register@principle` is, per
`design@model@design-principles`. An assumption is cited `assumption@<id>` with no anchor, per
`design@model@root-register-reference-has-no-anchor`. It carries one `**Applies to:**` list under
the same reading and checks as a principle's, and may stand on either side of a `**Relies on:**`
list, per `design@model@relies-on-list`. An assumptions home in another Component is refused in
phase 2, its repair naming the project's decision-recording. A project's declaration of a register
named `assumption` is a declaration on a built-in, so it sets nothing.

An assumption records a condition or an ordinary expectation that decisions rely on, and a reader
meeting contrary evidence checks where it applies and revisits what relies on it. A principle's
reader instead weighs a departure, and a goal's asks the owner. One register for both premises and guidance would hide that
difference from the reader who acts on contrary evidence, which is the nearest rival. A premise
that a single design accounts for stays in that design. The register exists for a premise several
decisions share, often across Components, which is why its home is the root's and its scope is a
declared list, on the argument `design@model@design-principles` gives for principles.

`init` writes the home empty. Its emptiness records no conclusion about which assumptions a
project holds: classifying the existing record is later work of that milestone.

**Relies on:**

- `design@model@design-principles`
- `design@model@root-register-reference-has-no-anchor`

### A final `**Relies on:**` list declares direct premises `##relies-on-list`

A design subject, principle or assumption can name direct premises
of any of those three kinds. See `design@knowledge@direct-reliance`
for what readers can infer from a declaration in either direction.

#### Preserve the distinction between absent and unreadable

Read the optional list at the end of the entry. A misplaced label,
unresolved target or repeated item would leave a reader uncertain
whether the remaining items represent the intended set. Preserve the
problems with their locations under `design@model@foundations-read-typed`.
The checker reports them under `design@check@labelled-lists-checked`.
An entry without a declaration remains readable.

### The model reads goals, principles and assumptions as typed entries, each scope and reliance a valid reading or every problem with its site `##foundations-read-typed`

`FoundationKind` in `path@model@src/foundations.rs` names the three root registers and derives from
each its register name, directory, heading level and whether its entries declare applicability. One
inventory of the active kinds drives both registration and the spelling of a reference before a
manifest is read, so the two cannot disagree. `FoundationKind::entries` keeps the generic record of
each entry, its identity, text and site, and adds a scope reading. A goal applies everywhere. A
principle's or an assumption's reading, `table::Applicability::read`, is either every Component,
from `*` alone, or a nonempty set of known Component names, a name repeated counting once. Otherwise
it is every problem found in the entry's section, each with its line: a missing list, an empty or
second one, `*` beside another item or repeated, an item naming no Component, a near spelling of the
label, and the retired label `**Constrains:**` or a near spelling of it. A retired label beside a
valid `**Applies to:**` list still makes the reading fail, since a second possible declaration makes
the intent uncertain. No failure yields an empty set.

`table::reliance` in `path@model@src/reliance.rs` reads a `**Relies on:**` list on a design head, a
principle or an assumption into three states: no recognizable label, a valid nonempty list of
distinct resolved targets in source order, or every problem with its site. A target keeps its kind,
anchor and id, so two entries sharing a slug in different registers or Components stay apart. A
malformed list stays diagnosable even where an item cannot resolve, and a list on another kind is a
problem at its label. The scope and reliance readings fail independently on one entry.

The scope rules in `design@model@design-principles` and the target rules in
`design@model@relies-on-list` require entry context. Syntax stays in the labelled-list parser, `table::labelled_lists`, and knowledge of valid
combinations in these two modules. Wording, exit policy and what a selection does with an uncertain
reading are the callers'. The rival, each caller reading the parsed items itself, is what the record
search did before: it took the backticked items of a principle's list, so a misspelled Component
name silently left the principle out of an otherwise successful worklist. One reading gives the checker and the search the same answer.
On this checkout the typed readings reproduced every scope, Component set, reliance list and target
spelling of the former readings, with no model problem, per the census in the message of the commit
"[model] Read foundational scopes and reliance as typed declarations".

**Relies on:**

- `design@model@design-principles`
- `design@model@relies-on-list`

### An `opt-in` register declared with `dir = "."` keeps its home at its carrier's own directory, and that carrier carries no other register `##home-at-the-carrier-path`

A location at `<path>` carrying such a register is that register's home, so a Directory register
places its entries directly under the location, as `<path>/<entry>/`, and a heading register's
subdocuments sit in the location's directory, behind its README. Any other register the location
named would keep its home inside that one, one path with two meanings, so the location carries the
first such register it names and the others leave its row, each a phase-1 finding, per
`design@model@anchor-collisions-refused`. At component scope it is refused: every component would
keep the home at its own `docs/`, among its other homes. A register at `.` has no single-file
shape, which would be `<path>.md`, outside the location: a file beside the location is one more
document of the anchor holding it.

**It serves a home directly at a directory outside every Component's `docs/`**, such as subjects at
`<path>/<subject>/` under the project's root. Its nearest rival is an ordinary `dir`, which puts the
home one segment under the location, at `<path>/<dir>/`, a directory level the records do not need.
A home under a Component's `docs/` is placed by attaching the register to the Component, per
`design@model@a-component-carries-what-a-project-attaches`, with no location to name. This key is
kept beside that attachment rather than replaced by it, for the homes the attachment cannot place.

**Relies on:**

- `design@model@anchor-collisions-refused`

### A declaration that is wrong is a phase-1 finding, and absent from the configuration `##a-wrong-declaration-is-a-finding`

A declaration that is wrong is a finding rather than a load failure, and it is absent from the
configuration. A manifest that will not load reports nothing at all, and nothing at all is what a
session reads as conformance, against `design@check@meaning-of-a-pass`: a tree that passes the
checker conforms to what its manifest states. So `Manifest::parse` resolves the declaration into a
configuration and a list of complaints, each in the shape a finding takes, and every complaint is
the first phase of a run, per `design@knowledge-architect@phases-gate-the-report`. What a complaint is about is not
in the configuration: a refused register is no register, a refused anchor is no anchor, a refused
row is not in its list, so nothing acts on it and its consequences are never reported as defects of
the tree. An extension's tables follow the same rule, per
`design@model@an-extension-claims-its-manifest-tables`: its complaints are phase-1 findings, and a
run that holds one stops before the extension reads anything.

**Relies on:**

- `design@knowledge-architect@phases-gate-the-report`

### An entry's frontmatter is a small subset, refused loudly outside it `##frontmatter-subset`

**The frontmatter subset is small and refused loudly outside itself**, per
`design@model@a-failed-parse-is-loud`: a block opened and closed by a line holding only `---`, at the
very top of the file, holding `key: value` lines with scalar values, no key written twice. A key
the register does not declare is a finding, so a typo in a key name cannot pass as an absent
optional. Frontmatter is required exactly when the register declares metadata, and refused when it
declares none — an undeclared block is metadata nothing checks.

**A blank line between the delimiters means there is no block**, which is what tells a block from
a document opening on a thematic break: a paragraph between two thematic breaks has blank lines
around it, and a block has none.

**Relies on:**

- `design@model@a-failed-parse-is-loud`

### An entry's frontmatter block is read as prose, outside the document's structure `##frontmatter-is-prose`

**The block is prose, entire, and its lines are marked as a fence.** That marking keeps a value
out of the document's structure — a heading, a slug definition, a navigation link — and buys
nothing else: a fence has never made its contents data here, per
`design@model@grammars-not-prefixes`. So a reference in a value is a reference, and an
extension that reads its own markers in prose reads them in a value too.

**The block is blanked byte for byte before the structure is read.** The closing `---` is a setext
underline for the `key: value` lines above it, so left in place a block would open the document
with a level-two heading nobody wrote. Each byte becomes a space rather than being removed, so
every offset the analysis returns is an offset into the file as written.

**Relies on:**

- `design@model@grammars-not-prefixes`

### A project declares a Directory register, each entry an anchor carrying the register its `carries` names `##declarable-directory-register`

`shape = "directory"` with `carries = [<register>]`: its home holds an optional introduction
and one directory per entry, each holding a file `README.md`, which is the
entry's document and owes a level-one title. Nothing else sits in the home, and no entry holds a
`register.toml` or a subdirectory; each of these is a phase-2 finding, because the entries are
anchors read off the tree. An entry is defined at its `README.md`, and only while the walk reads
that file, as a File entry the walk leaves out defines nothing, and it is cited
`<register>@<parent>@<id>`, the parent being the anchor that carries the home.

**Each entry is an anchor carrying, at its own directory, the one register `carries` names**, an
`opt-in` register of the heading or file shape, one a location could carry: a component-scoped
register is carried by every component already, a plan register by the plan anchors alone, and a
Directory register carried by an entry would nest anchors inside anchors, which no case has asked
for. **One register**: a second would keep its home at the same directory, one path with two
meanings, which `design@model@anchor-collisions-refused` refuses for every other anchor, and a home
of its own under the entry would put a directory level between a subject and its files. How a
carried home is shaped is `design@model@entry-anchor-carries`, and what names an entry's files is
`design@model@entry-anchor-path-kind`.

**When does a directory need to be an anchor?** Imagine one directory
per instrument, each with a file register of calibration records. Two
instruments can use the same local record name. The instrument name
in the citation distinguishes them. Adding an instrument introduces
its own namespace without a manifest change. A separate location per
instrument would need such a change. This illustrates the capability.
The motivating game design case at a7f7f1b39 asked for several files
per topic without a manifest change per topic. That need alone does
not establish a use for independent namespaces.

When directories organise explanations, a subject register can give
each area an address while keeping subjects identifiable across moves.
A game's movement rules can move between areas without changing the
references to them. Creating an anchor for every topic would make the
topic part of each reference and restrict subdivision.

The manifest currently also accepts a subject register in `carries`.
The entry layout rejects subdirectories, including nested areas and
material/. A flat example can pass and then fail on the first split.
Use a subject register directly for recursive explanations.

**Relies on:**

- `design@model@anchor-collisions-refused`

### A register an entry carries keeps the directory shape alone, the entry's README its head `##entry-anchor-carries`

The home of what an entry carries is the entry's own directory, beside its `README.md`, which is
both the entry's document and the head of that home: it links every file of a carried heading
register and defines no slug, per `design@check@heading-register-two-shapes`. The single-file shape
would be `<id>.md` beside the entry directory, so a heading register at an entry would have two
homes, which that head refuses: `<id>.md` beside an entry is a phase-2 finding. An empty carried file
register still shares the defining README of its entry. The rule is a declared Directory
register's alone: a plan document is no entry of that shape, per
`design@model@plan-model-first-class`.

**Relies on:**

- `design@check@heading-register-two-shapes`

### An entry of a declared Directory register carries `path`, and its directory and README are named by the entry's reference `##entry-anchor-path-kind`

A file inside an entry, other than its README, is no entry of any register: it is a subdocument of
the heading register the entry carries, so a `path` is its only name, `path@<entry>@<file>`. The
rule is a declared Directory register's alone. The rival is the plan anchors' rule, which carries no
`path` kind because every plan document has a kind's name, and the files beside it are reached from
it by relative links, per `design@model@plan-document-kinds`; a subject's file has no kind's name,
and texts outside its entry cite it. The entry's directory
and its README are the entry itself, so a `path` or a `register` reference to either is a finding
whose repair names `<register>@<parent>@<id>`, per `design@model@path-to-a-home-is-reported` and
`design@model@register-home-reference`: one directory has one name, so `show` finds every citation.
