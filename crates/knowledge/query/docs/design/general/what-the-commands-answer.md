# What the commands answer

## This crate depends on no crate of the checks `subject:query-depends-on-no-check`

A tool over the record needs the model and at most phases 1 to 3, per `design@knowledge-architect@model-crate` and
`design@model@what-the-model-represents`, so nothing here runs or names a check, and
`cargo tree -e normal -p knowledge-architect-query` lists no `knowledge-architect-check`. So each of the
checks can change with no change here. A dependency added here passes
every gate, so a reader of this head is what catches it. A command that needs a check's output goes to `check`, as
`design@knowledge-architect@query-crate` says of `model`.

- `relies-on` `design@knowledge-architect@model-crate`

## Each function takes a `Manifest` its caller has configured, not a type only `extension::configure` returns `subject:a-function-takes-a-configured-manifest`

`cli::run` configures the manifest with each extension the binary registers before it dispatches, so a binary's commands of this crate read a project as that binary's `check` does. `design@model@what-the-model-represents` asks that a tool of knowledge-architect can tell whether what it read is complete and right, and the binaries that offer these commands meet it by configuring the manifest before they dispatch. The rival is a type only `extension::configure` returns, placed in `model`, which each function would take. Beyond the binaries, it would bind to configure a program that links this crate and no check, which holds no extension, so it walks what an extension generates, and `id` refuses the extension's table. Such a program uses no interface the project offers: this crate is internal, per `design@knowledge-architect@this-repository-s-consumer-interface`, and holds what no extension is written against, per `design@knowledge-architect@facade-role-modules-per-kind-of-use`, so that gain falls on no intended consumer. What the rival still buys is the precondition enforced on the project's own callers, `cli::run` today, which a test holds, and any later caller of this project: `issue@knowledge-architect@a-typed-command-trusts-its-caller-to-have-configured-the-manifest`, whose lead the rival is. A caller's configuration over the rival, which no goal ranks: the session ranked the rival's cost, a change to `Manifest` as the facades publish it whose extent is not established, above the precondition left unenforced on the project's own callers. The ranking reopens once that extent is established, as the issue's work does.

- `relies-on` `design@knowledge-architect@facade-role-modules-per-kind-of-use`
- `relies-on` `design@knowledge-architect@this-repository-s-consumer-interface`

## `anchors` lists every anchor of a project, computed as a run computes them, with the home of each register it carries but a plan's `subject:anchors-listing-command`

Use the same containment order and descriptions as the project map
in AGENTS.md, per `design@knowledge@project-map`. The command also
answers questions about the particular tree being investigated.

`klarch anchors` prints every anchor, the constructed ones included, built by `Anchors::of` over the
manifest and the tree's listing as every check builds them: its name, its kind and its path, and,
under every anchor but a plan's, each register it carries with the home the tree holds,
the file, the directory, both, or `missing`. For file, subject and plan
registers show the declared destination even before the first entry.
Otherwise a contributor looking for where to put it could never discover it. Each directory immediately under the plans home is a
`plan` anchor. Named items belong to the plan across its authored documents.
They have no separate register home to locate. A home is judged held by the rule phase 2 of a run judges it by, over the
same listing, so the two agree on what a project carries. It exits 1 when a home is missing, a negative answer
about the project, per `design@cli@exit-code-ladder`. What it prints is internal, per
`design@knowledge-architect@printed-output-internal-unless-named`, including the listed anchors and homes.

A contributor can discover the project layout in the generated
introduction. Use `anchors` to investigate which homes the selected
tree actually holds. An outdated introduction can still describe
a component that has moved. The check and the query need to identify
the same homes even when inspection can continue after finding a gap.

- `relies-on` `principle@one-computation-per-answer`

## `id` answers whether an id is free with every entity the table defines under it, of every kind and every anchor, and leaves to its reader which collision matters `subject:id-lookup-command`

`klarch id <id>...` prints, for each argument in order, `free` where the entity table defines
nothing under it, every entity it defines under it, as the reference `show` takes, or that the
argument is outside the grammar of `design@model@two-segment-ids`. It reads the table through
`Entities::by_id`, unfiltered, the set the lints on ids filter per citing document. It exits 0 when
every argument is free and 1 otherwise, a malformed argument being a negative answer about the
candidate, per `design@cli@exit-code-ladder`, since the run answers every other argument; and 2
over an incomplete model, since a `free` there is the finding computed over an incomplete model that
`design@knowledge-architect@a-writer-refuses-over-an-incomplete-model` refuses.

This view serves a distinct query. In contrast, `show`
takes a whole reference, and the lints compute the set only to report a span. Checking a candidate across kinds by calling `show` would require
knowing which kinds and anchors to try. A single lookup gives the reader
all recorded matches. An anchor's name, a Component's,
a location's or a plan's, is no entity, so `id` lists none: a plan named like an anchor is refused
by `check`, per `design@model@anchors-are-components-and-locations`. The rule on which collision
refuses an id stays with the reader, since another reader, such as a new entry of another
register, has another rule. The nearest rival, a test of one named anchor's design and `rejected`
entries, answers for a design entry's slug alone, while the listing answers the same question for
an id of every kind.

An inventory and a lint can use the same definitions while applying
different filters. `id` answers over the same tree and entity table as `check`, per
`design@knowledge-architect@phases-gate-the-report`. An id belongs to its anchor.
The executable's shared instructions never reserve an id in a project.

- `relies-on` `design@knowledge-architect@a-writer-refuses-over-an-incomplete-model`
- `relies-on` `principle@one-computation-per-answer`

## `show` prints an entry whole, and prints an issue up to its `## Supplement` only under `--without-supplement` `subject:show-prints-whole-unless-asked-without-supplement`

`show --without-supplement <ref>` prints an issue entry up to its `## Supplement`, then the omitted word count,
references in the omitted text and the command to read it, then the inbound list; an
entry that carries no supplement, one of another register, and one reached by its path print whole.
Without the option, every entry prints whole, its supplement included.

A default cut can hide a reproduction from someone reading the
whole entry to act on it. A notice depends on that reader noticing the
gap and requesting the rest. Reserve the cut for callers who need only
to decide whether the issue bears on their work.

## Find entries before their references work `subject:inventory-before-validation`

### Why the source matters

When a contributor opens a register, the first useful answer may be
which files need repair. Looking up one record per identity would
collapse conflicting definitions and omit a heading without a slug.
Show each observed entry at its source. For a plan or directory
entry the expected README is the place to supply a missing title.
Keep missing metadata distinguishable from a value supplied by an
author. See `design@model@index-rows-from-walked-entries`.

### Opening a register still doubles as a repair aid `tag:implementation-gap`

Today the inventory answers over a broken record and marks the entries
it cannot name. The agreed direction is to leave this help to diagnostics.
Keep the observations available to them when applying
`principle@validate-before-exploration` to register lookup.

### How much to open

Opening a specific register is a request to see what it holds.
Opening all components at once could deliver the entire project's
title list to someone choosing a component. Show the home and count
of each instead. In either case keep the incoming references so a
maintainer can still find the callers of the register itself.
A list of entries can hide an entire file of introductory knowledge.
For a design register, show the authored order, including areas without
subjects. Report incomplete maps so editing the map cannot silently hide an area.

### What a reader already knows

Use the entry points in `design@knowledge@reading-in-context`
to determine which introductions to include. Opening an area
already gives its own introduction in the body. Add only the enclosing
context and map location. For the register itself, preserve the authored
opening alongside the inventory.

## Which arguments use this premise? `subject:reverse-lookup`

### Give a reader a starting point for investigating impact

A list of locations makes readers reopen every passage to find even
the dependencies authors took care to declare. An embedded principle
can make a narrower claim than its enclosing subject. Give the
reader the title and identity of the source, its enclosing subject
when applicable, the declaration site and any explanation the author
gave. Readers can then locate the argument and judge what it uses.

- `relies-on` `design@knowledge@direct-reliance`

A subject can also cite the same target in a comparison. Account
for the declaration at its exact site and keep the other references
available.

### A lookup still answers over a broken record `tag:implementation-gap`

If a broken hierarchy prevents collecting declarations, the current
subject lookup reports the limitation and lists the citation sites it
found. A principle or assumption needs the collection to establish
its identity across components. Its lookup fails in this case and
still supplies sites for manual investigation.

Both behaviours were intended to help with repair. They can draw
attention to one break while another source is missing silently.
Under `principle@validate-before-exploration`, direct callers to
diagnostics before offering either answer. See
`issue@knowledge@validate-record-for-exploration` for the pending change.

### Keep the answer usable outside the terminal

A graphical reader could offer separate links to the source and its
enclosing subject. Flattening them into one label would force it to
parse terminal text or repeat the lookup. A pure query takes the
observations of the model and returns the identities, titles, sites
and explanations separately. Tests can check those distinctions
directly. The terminal renderer chooses how to label and group them
for reading, sharing the presentation of applications with generated
reading copies.

## A tripwire guards no `rejected` entry `subject:tripwire-guards-no-rejected-entry`

The `guarding` column of `cargo klarch tripwires`, and its `--guarding` filter, read every
reference of a tripwire to an entry of a register but `issue`, `tripwire` and `rejected`. A
tripwire guards a decision: a `rejected` entry records a design not kept, which is no decision, so
a tripwire that names one names the candidate its response would reopen, not what it guards. The
rival, counting it like a declared register's entry, would list a design not kept as guarded.

## Start a record audit from a complete inventory `subject:audit-inventory`

An assignment list can silently lose a decision if a malformed heading never entered the entity
table. So `audit_inventory` in `path@query@src/audit.rs` requires a complete working tree model
through phase 3, as a writer does per `design@knowledge-architect@a-writer-refuses-over-an-incomplete-model`.
It runs no checks. It returns each subject's reference and
checkout-relative reading location before the caller applies any exclusions.

The design-record pass follows component declaration order and reads design subjects
and any remaining rejected entries. Read embedded principles and assumptions
with their host to keep the reasoning available. Use the same design area order as the register outline. A migration
from links to area citations should leave assignments unchanged. Other
registers follow the first README link to each file, then line order.
Unlisted files follow in path order. Using the links alone would hide just the entries
a reader might miss.

The tripwire pass uses the same rows and anchor then id order as `klarch tripwires`,
including the rule in `design@query@tripwire-guards-no-rejected-entry`. A worker
needs both the tripwire and the decisions it guards to judge whether it still serves them. The
inventory supplies the guarded references with locations and marks missing or unresolved guards
explicitly. Dropping such rows would hide candidates for retirement.

### The inventory accepts a relation to a missing subject `tag:implementation-gap`

Today the inventory needs only a sound structure, so it proceeds when
a declared premise is missing. This falls short of
`principle@validate-before-exploration`. A missing target should
reach the contributor repairing the record before the inventory
becomes a worker assignment. See
`issue@knowledge@validate-record-for-exploration`.

- `relies-on` `design@knowledge-architect@a-writer-refuses-over-an-incomplete-model`
- `relies-on` `design@query@tripwire-guards-no-rejected-entry`
