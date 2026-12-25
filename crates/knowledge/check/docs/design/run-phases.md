# Reporting what the checker could judge

## Why does a report stop at the first phase with findings? `subject:phases-gate-the-report`

Imagine that the checker cannot read a document defining a principle.
It could miss a bad citation inside the document. It could also tell
every caller that the principle is missing. Printing those findings
together makes the reader chase consequences of an incomplete reading.

### Classify a finding where the run produces it

The report stops after the first phase with findings. It gives the
phase, count and phases left unjudged. Seeing no reference findings
means little if the run never reached reference checking.

| Phase | What it establishes for the next step | Example of a reason to stop |
| --- | --- | --- |
| 1 · Resolution | The declarations used to interpret this tree are usable. | A refused configuration table would leave part of the project out. |
| 2 · Tree | Required inputs are present, readable and understood at the document level. | A required home is missing or the reader missed a heading. |
| 3 · Definitions | The entity table can identify definitions. | Two definitions claim one identity. |
| 4 · Checks | Each applicable check can report its own verdict independently. | A declared relation has no target or generated text has drifted. |

Model supplies the first three phases through `foundation`. Check and
extensions supply the last. Classifying by producer means a new
finding in a prerequisite step automatically prevents use of its
incomplete output. A label chosen separately at each reporting site
could miss that dependency. If a new check needs another's results,
put the producer ahead of the consumer and reconsider the phases.

One finding of the last phase also appears in a run that phase 2 or 3 stopped. It asks
a project without a handbook to adopt one, and stands first because the
adoption comes before most other repairs. It reads the manifest alone,
which phase 1 has accepted, so an incomplete tree cannot make it wrong.
See `design@check@shared-entry`.

### Why stop the whole report?

To suppress only affected findings we would have to infer what an
unread file might define. A refused declaration could even change
which documents to read. A coarser stop can cost another check after
a repair. It keeps the result understandable without reconstructing
every hypothetical dependency.

The phase boundary describes checking today. The first three phases
alone cannot vouch for relationships, so a lookup also warns of broken citations. See
`design@knowledge@validity-for-exploration` for the separate question
of what a reader must establish before answering a query.

- `relies-on` `design@model@what-the-model-represents`

## What must wait for an intelligible tree? `subject:a-writer-refuses-over-an-incomplete-model`

A generated collection based on a partial reading can turn an omitted
input into a lasting deletion. Duplicate definitions can also add
misleading rows to a collection that promises one per identity.
A history rewrite could repeat either mistake across multiple commits. Before generating from a tree,
require the first three phases to succeed. The regeneration hook can
refuse a rewrite without moving the branch. See
`design@check@check-publishes-the-generated-files-of-a-commit`.

### A broken citation does not stop generation

If an application cites a principle by an old name, the page generated meanwhile lacks it.
The rest of `check` reports that citation, and the page is generated again after the repair.
We had agreed with the owner that generating a collection needs the same verdict as a lookup, which then meant a refusal.
They agreed to depart from that because a refusal would get in the way of repairs. We tried two of them on 25 December 2026.

- **A collection cited by its path.** We deleted docs/principles.md while a README
  cited it. That citation does not resolve until `generate` has written the file.
- **A rebase that stops.** Main had renamed a subject, and the replayed commit cited the old
  name. docs/principles.md was in conflict. `generate` rebuilt it, and
  the citation could wait for the end of the rebase.

Judging the tree as it will be after the write would solve the first case and leave the second.
The cost is that someone who reads the page before the next `check` can take it for complete. If that
misleads anyone, `generate` could print the warning of the lookups.

Assess each output by the information it represents. Publishing a page
assembled solely from handbook sources raises different questions about
its inputs and ownership. See `design@knowledge@validity-for-exploration`.

### Creating and repairing have different starting points

Initial setup has no original model to validate. It judges destinations
before writing, then checks the result. See
`design@cli@init-asks-no-confirmation`. A stopped `check --fix`
reports the stop without rewriting the files. A complete tree alone
does not authorise adopting the handbook. See
`design@cli@setup-ownership` and `design@check@fixes-after-a-full-check`.

### A read can also mislead

An identifier can appear free when its definition was unreadable.
A list of references can omit that file even if every reported site
is real. The lookups therefore require the same three phases, and warn of citations that name nothing. See
`design@query@reverse-lookup`.

When a commit's tree stops early, the command cannot judge message
references against it. Searching the message for identifiers of
commits on the branch needs no entity table and can still proceed
after a phase two or three stop. A phase one stop prevents that scan.
See `design@check@branch-shas-are-refused`.

- `relies-on` `design@check@phases-gate-the-report`

## Why keep findings of one family together? `subject:findings-ordered-where-collected`

The same repair can explain findings across several files. One sort
by path in the renderer would scatter them. Collect the families in
run order, with agent configuration first and extensions in registration
order after built-in checks. Missing installations once explained
reference failures. Stable grouping still helps even where that
particular dependency has disappeared.

### One tree

Within each family put findings without a source first, then order
by path and starting position. Preserve collection order for ties.
Model and Check use the same source ordering. The renderer consumes
the order in the report, so other callers can present the same groups.

### A range of commits

Keep families together across commits so the reader can follow a
recurring repair. Within each family, put findings without a source
first, then follow commit order from oldest to newest, with the
message before its files. The command's own family follows built-in
tree checks and precedes extensions.

Grouping by commit instead could help someone fixing one revision at
a time. Even within a commit a missing definition in the tree can
explain the message's broken citation. We have no strong reason for
message first. Revisit both choices with
`issue@check@commits-stops-at-the-first-failing-commit`.
