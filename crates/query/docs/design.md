# Design

How query is built, and why.

## What the commands answer

### This crate depends on no crate of the checks `##query-depends-on-no-check`

A tool over the record needs the model and at most phases 1 to 3, per `design@knowledge-architect@model-crate` and
`goal@documentation-has-a-structure-and-a-model`, so nothing here runs or names a check, and
`cargo tree -e normal -p knowledge-architect-query` lists no `knowledge-architect-check`. So each of the
checks can change with no change here. A dependency added here passes
every gate, so a reader of this head is what catches it. A command that needs a check's output goes to `check`, as
`design@knowledge-architect@query-crate` says of `model`.

**Relies on:**

- `design@knowledge-architect@model-crate`

### Each function takes a `Manifest` its caller has configured, not a type only `extension::configure` returns `##a-function-takes-a-configured-manifest`

`cli::run` configures the manifest with each extension the binary registers before it dispatches, so a binary's commands of this crate read a project as that binary's `check` does. `goal@documentation-has-a-structure-and-a-model` asks that a tool of knowledge-architect can tell whether what it read is complete and right, and the binaries that offer these commands meet it by configuring the manifest before they dispatch. The rival is a type only `extension::configure` returns, placed in `model`, which each function would take. Beyond the binaries, it would bind to configure a program that links this crate and no check, which holds no extension, so it walks what an extension generates, and `id` and `worklist --out` refuse the extension's table. Such a program uses no interface the project offers: this crate is internal, per `design@knowledge-architect@this-repository-s-consumer-interface`, and holds what no extension is written against, per `design@knowledge-architect@facade-role-modules-per-kind-of-use`, so that gain falls on no intended consumer. What the rival still buys is the precondition enforced on the project's own callers, `cli::run` today, which a test holds, and any later caller of this project: `issue@knowledge-architect@a-typed-command-trusts-its-caller-to-have-configured-the-manifest`, whose lead the rival is. A caller's configuration over the rival, which no goal ranks: the session ranked the rival's cost, a change to `Manifest` as the facades publish it whose extent is not established, above the precondition left unenforced on the project's own callers. The ranking reopens once that extent is established, as the issue's work does.

**Relies on:**

- `design@knowledge-architect@facade-role-modules-per-kind-of-use`
- `design@knowledge-architect@this-repository-s-consumer-interface`

### `anchors` lists every anchor of a project, computed as a run computes them, with the home of each register it carries but a plan's `##anchors-listing-command`

`klarch anchors` prints every anchor, the constructed ones included, built by `Anchors::of` over the
manifest and the tree's listing as every check builds them: its name, its kind and its path, and,
under every anchor but a plan's, each register it carries with the home the tree holds,
the file, the directory, both, or `missing`. An entry's kind is the Directory register it is an
entry of, and a plan anchor's kind is its plan type: each spec's directory is listed as a `spec`
and each milestone's as a `milestone`, and a slice's directory, which is no anchor, is not listed.
A milestone and a spec list no register: a plan
anchor's registers keep their homes inside the plan itself, the sections of its `README.md` and its
`deliberation.md`, or a milestone's own directory for its slices. A home is judged held by the rule phase 2 of a run judges it by, over the
same listing, so the two agree on what a project carries. It exits 1 when a home is missing, a negative answer
about the project, per `principle@exit-code-ladder`. What it prints is internal, per
`design@knowledge-architect@printed-output-internal-unless-named`, the anchors and the homes the
installed text reads included.

It answers a question no other command answers, per `principle@one-question-one-command`: `model` prints observations, and `show` one
register's homes. The rival, each project's root `CLAUDE.md` listing its anchors by hand, goes stale
when the manifest changes, and no check reports the stale list; the command is computed from what
it describes. The primer names it, so every installing project's sessions learn its anchors from
it. It runs no phase, as `show`, `issues` and `tripwires` run none, per
`design@knowledge-architect@a-writer-refuses-over-an-incomplete-model`.

**Relies on:**

- `principle@one-question-one-command`

### `id` answers whether an id is free with every entity the table defines under it, of every kind and every anchor, and leaves to its reader which collision matters `##id-lookup-command`

`klarch id <id>...` prints, for each argument in order, `free` where the entity table defines
nothing under it, every entity it defines under it, as the reference `show` takes, or that the
argument is outside the grammar of `design@model@two-segment-ids`. It reads the table through
`Entities::by_id`, unfiltered, the set the lints on ids filter per citing document. It exits 0 when
every argument is free and 1 otherwise, a malformed argument being a negative answer about the
candidate, per `principle@exit-code-ladder`, since the run answers every other argument; and 2
over an incomplete model, since a `free` there is the finding computed over an incomplete model that
`design@knowledge-architect@a-writer-refuses-over-an-incomplete-model` refuses.

It answers a question no other command answers, per `principle@one-question-one-command`: `show`
takes a whole reference, and the lints compute the set only to report a span. A new design entry's
slug is checked for a collision with the design and `rejected` entries of its Component when the
entry is written, per `design@agent-skills@new-slug-refused-by-design-or-rejected-entry`, and a new
issue's, tripwire's or plan item's id raises the same question, which `id` answers by the same
listing; without `id` a session answers each by a loop over `show` calls per candidate, the case
`goal@tasks-a-tool-does-better-are-the-tool-s` gives the checker. An anchor's name, a Component's,
a location's or a plan's, is no entity, so `id` lists none: a plan named like an anchor is refused
by `check`, per `design@model@anchors-are-components-and-locations`. The rule on which collision
refuses an id stays with the reader, since another reader, such as a new entry of another
register, has another rule. The nearest rival, a test of one named anchor's design and `rejected`
entries, answers for a design entry's slug alone, while the listing answers the same question for
an id of every kind.

`id` answers over the tree as it is, so its `free` for a section of a missing installed copy holds
until the install writes the copy, which `check` reports meanwhile, per
`design@knowledge-architect@phases-gate-the-report`: an id belongs to its anchor, so one minted then collides
only inside that copy. The rival, `id` consulting the shipped set, answers from another source than
the table `check` judges the tree by.


**Relies on:**

- `design@knowledge-architect@a-writer-refuses-over-an-incomplete-model`
- `principle@one-question-one-command`
- `design@agent-skills@new-slug-refused-by-design-or-rejected-entry`

### `show` prints an entry whole, and prints an issue up to its `## Supplement` only under `--without-supplement` `##show-prints-whole-unless-asked-without-supplement`

`show --without-supplement <ref>` prints an issue entry up to its `## Supplement`, then the line
`design@query@searcher-given-an-issue-up-to-its-supplement` describes, then the inbound list; an
entry that carries no supplement, one of another register, and one reached by its path print whole.
Without the option, every entry prints whole, its supplement included.

The rival, the cut by default with the line naming what it omits, loses because the installed text
names `show` wherever an act reads an entry whole: `primer@checker-model` states that `show` prints
the entry whole, and `agent@knowledge-architect-record-searcher`,
`agent@knowledge-architect-design-record-auditor`, `agent@knowledge-architect-tripwire-auditor` and
`agent@knowledge-architect-workflow-auditor` read an entry whole with it. A cut default would make
every one of those reads lose the supplement, a reproduction among them, with no text changed. The
line names the command that prints the rest, which a session runs only where it checks what it was
given, and `primer@verify-before-relying` records that an agent tends to act on what it assumes
without checking it. The option
serves the acts that only judge whether an issue bears on a piece of work, and the installed text
names it at each such act, per `design@agent-skills@an-issue-supplement-holds-what-no-verdict-needs`.

### A tripwire guards no `rejected` entry `##tripwire-guards-no-rejected-entry`

The `guarding` column of `cargo klarch tripwires`, and its `--guarding` filter, read every
reference of a tripwire to an entry of a register but `issue`, `tripwire` and `rejected`. A
tripwire guards a decision: a `rejected` entry records a design not kept, which is no decision, so
a tripwire that names one names the candidate its response would reopen, not what it guards. The
rival, counting it like a declared register's entry, would list a design not kept as guarded.

### Start a record audit from a complete inventory `##audit-inventory`

An assignment list can silently lose a decision if a malformed heading never entered the entity
table. So `audit_inventory` in `path@query@src/audit.rs` requires a complete working tree model
through phase 3, as a writer does per `design@knowledge-architect@a-writer-refuses-over-an-incomplete-model`.
It runs no checks. It returns each subject's reference and
checkout-relative reading location before the caller applies any exclusions.

The design-record pass follows component declaration order and reads design, principles and
rejected entries wherever each register has a home. Within a register the first README link to
each file sets its place, then entries follow line order. An unlinked file still contributes its
entries after the linked files in path order. Using the links alone would hide just the entries
a reader might miss.

The tripwire pass uses the same rows and anchor then id order as `klarch tripwires`,
including the rule in `design@query@tripwire-guards-no-rejected-entry`. A worker
needs both the tripwire and the decisions it guards to judge whether it still serves them. The
inventory supplies the guarded references with locations and marks missing or unresolved guards
explicitly. Dropping such rows would hide candidates for retirement.

**Relies on:**

- `design@knowledge-architect@a-writer-refuses-over-an-incomplete-model`
- `design@query@tripwire-guards-no-rejected-entry`

## The record search

### The record `klarch worklist` selects from is every entry of every register but the plan registers, and its edges are the references written inside an entry `##record-is-every-register-entry`

The record holds every entry of `goal`, `principle`, `design`, `rejected`, `issue`, `tripwire` and of
every register a project declares, in every anchor, a location's included. A search reads the
selection of it its seeds give, per `design@query@seeded-selection`; the groups are built over the
whole record, and a subject's notice is weighed over the whole record, while a remainder's, a goals
file's and a principles file's are weighed over the groups as packed, per
`design@query@clusters-packed-under-a-word-bound`. An edge is a reference written
inside an entry's own text, the section of a heading entry or the file of a file entry, to another
entry; a home's prose outside every entry yields none, and membership reads an edge either way. Plan
documents and their items are no part of it, a harvested slice's frozen files included: they are
deliberation, or design whose head the harvest writes, and they leave the tree, a spec and a
milestone when their work lands, a harvested slice with its milestone, per
`design@model@a-harvested-slice-is-frozen`.
Agent-facing text is no part of it either: a decision stated by one text of it earns no head under
entry test 2 of `skill@knowledge-architect-decision-recording@what-earns-a-head`, its reader is the session that edits that text and reads it
whole, and the installed text cites no entry, so in an adopting project it would add nodes with no
edges. The command relies on the checker working as intended: the edges are the references the
checker resolves. It serves `goal@records-reach-their-reader`, a listing computed from the tree.

### A search reads its seeds, the entries that cite a seed and those a seed cites, one hop over every citation, with their standing entries, its pull-ins, every goal and the principles in its scope `##seeded-selection`

`klarch worklist --out` computes, from the record and the search's inputs, the selection its agents
grade, in `path@query@src/selection.rs`, and `--titles` computes the same from the same inputs:

- the seeds, every entry that cites a seed and every entry a seed cites, by any reference, one hop
  in both directions, since reliance sometimes runs against the citation, a general head citing its
  own refinement; a `**Relies on:**` list narrows nothing, since every item it holds is cited in the
  body, so following the lists alone could only drop an edge;
- the attached standing entries: the `rejected` entries a selected design head or declared-register
  entry cites, and the issues and tripwires that cite one, whatever their search unit;
- the pull-ins, the entries the session reads alone, such as those it takes from the lists of the
  seed review, per `design@agent-skills@reviewer-additions-read-alone`, each selected alone, with no
  hop from it and no entry attached through it;
- for a declared register with a `search-whole-for` rule, per `design@model@registers-are-declared`,
  every entry of the register where the work touches a Component the rule names, each selected
  alone as a pull-in is, since a hop from every entry of a register would grow the selection with
  the register's size;
- every goal, graded whole by the goal agents, per `design@query@goal-context-once`; and every
  principle in scope, one whose `**Constrains:**` list names `*` or a Component the work touches, a
  principle seed or a principle pulled in, graded whole by principle agents, one group per
  principles file, packed as the goal agents are. A goal seed or a principle seed is not expanded,
  and no goal or principle is selected through a hop, per `rejected@agent-skills@goal-seeds` and
  `rejected@query@goals-pull-their-citers`; a principle out of scope reaches a cluster agent by its
  title line where an entry it grades cites it, and is not graded.

The Components a work touches are, for each planned file, the deepest Component whose directory
holds it and every Component enclosing that one, the root included, since a Component is bound by
the design of every Component enclosing it, per `primer@checker-model`; at an intake, which plans no
file, the Components the received findings name. The selection keeps the grouping of
`design@query@cluster-rooted-at-a-subject`, each cluster restricted to its selected entries, and
`--out` prints the selection's size against the whole record's, in entries and words, so a seed
list that inflates it is seen at once: one search of this repository, seeded with 192 entries,
selected 797 of the 979 entries of its record.

It serves `goal@agents-work-without-drift`, which has what agents build stay within the recorded
design, so the search reads what bears on the work, at a cost that follows the work's scope rather
than the record's size: over the 45 searches the size measurement reports of the 49 searches this repository ran from 2026-11-10 to 2026-12-02 under the current verdict set,
which sets three aside as abnormal and names no fourth, the selection of the session's seeds held 9.9% of the entries, and 12 to 17% of the
record's words over those searches and over the 16 of thaum.
A walk with no hop limit reaches a median 79% of all heads from a head here and 54% in thaum, so
the selection stops after one hop. A selection by citation misses what no citation joins, which the
seed review and the reviews answer, per `design@agent-skills@seed-review` and
`design@agent-skills@search-reads-a-selection`. The rivals, each measured
over the same searches: every head of the level-two subject of each selected head,
`rejected@query@subject-expansion`; every head of each Component holding a seed,
`rejected@query@component-selection`; and seeds computed from the files the work touches,
`rejected@query@path-derived-seeds`. The selection with the citers of its citers, two hops back,
held 15.5% of the entries and reached about 69% of the 34 independent direction changes the 49
searches recorded outside one intake, against the selection's 56%, and the selection with the other
heads of each seed's file 18.0% for about 63%. The scripts of these counts, each naming the corpus it reads, are in the message of the commit
"[agent-skills, query, model, check, testing, knowledge-architect, plans] The harvest of the scoped record search: the selection, the seed review, the principles and the `**Relies on:**` list recorded".

**Relies on:**

- `design@query@cluster-rooted-at-a-subject`
- `design@query@goal-context-once`

### Every Component and every declared location is a search unit, packed into an agent whole unless its load exceeds the bound `##packed-by-search-unit`

The search units are the Components and the locations the manifest declares. An entry belongs to the
search unit of its anchor, an anchor the tool constructs included, per
`design@query@constructed-anchor-in-its-home-s-unit`. A search unit's clusters, per `design@query@cluster-rooted-at-a-subject`, and its remainder, per
`design@query@residual-grouped-by-search-unit`, are built from its own entries alone, and a search
reads of them the entries its selection holds, per `design@query@seeded-selection`. A search unit
whose load fits the bound goes to one agent whole; one above it is split into its clusters and its
remainder, packed per `design@query@clusters-packed-under-a-word-bound`, an entry its clusters share
kept in one of them, per `design@query@shared-entry-in-its-most-tied-cluster`.

It serves `goal@agents-work-without-drift`, under which what agents build stays within the recorded
design, so an issue is judged beside the design of its own Component; and
`goal@every-target-project-can-adopt-it`, by which what knowledge-architect provides holds nothing
particular to one target project, so a project of one Component or with a large location, as thaum's
`rules`, is packed by what its manifest declares. The owner reported an agent that grades an issue
of a Component whose design it saw none of as a major defect, then narrowed that to an issue that
cites a head, which the rule of `design@query@cluster-rooted-at-a-subject` covers inside a search
unit and `design@query@context-entries-given-whole` across them. The nearest rival, clusters packed
under the bound whatever their Component: `rejected@query@clusters-packed-across-search-units`.
Small search units share agents rather than taking one each, which answers
`rejected@query@one-search-agent-per-anchor`: the split above the bound bounds what an anchor does
not. Where a search unit stands above or below half the bound is
`design@query@search-unit-above-half-the-bound-alone`.

### An entry of an anchor the tool constructs belongs to the search unit that holds its home `##constructed-anchor-in-its-home-s-unit`

An anchor the tool constructs, the entry anchor of a Directory register or `plans`, belongs to the
search unit that holds its home, so it is never a search unit of its own. Its nearest rival, a
constructed anchor as a search unit of its own, would pack every entry directory of a Directory
register as an item of its own, apart from the register's home and its Component's design, against
`goal@agents-work-without-drift`: an entry judged apart from the design of its
own Component is judged outside the recorded design that goal has the work stay within.

### An entry that the clusters of a split search unit share is graded in the cluster it is most tied to `##shared-entry-in-its-most-tied-cluster`

Before a split search unit is packed, every entry its clusters share stays in one of them, the one it
is most tied to, the first in the unit's order on a tie: an issue or a tripwire in the cluster holding
most of the heads it cites, a `rejected` entry in the cluster holding most of the heads that cite it,
the same rule read from the other end of the citation. So every entry is graded in exactly one agent.
A cluster that lost a shared `rejected` entry gets it as a context entry
where the two clusters go to different agents, since its heads cite it, per
`design@query@context-entries-given-whole`; a cluster that lost an issue or a tripwire does not,
since that entry cites the cluster's heads and no head the agent grades cites it. The nearest rival, a
shared entry graded in every cluster that holds it, repeats its verdict in every agent: in the intake
of seventeen files of 2026-10-25 to 2026-10-31, 200 entries took 365 grade lines, 6 entries 11 lines
each, and the session reads each repeated line; 156 of those lines were the 25 goals', which
`design@query@goal-context-once` grades once apart. The issue on those repeated lines recorded the
counts until it was deleted; `git log --diff-filter=D --name-only -- crates/query/docs/open-issues/` lists it.

**Relies on:**

- `design@query@context-entries-given-whole`

### A search unit whose load exceeds half the bound gets agents of its own, and the others are packed together whole `##search-unit-above-half-the-bound-alone`

A search unit's load is the load of one group holding all of it, per
`design@query@clusters-packed-under-a-word-bound`. One whose load exceeds half the bound left gets
agents of its own: one where it fits the bound, else its groups spread by the packing. The search
units whose load is at most half the bound left are packed together, each whole, by the same packing.
Goals follow the same rule in the goal agents, per `design@query@goal-context-once`.

Two search units each above half the bound can never share an agent, since together they exceed it,
so at half the rule only keeps a small search unit out of a large one's agent. The rule over small
search units packed into the room large ones leave: the owner ranked an agent's attention kept
undivided over a large Component above the cost of more agents than the rival packs, which no goal
ranks, on the owner's report that a large Component is likely more critical to the project and that
its entries probably interact, a report the owner gave as somewhat arbitrary, with no measurement
behind it. The loads `klarch worklist --out` prints for each item re-take that cost, packed both
ways. The rival is `rejected@query@small-units-in-large-units-room`.

### Every entry of a unit register is in one unit, cut by the headings or the groups of its home, and a cluster is rooted at a unit, never at a goal `##cluster-rooted-at-a-subject`

A unit register is `design` or any register a project declares. Its entries are grouped into units:
a heading register whose entries sit at level 3 or deeper by the nearest heading above each entry
that is shallower than the entries, in a single file or in each subdocument of a directory home,
each such heading a unit of its own, so a design home's units are its level-two subjects and the
entries under its title; a heading register at level 2 by file; a file register by its group
subdirectories, per `design@check@groups-are-subdirectories`, and the top of its home; a Directory
register by the anchor that carries it. A cluster is a unit with the `rejected` entries of its search
unit that its entries cite, and the issues and tripwires of its search unit that cite them; it holds
no goal, per `design@query@goal-context-once`, and no principle, which is graded in a principle
agent or given by its title line, per `design@query@seeded-selection`. The clusters are built over
the whole record, and a search restricts each to the entries its selection holds, so a subject is
read in part where the selection holds part of it: what the search reads follows the work's scope,
not the subject's size, which is the point of the selection.

It serves `goal@every-target-project-can-adopt-it`, by which what knowledge-architect provides
holds nothing particular to one target project: every unit comes from what the manifest declares and the tree holds. A subject groups what the work reads together: design
entries are grouped by subject, since a subject's kept and rejected entries have to be read
together, and a standing entry joins the cluster of the heads it cites, since it is judged beside
them, and `design@query@context-entries-given-whole` carries that across search units and across the
agents of a split one. The nearest rival of the rooting, a cluster rooted at a goal, reached 342 of the 677 entries of this repository
at ed9dd60 and 208 of the 801 of thaum at its commit edd2cb5d, since 213 heads here cite no goal, and
the reference rule of `design@agent-skills@a-reference-claims-a-revisit` has a head name a goal only
where it derives a constraint from it; rooted at a subject, the clusters reached 663 and 706.
Followed transitively through design to design citations, a goal-rooted cluster held 466 to 480 of
the 677 entries, since 159 heads cite one another in one cycle. The counts were taken by scripts over
`klarch model`, which the message of the commit "[review] Repairs of the transcript review of one search of the whole record, with the scripts of its measurements" holds. The design this decision did not keep:
`rejected@query@goal-rooted-clusters`.

**Relies on:**

- `design@agent-skills@a-reference-claims-a-revisit`

### An entry that an entry an agent grades cites, and that another agent grades, is given to that agent whole, read only `##context-entries-given-whole`

Every head, entry of a declared register or `rejected` entry that an entry an agent grades cites,
that the agent does not grade and that another agent grades, is that agent's context entry: given
whole, read only, and given no verdict there. An entry a graded entry cites that no agent grades,
outside the search's selection, is given by its title line, but a head that an attached issue or
tripwire cites, which is given whole to every agent whose graded entries cite it, per
`design@query@seeded-selection`: given whole, every entry the selection's entries cite would bring
back much of the reading the selection leaves out, while a head an attached standing entry cites is
the text that entry is judged beside. It carries the grouping of `design@query@cluster-rooted-at-a-subject` across search
units and across the agents of a split one: an issue that cites a head another agent grades is
judged beside the head's text, which serves `goal@agents-work-without-drift`. Its
nearest rival, a context entry given by its title alone, packs fewer agents and judges such an issue
without the head's text, which the rule exists to give it. A context entry counts in its agent's load,
per `design@query@clusters-packed-under-a-word-bound`.

**Relies on:**

- `design@query@cluster-rooted-at-a-subject`

### Goals reach a cluster agent as their title lines, and goal agents grade every goal whole, once `##goal-context-once`

A cluster agent is given, read only, the title line of each goal, all of them the root's, since the
root alone carries the register `goal`, per `design@model@goal-register-carried-by-the-root-alone`: the goal's
heading statement without its slug, with its reference. A goal brings in nothing: an issue or a
tripwire that cites only goals is no member of a cluster through them. The goals are graded apart,
grouped by goals file, each group with its file's text above its first goal, and packed into goal agents by the
rules of the cluster agents, per `design@query@search-unit-above-half-the-bound-alone`; so each goal
is graded once, by an agent that reads it whole. Where the goals home is a directory, a goal agent is
also given its `README.md` once, under its first goals file's heading: it holds what the goals share, such as
the definitions of their terms, and no goal, so no goals file's text holds it, and a goal graded
without it is read with its words in their common sense. Once per agent rather than above each goals
file, since one agent can grade several files of one home, each of which would repeat it.

It serves `goal@agents-get-a-complete-workflow`: an agent's reading grows with
the distinct entries of the record, not with how many clusters cite a goal. A title states the goal,
and the searcher reads a goal whole before a verdict rests on it, per
`design@agent-skills@searcher-grades-goals`. The nearest rival, every goal a cluster's entries cite
copied into that cluster with the goals they refine: `rejected@query@goals-copied-into-every-cluster`.
One goal agent for the whole goals home loses to a goals home that can exceed the bound, as the
owner reported. Goals that bring in their citers: `rejected@query@goals-pull-their-citers`.

**Relies on:**

- `design@agent-skills@searcher-grades-goals`

### Every entry no cluster holds, goals apart, is in the remainder of its search unit `##residual-grouped-by-search-unit`

One remainder per search unit that has any, packed with the unit's clusters, as one group where the
unit is split, and named by a notice when its own entries exceed the bound. In a search, a selected
entry whose cluster keeps no selected design head or declared-register entry goes to its search
unit's remainder, as does a standing entry of another search unit attached to a selected head, per
`design@query@seeded-selection`. The standing entries were already cut into groups before, and the
entries of one search unit share the Component or the location they apply to. A remainder per anchor would make the entry anchor of a
Directory register a group of its own, read apart from its home, against
`design@query@constructed-anchor-in-its-home-s-unit`. A single remainder for the project grows with every entry no
head reaches: issues about code with no head, issues citing only goals, and tripwires guarding a
single-site instruction, each a shape the reference rule admits, which made 14 entries here at
ed9dd60 and 55 in thaum at edd2cb5d, counted while the remainder still held the goals no head
serves. The design this decision did not keep:
`rejected@query@one-residual-group`.

**Relies on:**

- `design@query@constructed-anchor-in-its-home-s-unit`

### `worklist --out` writes, into a directory outside the project, each agent's group, the skeleton of its report and what its check reads, and `worklist --verify` judges the filled reports against what it wrote, so that no searcher derives its group or writes its report by hand `##worklist-writes-and-verifies-the-reports`

`klarch worklist --out <dir>` writes `agents.txt`, one line per agent and entry with its role, its
seed mark and its `changed-since` mark; `work.txt`, the files of the work, the subjects of the work,
and the plan document and the commit where they are given; per agent `entries.md`, the entries it
grades whole, an issue entry up to its supplement, per
`design@query@searcher-given-an-issue-up-to-its-supplement`, then its context entries and its title lines, and `report.md`, one line per entry
to give a verdict, per `design@query@skeleton-names-the-admitted-verdicts`; and `shown.md`, the
snapshot of `design@query@verify-reads-the-snapshot-and-no-model`, which also records the planned
files, the Components named, the seeds, the pull-ins and the whole selection. It takes `--work <path>` for each file of the work, whose
words leave the bound, `--subject <id>` for each subject of the work, `whole-work` where none is
given, `--seed <ref>`, `--pull-in <ref>`, `--planned <path>`, `--component <name>`, `--bound`,
`--since`, per `design@query@since-marks-changed-entries`, and `--seeds-from`, per
`design@query@seeds-from-the-plan-s-decided-section`, and prints the selection's size, per
`design@query@seeded-selection`. Two more modes: `--titles <dir>` writes the title listing the
seed review reads, per `design@agent-skills@seed-review`, one file whatever its size, its
selection computed by the function `--out` calls on the same inputs; `--left-out <dir>` prints, from the snapshot alone, the entries of the whole record
the search's selection did not hold, per
`design@agent-skills@verdicts-reach-the-conformance-review`.
It is a writer, so it refuses over an incomplete model, per `design@knowledge-architect@a-writer-refuses-over-an-incomplete-model`,
and it refuses a directory inside the project, whose files the walk would read, a directory that
holds anything, a seed or a pull-in that names no entry, a Component named that is none, a planned
file outside the project, a `--seeds-from` that is no plan document or is a harvested slice, a
`--since` that git refuses, a file of the work it cannot read, and a path of the work or a planned
file whose line break would split a line of `work.txt` or of the snapshot, writing nothing. `klarch worklist --verify <dir>` reads no
model: it judges each report against `agents.txt`, `work.txt` and the snapshot, and reports an entry
given a verdict nowhere or twice, a reference the report's own agent was not given, a verdict outside its register's
set, an action outside its verdict's, an `against` naming no subject of `work.txt`, a quotation it
does not find as a run of whole words of the entry's own text, or shorter than the length the code
asks, a missing reason, an entry that is or cites a seed given `unrelated`, and a report missing its
closing sections; a line it cannot parse stops it. The verdicts and their actions are
`design@agent-skills@verdict-report`'s. When every report passes, it writes the files of
`design@query@occasion-shaped-output`.

It serves `goal@records-reach-their-reader`, from which the constraint derives that each entry the
search selects reaches the session once, with one verdict, and
`goal@tasks-a-tool-does-better-are-the-tool-s`, under which, on the owner's word, the owner took the record search's tasks in: an instruction to
give every entry one verdict, with a quotation of its text, is kept by a command,
not by a reader. The nearest rival, each searcher deriving its group from the listings and writing
its report by hand, listed one entry under two lists in the discussion that produced the `rejected`
register, and only the searcher's own correction, appended to its report, showed it. The command's
output is read by its own `--verify`, the searcher and the session, and the forms they read are
internal, per
`design@knowledge-architect@printed-output-internal-unless-named`.

**Relies on:**

- `design@knowledge-architect@a-writer-refuses-over-an-incomplete-model`

### A searcher is given an issue entry up to its `## Supplement`, then one line standing for the rest, and its load counts that text `##searcher-given-an-issue-up-to-its-supplement`

`worklist --out` writes into an agent's `entries.md` each issue entry it grades up to its
`## Supplement`, then one line giving the words omitted, every reference they hold, and the
command that prints the entry whole; an entry with no supplement, and every other entry, comes
whole. The text is `show --without-supplement`'s, computed by the same function, per
`design@query@show-prints-whole-unless-asked-without-supplement`, and the load the agents are packed
by counts its words, per `design@query@clusters-packed-under-a-word-bound`, since that is what the
searcher reads. What the supplement holds is what no verdict of the search needs, per
`design@agent-skills@an-issue-supplement-holds-what-no-verdict-needs`.

**The line lists the references the supplement holds**, because a reference there is still an
edge of the selection, per `design@query@record-is-every-register-entry`: an issue can reach a
searcher through what only its supplement cites, and a cut with no line would hide why, and with it
the `touches` its instances would earn. The rival, a cut with no line, gives the searcher no way to
tell that anything was left out.

**The snapshot and the verdict files keep the entry whole.** An act verdict is one the session
reasons over, which reads the entry whole, per `design@agent-skills@session-acts-on-the-verdicts`,
so a cut there would only send it to `show`. `--verify` checks a quotation against the whole text,
of which the text given is a prefix, so a quotation from the cut text passes and one from the line
fails.

**Relies on:**

- `design@agent-skills@an-issue-supplement-holds-what-no-verdict-needs`
- `design@query@clusters-packed-under-a-word-bound`
- `design@agent-skills@session-acts-on-the-verdicts`

### Each line of a report skeleton names the verdicts its entry's register admits `##skeleton-names-the-admitted-verdicts`

Each line of the `report.md` that `klarch worklist --out` writes names the verdicts its entry's
register admits, per `design@agent-skills@verdict-report`, since a searcher reads the table once and
applies it from memory: over three searches whose skeleton named none, 13 of 45 searchers wrote a
relation their entry's role did not admit, as the issue on that skeleton recorded until it was
deleted; `git log --diff-filter=D --name-only -- crates/query/docs/open-issues/` lists it.

**Relies on:**

- `design@agent-skills@verdict-report`

### `worklist --check` judges one agent's report by the judgement of `--verify`, and writes nothing `##worklist-check-judges-one-report`

`klarch worklist --check <dir>/agent-<n>` judges that one agent's report against the `agents.txt`,
`work.txt` and snapshot of `<dir>` by the function `--verify` judges each report by, prints the same
findings, and writes and removes no file, the outputs of an earlier `--verify` included. A searcher
runs it on its own report while the other agents of the list still fill theirs, and `--verify` stays
the one run that writes the outputs, per `design@query@worklist-writes-and-verifies-the-reports`.
It serves `goal@tasks-a-tool-does-better-are-the-tool-s`: a searcher that cannot run the command
on its own report returns one no command has judged, and each failing report then costs a round
trip of the dispatching session. One judging function holds both forms, so the two cannot
disagree on a report: a report `--check` passes gives no finding under `--verify`. Its nearest rival, the searcher running `--verify`, loses
since `--verify` first removes, then writes, the outputs of the directory every agent of the list
shares; `--verify <dir> --agent <n>`, the other rival, judges the same and makes the agent build two
arguments from the one path it holds.

**Relies on:**

- `design@query@worklist-writes-and-verifies-the-reports`

### `worklist --since` marks the entries whose file changed since a commit, and filters none `##since-marks-changed-entries`

`--since <commit>` resolves the revision to one commit and marks `changed-since`, in `agents.txt` and
on each entry's line in the entries files, every entry whose file differs between that commit and
the work tree, an untracked or renamed file included, through `git`'s `paths_changed_since`; it marks
no code, and every entry is still graded. A failure of git stops the run with git's reason, per
`design@git@failed-git-is-an-error`.

It serves `goal@tasks-a-tool-does-better-are-the-tool-s`: what changed since the design
audit's spec is read from the tree by a command. A mark, not a filter: a search of what changed alone
would miss the entries recorded before the work, `rejected@agent-skills@delta-search-at-convergence`,
and `--since` draws attention where the record moved under a spec written earlier. Code is not
marked, since the record is the registers' entries, per `design@query@record-is-every-register-entry`.

**Relies on:**

- `design@query@record-is-every-register-entry`

### `worklist --seeds-from` seeds from a plan document's section "What is already decided", its decisions only `##seeds-from-the-plan-s-decided-section`

`--seeds-from <plan>` takes a spec's, a slice's or a milestone's directory, or its `README.md`, and
adds as seeds the design entries and the declared-register entries the section "What is already
decided" of that `README.md` cites, no goal and no `rejected` entry; a slice's `README.md` holds a
section of its own, so a slice's audit is seeded from its own decisions. It combines with `--seed`,
is refused where the path is no live plan document, a harvested slice's included, whose decisions
its harvest has written, and writes the plan document's `README.md` into `work.txt`, which makes the
run an audit for `--verify`.

It serves `goal@tasks-a-tool-does-better-are-the-tool-s`: the design audit's seeds are
read from the tree by a command, per `design@agent-skills@seeds-name-decisions`, which decides that a
seed is a decision and never a goal. The nearest rival, the session listing the seeds by hand from
the plan document, is a script each audit writes again: the slice of the integrated tests, on
2026-11-07, extracted its 54 seeds by `grep` from the decided sections of its milestone document and
its spec, as the issue on that seeding recorded until it was deleted;
`git log --diff-filter=D --name-only -- crates/agent-skills/docs/open-issues/` lists it.

**Relies on:**

- `design@agent-skills@seeds-name-decisions`

### `worklist --out` takes a snapshot of every entry's show text, and `worklist --verify` writes from it and reads no model `##verify-reads-the-snapshot-and-no-model`

`klarch worklist --out` writes `shown.md`, the snapshot: every entry of the record with its own text
and its inbound list, as `show` prints them, in two fenced blocks, computed by `show`'s own code. No
agent is given it, so an agent's load is its entries file alone, and `--verify` compares a quotation
with the entry's own text alone. `--verify` reads no model, so the session reads what the searchers
judged, whatever the tree has become since. The rival, an assembly that reads the model when
`--verify` runs, either makes `--verify` read a model, which a tree that gained a finding of the
first three phases since `--out` would then block, or adds a third command step to every grounding,
for an inbound list current to the minute.

### A passing `worklist --verify` writes the files each occasion of the search reads or records, so that no session assembles them by a script `##occasion-shaped-output`

When every report passes, `--verify` writes, from the snapshot of
`design@query@verify-reads-the-snapshot-and-no-model`:

- one verdict file per subject of `work.txt`, `verdicts-<subject>.md`: every verdict other than
  `unrelated` whose `against` names that subject, in the two parts of
  `design@query@verdicts-split-by-action`;
- outside an audit, `generated-lines.md`: one line per entry given a verdict other than `unrelated`,
  its reference, its verdict and its action, with no quotation and no reason, for the commit message
  the occasion owes, the line of a seed marked `(seed)` and of a pull-in `(pull-in)` after its
  reference, for a reader of the lines;
- at an audit, a run whose `work.txt` names a plan document, `gaps.md`, every verdict other than
  `constrains` and `unrelated` with its entry's text, and `fit-lines.md`, the plan document cited
  whole, the commit named by its subject, and the line of each entry given a verdict other than
  `unrelated`, a seed and a pull-in marked as in `generated-lines.md`, in place of
  `generated-lines.md`;
- at every occasion, `closing-sections.md`, per `design@query@closing-sections-file`.

A session that hands one subject of the work to an agent it dispatches, as
`design@agent-skills@session-carries-its-own-work` admits, hands it that subject's file.
It serves `goal@records-reach-their-reader`, under which a recorded item is cited where it bears on
other work, in a reference the checker checks: the lines a commit message owes per entry are written
by the command in forms `cargo klarch commits` judges. And it serves
`goal@tasks-a-tool-does-better-are-the-tool-s`, under which a task that recurs, and that a tool does
at a lower cost or with a better result, is done by a tool once the owner has taken it in: the owner
took in the verdict files of each subject and the generated lines, on the owner's word given as Q4
of the review before the merge of the branch that built the record search's saved workflow. Written
by each session, they cost a script per occasion: twelve sessions wrote them so, nine of this
repository and three of thaum, and four met a cycle of findings on the reasons they copied, of 13,
41 and 49, 11, and 45 findings, as the issue on those lines recorded until it was deleted;
`git log --diff-filter=D --name-only -- crates/agent-skills/docs/open-issues/` lists it. A generated
line carries no quotation, since a commit message reads a quoted reference as live and a quotation's
own marks can end its span early. The nearest rival, the session running `show` once per entry it
acts on, is a script each session writes again: the grounding of the discussion that first assembled
the entries did so over 202 entries, 576 KB of `show` output, as the message of the commit
"[harvest] The graded entries' assembly, `klarch id`, the narrower grounding and the retrospective's
new question recorded" states. The files are read by `--verify`, the searcher and the session, and
their names and their lines are internal, per
`design@knowledge-architect@printed-output-internal-unless-named`.

### A verdict file gives each act verdict with its entry's text whole, then each light verdict as its verdict line, with no entry text `##verdicts-split-by-action`

Each `verdicts-<subject>.md` that a passing `worklist --verify` writes holds two parts, each in the
order of `agents.txt` and its heading line written even where it is empty. Under `## Act verdicts`,
each act verdict with its agent's verdict line and its entry's text and inbound list, fenced as the
snapshot fences them so that a heading of the text reads as no section of the file; under
`## Light verdicts`, each light verdict as its `===` line and its agent's verdict line, per
`design@query@light-line-keeps-its-reason`, with no entry text and no inbound list. A light verdict is
`constrains` or `touches` with the action `respect` or `none` and an empty `owner-question`; every
other verdict but `unrelated` is an act verdict. `gaps.md` gives each of its verdicts whole,
whichever part it takes here.

A verdict file holds two parts because a search returns two populations: over the four searches
whose commit messages carry their lines, "[plans] The spec of the dispatch judgement in the primer,
and of one check by another session as sufficient verification", "[check] A slug written with a hash
sign in backticks, `#<id>` or `<word>#<id>`, is read by no lint", "[agent-skills] The retrospective
asks for the tools a session set up, the record search's misses and a merged branch's review cost,
and reports a needless instruction" and "[agent-skills] The goal reviewer grades a two-sense term
`blocks` only where the report names the act the other sense would produce", 11, 10, 6 and 1
verdicts needed an act and 177, 115, 125 and 19 were light, counted by their verdict and action as
the lines ``^- `<ref>`: <verdict>, <action>.$`` of each message give them. The session reads an act
verdict's entry whole to act on it. A light verdict asks the work only to keep within the sentence
it quotes, and the verdict files of the search that measured the split reached about 1.5 MB, an
entry appearing once under each subject it is graded against, more than a session reads whole,
against 95 KB for its light lines with their reasons, both taken over that search's verdict files in
its session's scratch space, as the spec of that work, added by the commit "[plans] The spec of the
record search's saved workflow, with the closing sections and the verdict order a passing
`worklist --verify` writes", records; over a passing search's directory,
`sed -s -n '/^## Light verdicts/,$p' <dir>/verdicts-*.md | wc -c` takes the light part again. The
session runs `show` on a light line it doubts, never once per entry, so the rival of
`design@query@occasion-shaped-output`, the session running `show` once per entry it acts on, does
not come back. The files stay one per subject, on the argument of
`design@query@occasion-shaped-output` that a subject handed to an agent is that subject's file.

**Relies on:**

- `design@query@occasion-shaped-output`

### A light verdict's line in a verdict file keeps the searcher's quotation and reason `##light-line-keeps-its-reason`

Under `## Light verdicts` of each `verdicts-<subject>.md`, per
`design@query@verdicts-split-by-action`, a light verdict is its `===` line and its agent's verdict
line whole, its quotation and its reason included. The searchers' reasons carried three verdicts
that bore on the design in the search that measured the split, which the session's reading of the
lines without them let through: `rejected@query@light-lines-without-reason`. The cost is the
reasons' words in the light part, which `sed -s -n '/^## Light verdicts/,$p' <dir>/verdicts-*.md | wc -c`
takes over a passing search's directory.

**Relies on:**

- `design@query@verdicts-split-by-action`

### Preserve the checked rows before grouping by subject `##checked-search`

For a programmatic search, bind the original assignment, work and
snapshot texts together. Check the assignment set against the recorded
selection and reject repeated identities before converting reports to
maps. Require exactly one delivery per assigned partition. Validate each
reply and the final set with the same report judge used by the file
commands. The final set must stand on its own even if individual reports
passed earlier checks.

Keep each checked verdict in assignment order, including its quotation,
reason, question and action. The files of `design@query@occasion-shaped-output`
serve different readers. A verdict with a dash in the subject field
appears in no subject file. One against several subjects appears several
times. The generated lines omit reasons. Deriving obligations from those
files can lose or multiply a demand. Projecting the files and complete
rows from the same checked values also preserves the existing record
format for callers that need it.

**Relies on:**

- `design@query@occasion-shaped-output`

### A passing `worklist --verify` gathers every report's closing sections into `closing-sections.md`, which the dispatching session reads in place of each report `##closing-sections-file`

At every occasion, `closing-sections.md`, one of the files of
`design@query@occasion-shaped-output`, holds for each agent of `agents.txt`, in its order, its
report's text from its first closing section to its end, fenced, an agent whose sections are empty
listed with them empty.

`closing-sections.md` is read by the dispatching session itself. The record search runs as a saved
workflow, per `design@agent-skills@search-runs-a-saved-workflow`, whose script dispatches each
searcher by `agent()` with a schema, and `agent()` "returns the validated object" to the script,
as the Workflow tool's authoring reference says; the script returns to the session, of each
searcher, whether it wrote its report and, where the harness refused the write, the report's text,
so the closing sections are otherwise read in each `report.md`,
one file per searcher, 22 in the search of the discussion that designed the file, the reading that
left unread the closing sections of 16 of 18 reports in one search, two of whose items bore on the
work, as the issue on those sections recorded until the commit that planned this file deleted it;
`git log --diff-filter=D --name-only -- crates/query/docs/open-issues/` lists it; or copied by an
agent of the workflow, a copy of the same reading. The command writes them, per
`goal@tasks-a-tool-does-better-are-the-tool-s`, under which a task that recurs, and that a tool
does at a lower cost or with a better result, is done by a tool once the owner has taken it in: the
reading recurs at every search, and the owner took the task in, on the owner's word given as Q3 of
the review before the merge of the branch that built the record search's saved workflow.

**Relies on:**

- `design@agent-skills@search-runs-a-saved-workflow`

### The items are packed into the fewest agents first-fit-decreasing gives, spread evenly, under the bound left once the work is counted, an item above it alone `##clusters-packed-under-a-word-bound`

An item is a search unit packed whole or a group of a split one, per
`design@query@search-unit-above-half-the-bound-alone`. A group's load is the words of the entries it
grades, of its context entries and of its title lines, a goals file's group counting its text above
its first goal and, where the goals home is a directory, the home's `README.md`; a context entry, a
title line or that `README.md` that two groups of one agent share is counted in each, so an agent's
true load is at most the sum. The bound left is the bound less the words of the
work. An item above it goes to an agent alone, never split. `worklist` prints a notice naming each
subject of the whole record that holds a head the selection holds and whose own entries exceed the
bound, counted whole whatever the selection holds of it, since a search that reaches the subject
whole packs it whole, per `design@agent-skills@subject-split-standard`; and a remainder, a goals file
or a principles file above the bound as it is packed. The context entries and the title lines are no
part of the subject the notice asks to split. The others are packed first-fit-decreasing,
which fixes the number of agents, then dealt again over that many agents, each to the least-loaded
agent it fits in; where one fits in none, the first-fit assignment stands. It serves
`goal@agents-get-a-complete-workflow`: each agent's reading is bounded whatever
the project's size, and no agent is spent on a remnant.

What an agent reads is counted, not only what it grades: a bound on the graded entries alone would
let an agent's reading exceed it by every context entry and title line the agent is given. The work's words leave the
bound, since every agent reads the work whole. Words rather than entries or bytes: the owner reported
that words translate a bit better to an agent's tokens; an entry's mean size ranged from 0.5
KB, a `rejected` entry, to 2.9 KB, an issue, over this repository at ed9dd60, so a count of entries
bounds a load poorly, while words and bytes differed by about 15% across kinds. First-fit-decreasing
uses at most 11/9 of the optimal number of agents plus 6/9, by the bound György Dósa proved tight in
2007; with the clusters and remainders as its items, it used the lower bound over this repository at
ed9dd60, 9 agents, and over thaum at edd2cb5d the lower bound for the groups within the bound, 8
agents, beside 3 groups above it sent alone. The spreading keeps an agent from carrying the full bound while another carries a remnant:
first-fit alone filled this repository's agents to a median of 24,737 words of a 25,000 bound at
ed9dd60, as the scripts the message of the commit "[review] Repairs of the transcript review of one search of the whole record, with the scripts of its measurements" holds took it. Re-take the packing with `klarch worklist --out` and `--bound` over this repository, which prints each agent's load; a run whose
agents sit at the bound reopens the spreading. Splitting a cluster to meet a bound would cut a
subject, which the grouping exists to keep whole. The designs this decision did not keep:
`rejected@query@packing-to-the-bound`, `rejected@query@bound-in-entries`,
`rejected@agent-skills@one-agent-reads-every-standing-entry`,
`rejected@agent-skills@design-listing-cut-in-groups-of-sixty` and
`rejected@agent-skills@subject-groups-bounded-at-sixty`.

### The default bound is 40,000 words, so that a searcher's context stays below where the cost of its rounds ramps up `##worklist-bound-is-40000-words`

`DEFAULT_WORKLIST_BOUND`, in `path@cli@src/cli/mod.rs`, is 40000, and `--bound` sets another. The
owner reported that agents stay highly reliable to about 200,000 to 250,000 tokens of context and
very reliable after that, and that their token usage grows more noticeably from about 250,000
tokens, so the measure to weigh is cost, an agent's fixed start against the growing cost of each
round; the bound keeps a searcher's peak below that point. 40,000 over the session's 50,000 and over
the owner's own first figure, 30,000, which no goal ranks: the owner's ranking, to raise the bound
by steps while the searchers are asked for fuller verdicts. Both searches of the discussion that
chose it, real use per `design@agent-skills@synthetic-evidence-not-built`, peaked under 250,000
tokens in every searcher at this bound. Re-take it, on the machine that ran the search, over each
searcher's transcript file under the session's directory of the harness's transcripts,
`subagents/agent-<id>.jsonl` for an agent the session dispatched and
`subagents/workflows/wf_<id>/agent-<id>.jsonl` for an agent of a saved workflow, the input, cache
and output tokens of its last turn:
`jq -s '[.[] | select(.message.usage) | .message.usage | .input_tokens + (.cache_creation_input_tokens//0) + (.cache_read_input_tokens//0) + .output_tokens] | last' <file>`.
A search whose searchers peak above 250,000 tokens reopens the bound, and one whose peaks stay well
under it is the ground of a next raise. No measurement of recall stands behind any value of the
bound; real sessions measure it, per `goal@the-workflow-improves-through-real-use`.

## The changelogs of a project's dependencies

### `changelog` reads every package of the consumer's resolved graph that shares the named package's `repository`, or the named set alone `##changelog-selects-by-repository`

`klarch changelog <package> --from <version>` reads the changelog of each package of the graph
`cargo metadata` resolves in the project, `--package` absent: every package whose `repository` equals
the named package's, and the named package alone where it sets none; with `--package`, the named
package and those names, and no other.

It serves `goal@generic-tools-and-procedures-are-shipped`, under which the reading a pin move does
is done by a tool that serves every target project: the rule reads no name of this project, and
reaches every crate a project publishes from one repository, which a project's maintenance crate
depends on apart, as `design@agent-skills@xtask-pins-checker` pins the checker, the gates library
and the mutation library. The nearest rival, the named package's dependency closure, misses the
crates a project depends on beside it:
`path@cli@Cargo.toml` depends on neither `knowledge-architect-gates` nor
`knowledge-architect-mutate`.

**Relies on:**

- `design@agent-skills@xtask-pins-checker`

### `changelog` prints the versions above `--from` up to `--to` included, and every one above `--from` where `--to` is absent `##changelog-range-excludes-the-old-pin`

`--from` is the version a pin move leaves, whose entries the project has already acted on, so the
range opens above it; `--to`, the version the pin reaches, closes it, and its absence runs the range
to the newest version the files hold. `Next release` is in no range, since no pin crosses it. One
range serves every selected crate while every crate of a project takes one version, per
`design@knowledge-architect@version-lockstep`: a project whose crates take versions of their own
would need a range per crate.

**Relies on:**

- `design@knowledge-architect@version-lockstep`

### `changelog` places each crate's entries by the table its own preamble states `##changelog-places-each-crate-by-its-own-preamble`

Each selected file is read by the model's parse, and its table, its categories and its `unclassed`
versions, by the read of its own preamble, per `design@check@category-order-in-preamble`, since a
consumer holds no manifest of the publisher, and each crate's entries are placed by its own table.
The nearest rival, every crate placed by one table merged from all the
preambles, prints an entry of a category its own preamble does not list wherever another selected
crate's preamble lists it, and reports it nowhere: `--package` selects crates of two projects
together, whose preambles differ.

**Relies on:**

- `design@check@category-order-in-preamble`

### `changelog` reports after its output whatever of the selected files it cannot print, and then exits 1 `##changelog-reports-what-it-cannot-print`

What the output cannot hold is listed after it, by file, and by line where it has one, and the
exit is 1, the ladder's negative answer, per `principle@exit-code-ladder`: a selected file missing,
or holding a carriage return with no line feed after it; a preamble line of no shape the read takes;
every unread line of a selected file, whatever its section; and an entry with no place in a
section of the range. A pin move reads the output as the whole list of what it must act on, so a
line dropped in silence is an entry missed. An unread line is reported outside the range too, since
one may be a version heading the parse did not take, whose entries then sit in the section above
it, outside a range bounded by `--to`; an entry with no place outside the range is not, since
nothing of its section is printed.

**Relies on:**

- `principle@exit-code-ladder`

### `changelog` runs `cargo metadata` under `--locked` and `--offline`, so a run writes nothing of the project and reaches no network `##changelog-runs-cargo-locked-and-offline`

The command runs `cargo metadata --format-version 1 --locked --offline`, and Cargo's failure is a
could-not-run, with Cargo's message and a repair naming `cargo fetch` after the pin's edit, since
Cargo's own help names `--offline` alone, under which the run writes the lock. Measured, as
`path@cargo-reader@docs/grounding/cargo-metadata.md` records with the commands that take it again:
without `--locked`, the run writes `Cargo.lock` where it is missing or stale; without `--offline`,
it updates the index and downloads crates; with both, a lock the pin's edit left stale fails, and a
run after `cargo fetch` passes and writes nothing of the project. A command that reads the
changelogs of a pin move so stays a read, which a run in a sandbox that reaches the registry and no
other host can make. Where the binary is built by Cargo first, as the alias of a project's
maintenance crate builds it with `cargo run`, that build resolves the edited pin and writes the
lock before the command runs, so the command's own run passes.

### `changelog` reads the graph of the `Cargo.toml` at the project's root, and refuses a root with none `##changelog-reads-the-root-s-graph`

The run names the root's `Cargo.toml` by `--manifest-path`, and a root with no `Cargo.toml` is a
could-not-run, per `principle@exit-code-ladder`. Measured, as
`path@cargo-reader@docs/grounding/cargo-metadata.md` records: run in a directory with no
`Cargo.toml` inside a package, `cargo metadata` reads the enclosing package's graph, which would
print the changelogs of another project's dependencies with exit 0.

**Relies on:**

- `principle@exit-code-ladder`
