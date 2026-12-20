# Check design: Registers and their homes

## Registers and their homes `group:registers-and-their-homes`

### Existing alternatives remain readable during migration `##rejected-register`

During the window described in `design@model@record-migration-window`, a component can still
carry the register `rejected`. Its home is a file
`rejected.md` or a directory `rejected/` with a README under the component's docs/, per
`design@check@heading-register-two-shapes`. An entry is a level-three
heading that names the design not kept, its slug last, and its body opens with a marker, `live` or
`void`, then the reason it was not kept. It is cited `rejected@<anchor>@<id>`, so `show` prints it
whole with every text that cites it, and a plan item, a review finding, a commit message or a head
can name one design.

Separate files once helped distinguish an alternative from the active
choice in a grep result. They also made it harder to find the tradeoff
when reading the choice. Keep the distinction explicit in the subject
itself as entries migrate.

### Leave historical watch horizons unchecked `##tripwire-horizon-unchecked`

The checker does not inspect the Watches until line of a legacy tripwire.
Its presence would tell us little about whether the event occurred. The
owner saw no need for a line check. References remain checkable during
migration. Preserve useful warning signs with the choice they qualify.

### Report alternatives orphaned during migration `##orphan-rejected-entry`

For each legacy rejected entry the last phase looks for a citation
inside a design entry, principle or assumption, across all anchors.
Report a missing citation at the definition. A mention in an issue,
goal or commit message alone cannot show where the reasoning belongs.
Several subjects can depend on the same explanation. Check the other
callers before moving it.

This preserves the old reachability check during conversion. When a
decision changes, integrate any reasoning worth keeping at the subject
and retire the separate entry. Creating a decision solely to satisfy
this check would defeat the purpose of migration.

### A register instance's own options sit beside it, in `register.toml` `##instance-options-beside-the-instance`

Per-instance options go in `docs/<dir>/register.toml`. They cannot sit in
the manifest without a table keyed by anchor, and the shape that avoids the table — a single list
at the root — would put one component's groups in another's directory. Today the only such option
is `groups`. A key other than `groups` is a finding, a file with no `groups` is a finding, and a
`register.toml` beside a heading register is one too.

### Preserve the scope of a design during conversion `##design-layout-migration`

#### What a mechanical move can preserve

A split by topic requires understanding the argument of each subject.
Move a single design file intact into a general area before attempting
that work. Preserve its headings and the displayed titles of existing
groups so that saved selections keep finding the same material.
Reserve all area names and existing group identifiers in the component
before deriving names from the remaining titles. On collision try
numeric suffixes starting at 2. A later editor can give the division a
more informative name when revisiting its purpose.

#### Which operations belong together

Removing generated listings and moving authored material have different
consequences. Give each its own preview and application. The design
conversion can run before the new checks pass. Preserve the wording
and order of simple map rows. Point out incoming links to moved files.
A relative link inside a moving source would acquire a different base.
Leave that case for inspection. Keep local edits out of the conversion
and leave staging to the contributor.

### A heading register's home is `<dir>.md` or a `<dir>/` directory, never both `##heading-register-two-shapes`

The single file serves an anchor whose register fits one document. The directory serves one whose
register has outgrown it. In the directory shape, `README.md` is the head: an introduction, and a
bullet list of markdown links, one per subdocument, each target written relative to the README.
The entries and their slug anchors live in the subdocuments.
The design register has a stricter rule once a project leaves the
compatibility window. Other heading registers keep both shapes.

#### Why start design in a directory?

The owner observed that contributors keep extending a single file
because moving existing writing to make room for a new subject becomes
a separate piece of work. Begin with a map. Adding an area then requires
only a file and its citation in the map. A typed area reference lets a
reader follow the relationship in both directions. Require an identifier
on each explicit group so that a later contributor can cite it without
first amending someone else's record.

A subject can explain several choices. Require an internal heading so
a reader can scan the outline. The author chooses the distinctions that
help a reader. Enforcing a particular set of titles would encourage
inventing arguments to fill them. Check presence, leave usefulness to
review. See `design@check@design-layout-migration` for the mechanical
portion of the transition.

#### Which checks establish coverage?

Five assertions carry the shape, split over three places. phase 2 asserts exactly one
home per anchor and register and that a directory home carries its `README.md`;
`check::registers` asserts that the README links every markdown subdocument the walk covers — a gitignored scratch file owes nothing. That
each relative link resolves is the references family's assertion, made for every navigation file
alike per `design@check@links-are-navigation-rows`. The entity table of `design@model@one-entity-table`
accepts a slug definition only in the file home or in a subdocument, matched against the owning
anchor's own paths rather than against a filename suffix — a suffix match would accept a slug
in any file whose name ends in `design.md`, a plan document included.

**Exactly one home, because two give a decision two candidate places to land.** That is the
one-home failure, and the reader who finds one half acts on half the design.

**The README must link every subdocument, because a subdocument nobody links is a home nobody
finds.** A markdown link is the index's row because a reader can follow it where a renderer
shows the page, and a bullet list is its conventional shape — a table grows painful to edit as
soon as a row outgrows a short sentence. Both directions are asserted over the same links: an
existing subdocument no link names is reported, and a link that resolves to nothing is reported.
A fenced link is an illustration and discharges nothing, the stance a fenced definition takes
per `design@model@a-slug-elsewhere-defines-nothing`, and a link inside a code span is typography showing the
shape. **A row is any link shape `design@check@links-are-navigation-rows` reads**, a link
definition included, so a README written with reference-style links indexes its subdocuments
like one written with inline links.
A backticked path in the README stays what it is everywhere: a checked pointer in prose, not a
row of the index.

**The README defines no slugs.** It is the head and the index. A decision recorded there competes
with the subdocuments as a home, which is what the split exists to end.

### A file register is a directory of one file per entry, with an optional introduction `##a-file-register-is-a-directory-of-entries`

Its home is `<dir>/`. Every `.md` file under it is an entry named by its basename, except
`README.md` and `index.md` at the instance's own top level; a subdirectory is a declared group
and nothing else, groups nest one level, and a file of another suffix is a finding. An entry
carries frontmatter with each declared metadata key, a level-one title, the declared level-two
sections in order. Issues require introductory prose before the next heading or the end of
the file. Readers deciding whether to investigate need a quick explanation. For a small
observation this may be everything worth saying. Requiring further sections invites
repetition or speculation about a solution before investigation.

During migration only, a leading Summary heading identifies an old entry whose Details
and kind-specific subsections still need checking. An empty introduction followed by
an arbitrary section remains an error.
The rule holds for `issue` and for each register a project declares of the File shape; a plan type
takes no File shape, its specs/ holding one directory per spec, per `design@model@plans-split-dirs`.
An entry of the `issue` register alone may end with a `## Supplement`, which is then its last
level-two section: a heading of level two or one after it is a finding, since
`show --without-supplement` gives the entry up to that heading alone, per
`design@query@show-prints-whole-unless-asked-without-supplement`, and a section after it would be cut
with it.

**One file per entry, because a tool that edits a tracker edits the whole file.** Sessions editing
a shared tracker with `sed` and a string replacement have replaced every occurrence in the file
more than once. One file per entry makes that failure unreachable across entries, gives each entry
its own history, and turns closing an entry into a dangling-reference work list: the file is
deleted, and every reference to it becomes a finding.

#### Empty registers and optional introductions

A declaration and its carrier locate the register before its first
entry. Closing the last issue can remove the directory from a fresh
checkout. Show the expected destination and zero entries in that case.
A file blocking that destination still needs repair.

Keep a README when it helps a reader choose where to record something.
For example, the checker points readers with parsing issues to the model.
Scaffolding a copy of the recording method in every component adds little
and creates many places for obsolete advice to survive.

A README that defines an entry still has to exist, even if it also
introduces a carried register. A design directory's reading map has a
separate responsibility and remains required. During migration tolerate
an old listing only with legacy records enabled. Its reserved path and
retirement are described in `design@model@a-file-register-index-is-rows`.

### The groups of a file register and of specs/ are subdirectories, declared beside the instance `##groups-are-subdirectories`

A subdirectory is visible to `ls` and to a listing without parsing anything, and the group is not
part of an entry's id, so regrouping is a `git mv` that breaks no reference. The declared list is what keeps the naming from
drifting, and it is checked in both directions. An entry may sit ungrouped at the top level, so a
two-entry instance owes no directory.

specs/ keeps its groups though a spec is a directory: a subdirectory of specs/, or of one of its
groups, that holds a `README.md` is a spec, and any other is a group, so a `README.md` alone tells
the two apart. Dropping the groups would take from an adopting project a capability that the plan
documents' move into directories does not ask to take, which
`design@knowledge-architect@capability-cost-before-migration` counts before any migration.

**Relies on:**

- `design@knowledge-architect@capability-cost-before-migration`

### The issue register's kind list is closed `##issue-kind-list-closed`

An unknown kind is a finding naming the list, and adding one is a reviewed manifest diff. A closed
vocabulary lets people use a kind filter to find intended work without losing entries
to spelling variants. Keep old names distinct during migration. A todo might express
either a possibility or a commitment, so the checker cannot choose its replacement.

### A labelled list a session acts on is judged by the checker on the model's one parse, and a list or a label no check reads is a finding `##labelled-lists-checked`

The lists the rule admits today are the `**Applies to:**` list of a principle or an assumption and
the `**Relies on:**` list of a design head, a principle or an assumption. The parse is the model's,
`table::labelled_lists` in `path@model@src/records.rs`, and so is the reading of each list's
valid combinations, per `design@model@foundations-read-typed`. The checks are
`path@check@src/check/lists.rs`, apart from `references` and `registers`, each a subject of its own.
The grammar all of them read is the doc comment of `labelled_lists`, which states it whole: where a
label stands, what a bullet is, which lines continue an item and which end the list. The checker
renders the model's problems and owns their wording.

- **Every principle and every assumption carries one `**Applies to:**` list**, per
  `design@model@design-principles` and `design@model@assumption-register`: an entry without one, a
  second list, a list with no item, an item that is not one Component's name or `*` in backticks,
  and `*` beside another item are each a finding. A list on an entry of any other register is a
  finding too, since the record search reads the list of these two kinds alone, so a list elsewhere
  names Components no reader acts on.
- **The retired label `**Constrains:**` is a finding wherever it stands**, a near spelling of it
  included, its repair the replacement by `**Applies to:**` in a principle or an assumption and the
  deletion elsewhere. A working tree that still spells it would otherwise seem to declare a scope
  that no reader reads, and an accepted old spelling would let a migration pass while the selection
  ignored the list. The rival, reading both labels as one, puts two spellings on one meaning, against
  `design@model@anchored-root-register-reference-is-malformed`'s reason for references. One finding
  stands for the line, even where the model's reading of the entry reports it too.
- **A `**Relies on:**` list**, per `design@model@relies-on-list`, is a finding on an entry that is
  not a design head, a principle or an assumption, where an item is not one reference to one of
  those kinds, where an item names the entry itself or is
  named twice, where the list holds no item, and where it is not the entry's last block. An item that
  does not resolve is the reference check's finding on its span. A principle can itself
  depend on a design decision. Reversing that decision may warrant revisiting
  the principle even if none of its words changed.
- **A label no check of an entry reads is a finding, for both labels**: a list outside every entry,
  and a line a reader takes for a label that the parse reads as none, such as `**Relies on**:` or a
  label in a block quote, each of which would hold a list a reader sees and no check judges.

It serves `design@check@meaning-of-a-pass`: a list a session reads to act, the reversal check
on a `**Relies on:**` list or the record search on an `**Applies to:**` list, says what the checker
has judged it to say. One parse for every reader gives each the same items, where a second parse,
in the selection or a reviewer's reading, would let two readers see two lists. The nearest rival, the
lists judged by the reviews alone, leaves a list naming no Component, or an item naming its own
entry, to pass every run while the search or the reversal check acts on it.

**Relies on:**

- `design@model@design-principles`
- `design@model@assumption-register`
- `design@model@relies-on-list`
