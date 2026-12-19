# Check design: Registers and their homes

## Registers and their homes

### Existing alternatives remain readable during migration `##rejected-register`

During the window described in `design@model@record-migration-window`, a component can still
carry the register `rejected`. Its home is a file
`rejected.md` or a directory `rejected/` with a README under the component's docs/, per
`design@check@heading-register-two-shapes`. An entry is a level-three
heading that names the design not kept, its slug last, and its body opens with a marker, `live` or
`void`, then the reason it was not kept. It is cited `rejected@<anchor>@<id>`, so `show` prints it
whole with every text that cites it, and a plan item, a review finding, a commit message or a head
can name one design.

The original choice served `goal@preserve-project-knowledge`, which asks that future contributors
can know what was decided and the reasons for it, and a design not kept, with why it lost, is part of
those reasons; and it served `goal@discover-and-use-project-knowledge`, which asks that agents find
the knowledge that matters to a question and that tools can examine and select it: an entry with no
slug can be cited by nothing, and `show` prints an entry whole only when it is one. The home stays apart from the design home: an agent reading a
decision file partly, by grep, could take a rejected design for what is built, and separating the
two at the level of the files keeps a grep hit on one from reading as the other. The nearest rival,
the paragraphs of a compiled document with `show` printing each one that cites a head, delivers only
to a session that runs `show` on the right head, and leaves nothing for an item, a finding or a
message to cite. The name is `rejected`, which gives a shorter citation, and the owner reported
finding a register of alternatives alone a bit odd; the home is named after it, which reads better
and avoids a confusion point. Which designs earn an entry is
recording guidance.

The design this decision did not keep: `rejected@check@kind-named-rejected-alternative`.

### The checker does not check a tripwire's horizon line, for now `##tripwire-horizon-unchecked`

A tripwire's `**Watches until:**` line, which issues guidance gives every
entry, is written and read by the sessions and the reviewers that the workflow sends, and
no check of `check` reads it. Whether a horizon has passed is an event over the history the checker
does not judge. A presence check of the line, which a labelled line the model parses as it parses
the lists of `design@model@relies-on-list` would serve, loses to the line kept out of the checker
for now, which no goal ranks: the owner's ranking, on the owner's report that such a check is not
yet needed. The tripwire axis of the project audit brings every entry to the line, per
audit guidance, and the standing-state reviewer reads each entry written
after it, per review guidance.

### A `rejected` entry that no design entry, no principle and no assumption cites is a finding `##orphan-rejected-entry`

The last phase reports, at its definition site, every `rejected` entry that no entry of a `design`
register, no principle and no assumption cites inside its own section, in any anchor. A citation from any other text, a goal, an
issue, a tripwire, another `rejected` entry, or a design home outside its entries, does not count.
The finding names the repair: cite it from the design head, the principle or the assumption whose
argument covers it, or from a head
of absence that records the decision not to build it; or, where no head's argument covers it any
longer, delete it, which recording guidance asks of
an entry no head cites: the history keeps it. It is raised over a tree in
`path@check@src/check/references.rs`, not over a commit message, which holds no design entry.

It serves `design@check@meaning-of-a-pass`: a head cites the designs its argument
covers, per recording guidance, and this check is what makes every
`rejected` entry reachable from the text a design session reads, the head, rather than only from
`show`. Only a citation from a design entry counts among the texts of a Component, over a citation
from a goal counting too: the owner ranked writing a head of absence for a design not built above
an entry that a goal alone makes reachable, which no goal ranks. A principle's citation counts too,
since a principle stands on its argument like a head and the designs it did not keep are `rejected`
entries it cites, per recording guidance. Each citation counts by the reference rule of recording
guidance. An assumption's citation counts for the same reason,
since an assumption argues why it is believed and may cite the premise it set aside, per
`design@model@assumption-register`. Entries of several kinds may support one `rejected` entry,
which stays in the shared register, so removing one supporter leaves it reachable from the others.

The design this decision did not keep: `rejected@check@entry-reachable-by-citing-a-goal`.

### A register instance's own options sit beside it, in `register.toml` `##instance-options-beside-the-instance`

Per-instance options go in `docs/<dir>/register.toml`. They cannot sit in
the manifest without a table keyed by anchor, and the shape that avoids the table — a single list
at the root — would put one component's groups in another's directory. Today the only such option
is `groups`. A key other than `groups` is a finding, a file with no `groups` is a finding, and a
`register.toml` beside a heading register is one too.

### A heading register's home is `<dir>.md` or a `<dir>/` directory, never both `##heading-register-two-shapes`

The single file serves an anchor whose register fits one document. The directory serves one whose
register has outgrown it. In the directory shape, `README.md` is the head: an introduction, and a
bullet list of markdown links, one per subdocument, each target written relative to the README.
The entries and their slug anchors live in the subdocuments.

**Both shapes serve every heading register**, so `design`, `goal`, `principle`, `assumption`, `tripwire` and `rejected` accept
the same two, and so does any heading register a project declares.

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

### A file register is a directory of one file per entry, with a hand-written README and a generated index `##a-file-register-is-a-directory-of-entries`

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
`show --without-supplement` and the record search give the entry up to that heading alone, per
`design@query@searcher-given-an-issue-up-to-its-supplement`, and a section after it would be cut
with it.

**One file per entry, because a tool that edits a tracker edits the whole file.** Sessions editing
a shared tracker with `sed` and a string replacement have replaced every occurrence in the file
more than once. One file per entry makes that failure unreachable across entries, gives each entry
its own history, and turns closing an entry into a dangling-reference work list: the file is
deleted, and every reference to it becomes a finding.

**The README is hand-written and the index is generated, and neither stands in for the other.**
The introduction is prose about the project and belongs in markdown, and the README is also what
keeps the directory in git, which an empty directory cannot be. The index is mandatory: with the
README already holding the directory open, the churn argument against generating one has no weight
left, and a listing nobody generates is one that silently stops listing. This head owns that the
index exists; what it holds is `design@model@a-file-register-index-is-rows`, and that it is generated
rather than written by hand is `design@check@generated-files-are-pure`.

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
