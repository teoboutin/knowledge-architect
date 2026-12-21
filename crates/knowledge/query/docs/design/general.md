# Design

How query is built, and why.

## What the commands answer `group:what-the-commands-answer`

### This crate depends on no crate of the checks `##query-depends-on-no-check`

A tool over the record needs the model and at most phases 1 to 3, per `design@knowledge-architect@model-crate` and
`design@model@what-the-model-represents`, so nothing here runs or names a check, and
`cargo tree -e normal -p knowledge-architect-query` lists no `knowledge-architect-check`. So each of the
checks can change with no change here. A dependency added here passes
every gate, so a reader of this head is what catches it. A command that needs a check's output goes to `check`, as
`design@knowledge-architect@query-crate` says of `model`.

**Relies on:**

- `design@knowledge-architect@model-crate`

### Each function takes a `Manifest` its caller has configured, not a type only `extension::configure` returns `##a-function-takes-a-configured-manifest`

`cli::run` configures the manifest with each extension the binary registers before it dispatches, so a binary's commands of this crate read a project as that binary's `check` does. `design@model@what-the-model-represents` asks that a tool of knowledge-architect can tell whether what it read is complete and right, and the binaries that offer these commands meet it by configuring the manifest before they dispatch. The rival is a type only `extension::configure` returns, placed in `model`, which each function would take. Beyond the binaries, it would bind to configure a program that links this crate and no check, which holds no extension, so it walks what an extension generates, and `id` refuses the extension's table. Such a program uses no interface the project offers: this crate is internal, per `design@knowledge-architect@this-repository-s-consumer-interface`, and holds what no extension is written against, per `design@knowledge-architect@facade-role-modules-per-kind-of-use`, so that gain falls on no intended consumer. What the rival still buys is the precondition enforced on the project's own callers, `cli::run` today, which a test holds, and any later caller of this project: `issue@knowledge-architect@a-typed-command-trusts-its-caller-to-have-configured-the-manifest`, whose lead the rival is. A caller's configuration over the rival, which no goal ranks: the session ranked the rival's cost, a change to `Manifest` as the facades publish it whose extent is not established, above the precondition left unenforced on the project's own callers. The ranking reopens once that extent is established, as the issue's work does.

**Relies on:**

- `design@knowledge-architect@facade-role-modules-per-kind-of-use`
- `design@knowledge-architect@this-repository-s-consumer-interface`

### `anchors` lists every anchor of a project, computed as a run computes them, with the home of each register it carries but a plan's `##anchors-listing-command`

Use the same containment order and descriptions as the project map
in AGENTS.md, per `design@knowledge@project-map`. The command also
answers questions about the particular tree being investigated.

`klarch anchors` prints every anchor, the constructed ones included, built by `Anchors::of` over the
manifest and the tree's listing as every check builds them: its name, its kind and its path, and,
under every anchor but a plan's, each register it carries with the home the tree holds,
the file, the directory, both, or `missing`. For file, directory and plan
registers show the declared destination even before the first entry.
Otherwise a contributor looking for where to put it could never discover it. An entry's kind is the Directory register it is an
entry of, and each directory immediately under the plans home is a
`plan` anchor. Named items belong to the plan across its authored documents.
They have no separate register home to locate. A home is judged held by the rule phase 2 of a run judges it by, over the
same listing, so the two agree on what a project carries. It exits 1 when a home is missing, a negative answer
about the project, per `design@cli@exit-code-ladder`. What it prints is internal, per
`design@knowledge-architect@printed-output-internal-unless-named`, including the listed anchors and homes.

This view serves a distinct query. In contrast, `model` prints observations, and `show` one
register's homes. The rival, a project’s root AGENTS.md listing its anchors by hand, goes stale
when the manifest changes, and no check reports the stale list; the command is computed from what
it describes. It runs no phase, as `show`, `issues` and `tripwires` run none, per
`design@knowledge-architect@a-writer-refuses-over-an-incomplete-model`.

**Relies on:**

- `principle@one-computation-per-answer`

### `id` answers whether an id is free with every entity the table defines under it, of every kind and every anchor, and leaves to its reader which collision matters `##id-lookup-command`

`klarch id <id>...` prints, for each argument in order, `free` where the entity table defines
nothing under it, every entity it defines under it, as the reference `show` takes, or that the
argument is outside the grammar of `design@model@two-segment-ids`. It reads the table through
`Entities::by_id`, unfiltered, the set the lints on ids filter per citing document. It exits 0 when
every argument is free and 1 otherwise, a malformed argument being a negative answer about the
candidate, per `design@cli@exit-code-ladder`, since the run answers every other argument; and 2
over an incomplete model, since a `free` there is the finding computed over an incomplete model that
`design@knowledge-architect@a-writer-refuses-over-an-incomplete-model` refuses.

This view serves a distinct query. In contrast, `show`
takes a whole reference, and the lints compute the set only to report a span. A new design entry's
slug is checked for a collision with the design and `rejected` entries of its Component when the
entry is written, per recording guidance, and a new
issue's, tripwire's or plan item's id raises the same question, which `id` answers by the same
listing; without `id` a session answers each by a loop over `show` calls per candidate, the case
`principle@tools-and-judgement` gives the checker. An anchor's name, a Component's,
a location's or a plan's, is no entity, so `id` lists none: a plan named like an anchor is refused
by `check`, per `design@model@anchors-are-components-and-locations`. The rule on which collision
refuses an id stays with the reader, since another reader, such as a new entry of another
register, has another rule. The nearest rival, a test of one named anchor's design and `rejected`
entries, answers for a design entry's slug alone, while the listing answers the same question for
an id of every kind.

`id` answers over the same tree and entity table as `check`, per
`design@knowledge-architect@phases-gate-the-report`. An id belongs to its anchor.
The executable's shared instructions never reserve an id in a project.

**Relies on:**

- `design@knowledge-architect@a-writer-refuses-over-an-incomplete-model`
- `principle@one-computation-per-answer`

### `show` prints an entry whole, and prints an issue up to its `## Supplement` only under `--without-supplement` `##show-prints-whole-unless-asked-without-supplement`

`show --without-supplement <ref>` prints an issue entry up to its `## Supplement`, then the omitted word count,
references in the omitted text and the command to read it, then the inbound list; an
entry that carries no supplement, one of another register, and one reached by its path print whole.
Without the option, every entry prints whole, its supplement included.

A default cut can hide a reproduction from someone reading the
whole entry to act on it. A notice depends on that reader noticing the
gap and requesting the rest. Reserve the cut for callers who need only
to decide whether the issue bears on their work.

### Find entries before their references work `##inventory-before-validation`

#### Why the source matters

When a contributor opens a register, the first useful answer may be
which files need repair. Looking up one record per identity would
collapse conflicting definitions and omit a heading without a slug.
Show each observed entry at its source. For a plan or directory
entry the expected README is the place to supply a missing title.
Keep missing metadata distinguishable from a value supplied by an
author. See `design@model@index-rows-from-walked-entries`.

#### How much to open

Opening a specific register is a request to see what it holds.
Opening all components at once could deliver the entire project's
title list to someone choosing a component. Show the home and count
of each instead. In either case keep the incoming references so a
maintainer can still find the callers of the register itself.
A list of entries can hide an entire file of introductory knowledge.
For a design register, show the authored order, including areas without
subjects. Keep unlisted files visible after the mapped ones so editing
the map cannot hide a new area.

#### What a reader already knows

Use the entry points in `design@knowledge@design-navigation`
to determine which introductions to include. Opening an area or group
already gives its own introduction in the body. Add only the enclosing
context and map location. For the register itself, preserve the authored
opening alongside the inventory.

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

The design-record pass follows component declaration order and reads design, principles,
assumptions and rejected entries wherever each register has a home. Use the same design area order as the register outline. A migration
from links to area citations should leave assignments unchanged. Other
registers follow the first README link to each file, then line order.
Unlisted files follow in path order. Using the links alone would hide just the entries
a reader might miss.

The tripwire pass uses the same rows and anchor then id order as `klarch tripwires`,
including the rule in `design@query@tripwire-guards-no-rejected-entry`. A worker
needs both the tripwire and the decisions it guards to judge whether it still serves them. The
inventory supplies the guarded references with locations and marks missing or unresolved guards
explicitly. Dropping such rows would hide candidates for retirement.

**Relies on:**

- `design@knowledge-architect@a-writer-refuses-over-an-incomplete-model`
- `design@query@tripwire-guards-no-rejected-entry`

## Selecting material for investigation `group:selecting-material-for-investigation`

### Divide a declared scope into readable portions `##register-partitions`

Select a register in the invoking tree, optionally narrowed to an anchor
and the exact heading of a subject. Return an inventory, stable identifiers
and complete texts in source order. Keep contiguous groups together and
balance by byte count. Entry sizes vary widely. A limit on the number of
groups lets a caller bound the number of assignments independently of
the number that can run at once.

#### Starting partway through a design

Apply `design@knowledge@design-navigation` to each portion.
Follow the authored area order and give each reader the register, area and group introductions
once where applicable. Include the map location for further exploration.
Keep the assignment identifiers and balancing weights about the subjects
themselves. The context accompanies a subject without becoming another
assignment.

A second area title can silently give a worker a premise from an unrelated
group. Require the dispatcher to repair the hierarchy before partitioning
that component. Select the group by displayed title so assigning an identifier preserves
existing selections. Inspect the observed subjects before relying on
their identities. Otherwise a missing slug silently shrinks the assigned
scope. Return the repair to the dispatcher before launching workers.
A duplicate elsewhere matters if it makes a selected reference ambiguous.
An unrelated unfinished subject need not prevent the investigation.

Expose the same partitioning without a worker. Someone exploring a large
record can examine the proposed selection and decide what to read or
delegate. A relevant fact may have no incoming citation and a citation
may give only background. Neither the scope nor the reading obligation
can be inferred reliably from a fixed number of citation hops.

#### When several explanations use the same finding

A partition can put two uses of a trial in one assignment or give
them to different readers. Collect direct grounding premises from the
source sections that actually travel together. Group them by complete
citation after partitioning so each reader gets the title and any
applicability headings once, with the identities of the uses. The same
rendering serves a reader opening an individual subject.

If the target cannot be read, say so alongside its citation. Hiding
the source would prevent a reader from judging how to repair the
reference. Following further links automatically would imply a
dependence the source never asserted. See `design@knowledge@direct-reliance`.

## The changelogs of a project's dependencies `group:the-changelogs-of-a-project-s-dependencies`

### `changelog` reads every package of the consumer's resolved graph that shares the named package's `repository`, or the named set alone `##changelog-selects-by-repository`

`klarch changelog <package> --from <version>` reads the changelog of each package of the graph
`cargo metadata` resolves in the project, `--package` absent: every package whose `repository` equals
the named package's, and the named package alone where it sets none; with `--package`, the named
package and those names, and no other.

It serves `goal@usable-development-methods`, which spares every adopting project inventing a method
for itself: here, one tool does the reading a pin move needs for every target project. The rule
reads no name of this project, and
reaches every crate a project publishes from one repository, which a project's maintenance crate
depends on apart, as setup guidance pins the checker, the gates library
and the mutation library. The nearest rival, the named package's dependency closure, misses the
crates a project depends on beside it:
`path@cli@Cargo.toml` depends on neither `knowledge-architect-gates` nor
`knowledge-architect-mutate`.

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
exit is 1, the ladder's negative answer, per `design@cli@exit-code-ladder`: a selected file missing,
or holding a carriage return with no line feed after it; a preamble line of no shape the read takes;
every unread line of a selected file, whatever its section; and an entry with no place in a
section of the range. A pin move reads the output as the whole list of what it must act on, so a
line dropped in silence is an entry missed. An unread line is reported outside the range too, since
one may be a version heading the parse did not take, whose entries then sit in the section above
it, outside a range bounded by `--to`; an entry with no place outside the range is not, since
nothing of its section is printed.

**Relies on:**

- `design@cli@exit-code-ladder`

### `changelog` runs `cargo metadata` under `--locked` and `--offline`, so a run writes nothing of the project and reaches no network `##changelog-runs-cargo-locked-and-offline`

The command runs `cargo metadata --format-version 1 --locked --offline`, and Cargo's failure is a
could-not-run, with Cargo's message and a repair naming `cargo fetch` after the pin's edit, since
Cargo's own help names `--offline` alone, under which the run writes the lock. Measured, as
`grounding@cargo-reader@metadata-resolution` records with the commands that take it again:
without `--locked`, the run writes `Cargo.lock` where it is missing or stale; without `--offline`,
it updates the index and downloads crates; with both, a lock the pin's edit left stale fails, and a
run after `cargo fetch` passes and writes nothing of the project. A command that reads the
changelogs of a pin move so stays a read, which a run in a sandbox that reaches the registry and no
other host can make. Where the binary is built by Cargo first, as the alias of a project's
maintenance crate builds it with `cargo run`, that build resolves the edited pin and writes the
lock before the command runs, so the command's own run passes. See
`grounding@cargo-reader@pin-change`.

### `changelog` reads the graph of the `Cargo.toml` at the project's root, and refuses a root with none `##changelog-reads-the-root-s-graph`

The run names the root's `Cargo.toml` by `--manifest-path`, and a root with no `Cargo.toml` is a
could-not-run, per `design@cli@exit-code-ladder`. Measured, as
`grounding@cargo-reader@manifest-selection` records: run in a directory with no
`Cargo.toml` inside a package, `cargo metadata` reads the enclosing package's graph, which would
print the changelogs of another project's dependencies with exit 0.

**Relies on:**

- `design@cli@exit-code-ladder`
