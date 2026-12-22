# Check design: The model, the phases and the findings

## The model is built once, and every check is a pure function over it `subject:model-then-checks`

`model` builds the model and gathers from the working tree what a phase and the resolver read, and
`check` gathers what the last phase alone reads and runs the checks, per `design@knowledge-architect@model-crate`.
A check never reads a file, spawns a process, or knows how the walk works. Anything a check cannot
fetch for itself is resolved by the caller and handed in: the generated files as committed, the
per-instance `register.toml` files, the shipped text, one listing of what exists and which of those paths are
directories, the files the walk does not cover, and git's answer for every path spelling a
reference in the run could ask about. An extension's checks read, besides these, what the extension's
own preparation read for the tree, per `design@check@an-extension-plugs-in-through-phased-hooks`.
The phases that precede the checks are pure over the same inputs, per
`design@check@phases-gate-the-report`, and an extension prepares only once the last phase is
reached, per `design@check@an-extension-prepares-once-the-first-three-phases-pass`.

Three things follow, and the rival in which each check reads the tree for itself pays for each of
them; the paragraph after them states the one exception.

**The single walk is a property of the design rather than of anyone's care.** One run reads each
live document once and parses it once. `model` scans each line once; an extension scans the same
parse again, as often as its checks need, per `design@check@an-extension-builds-its-own-model`.

**A check is tested against a model assembled in memory**, so most tests need no fixture on disk at
all, which keeps a planted-defect corpus cheap to build.

**No check writes to the tree; `check --fix` writes between two full checks, each over a model
built from the tree as it stands then**, per `design@check@fixes-after-a-full-check`. Every generated file is rendered into a `String` and
compared. A check that regenerates by writing the file, comparing,
and writing the old bytes back mutates the tree it is checking, and a history replay over it
needs a discarding checkout between commits.

**A check whose subject is filesystem state is the one exception, and it says so where it
lives.** Whether a vendored corpus matches its pin, whether an archive has provenance, whether a
needed release is present: there is no model to hand such a check, so an extension reads that
state while it prepares a checkout, per `design@check@an-extension-plugs-in-through-phased-hooks`.
That is a different thing from a check over documents, which stays pure. A check over a
document the model does not read is pure too: the extension that reads it hands it the text.

## An extension prepares its tree only once the first three phases find nothing `subject:an-extension-prepares-once-the-first-three-phases-pass`

An extension prepares its tree when the last phase of `design@check@phases-gate-the-report` is
reached, so a run that stops earlier resolves no release and fetches nothing, whatever it would
have judged. The rival, preparing before
the gate, would resolve and fetch for a run whose report the gate then stops.

- `relies-on` `design@check@phases-gate-the-report`

## Nothing selects a subset of the checks `subject:no-check-selected`

The checks cross the phases — what `registers`
asserts sits in phases 2 and 4, what `references` asserts in 3 and 4 — so a selection could be
honoured only with a second bookkeeping saying which part of a check a stop withheld. The
selection by `--only`, one family per check, let a reviewer run the checks of its own axis and a
run that read no rule text resolve no release. Every consumer was a reviewer on a tree the gate
already passes, where the selected and the full run print one verdict, and resolving releases at
the last phase, per `design@check@an-extension-prepares-once-the-first-three-phases-pass`, gives
every early stop the no-network property the selection gave one run. What it bought was measured,
a full run over thaum's tree against a references-only one with the GNU time command, in the
message of the change that removed it; a full run over thaum's tree growing past a few seconds
reopens it.

## Enforce every rule applicable to the selected document `subject:the-regime-has-no-opt-out`

A contributor blocked by a finding can often make it disappear cheaply
if a rule has a switch. Disabling a rule to admit one file also suppresses
the next failure in an unrelated file. Removing the original file gives
nobody a reason to remember the switch. Preserve the coverage a reader
expects when the same kind of record appears elsewhere.

### Which rules apply?

The manifest determines the walk and the kinds of records to read.
The checker has no general facility to suppress a finding in an included
document.

### Why allow a temporary exception across the tree?

The migration window lets a project adopt the new tools before it has
reworked every explanation. The price is the very gap described above.
For example, the checker also accepts **new** design subjects without
internal headings while the window is open. It cannot tell their age
from their shape. The inspected tree must explicitly declare this mode.
See `design@model@record-migration-window` for the scope, inventory and
conditions for retiring it.

### What lies outside the check?

The historical installer namespace is outside the walk per
`design@check@installed-files-outside-the-walk`. Supporting material in
a plan also lies outside it under `design@model@a-harvested-slice-is-frozen`.
The assembled changelog, where two changelog crates or more are read, per `design@model@assembled-changelog-from-two-crates`, is a generated file, held to the bytes rendered from the crates' changelogs, which are walked, per `design@model@assembled-changelog-location`.

### What changes when a project opts in?

**A declared register adds obligations and removes none.** See
`design@model@registers-are-declared`. Declaring one
gives a project a kind, a shape and a home to be checked against; it cannot loosen the built-in
ones, and it cannot exempt a document from anything. A manifest that declares no register is checked
exactly as under the default.

**A file declared free of citations adds obligations and removes none.** `[walk.citation-free]`
holds each file it matches to a rule over its spans that no other file meets, per
`design@check@citation-free-paths`, so a matched file that passes would pass unmatched; a manifest
that declares no such file is checked exactly as under the default.

**A declared changelog adds obligations and removes none.** `[changelog]` holds each changelog
crate's `CHANGELOG.md` and `Cargo.toml` to rules no other file meets, per
`design@check@changelog-opt-in`, and its categories and the Components each admits are
restrictions on the entries, per `design@model@changelog-entry-categories`, so a file that passes
under the table would pass without it; a manifest that declares no `[changelog]` is checked exactly
as under the default.

**Worker selection cannot weaken a check.** Even an empty list
requires the shared introduction, per `design@check@shared-entry`.
Only a historical snapshot can owe a different set of documents,
per `design@model@components-carry-the-same-documents`.

**An exemption, where an extension offers one, names files rather than rules.** `check` offers
none. A file named is one that is leaving the tree, so the exemption expires with its subject; a
rule held back would have applied to every file and expired with nothing. A plan's supporting
material illustrates a different reason to exclude a file. A historical
report may need to preserve the very error under investigation. Rewriting
the report to pass today's rules could destroy that evidence. The plan's
own account of the finding remains subject to checks.

## A finding names a cause only where the repair depends on which cause holds `subject:finding-names-the-repair`

A finding's action names the repair. It names a cause only when several causes can produce the
finding and each needs a different repair; the finding then tells them apart by naming each case
with its repair, as a dangling reference does for an unknown kind, an unknown anchor and an
undefined id. Where one repair is correct for every cause, the finding names that repair and no
cause. A cause adds nothing the reader needs to act, and it can be wrong: a stale generated file
is left by a hand edit, by an upgrade of the checker that changes the generator's bytes, and by a
branch that changes the generator, and a finding that names one of them misleads the reader in the
other two cases. The test is checkable per finding: list the causes that can produce it, and ask
whether one repair is correct for all of them. The rival condition, that a finding names no cause
where its repair is a safe fix under `design@check@safe-fix-definition`, lost: the repair of a
generated file that fails in every earlier commit of a branch is a history edit, which is no safe
fix, and it is the same repair whatever left the file out of date. How a repair is
carried out safely is the project's rule for that operation, not the finding's text. This serves
`goal@accessible-adoption`: the finding is what a consumer reads first.

## Which changes can the checker determine without a judgement call? `subject:safe-fix-definition`

A finding can identify the mistaken text yet leave the intended remedy
open. Automatically picking a different destination for a broken link
could produce a document that passes while saying something false.

### Both authority and outcome must be clear

The declaration of generated output determines where a tool may act.
The judged sources determine what it should write. An entire directory
given to the handbook generator also lets it identify obsolete output
by absence from the new edition. A plausible filename alone establishes
neither ownership nor intent. See `design@check@fix-scope` for what
the checker actually admits and `design@create@setup-ownership` for
the separate adoption decision.

A deterministic repair can still destroy an uncommitted edit. See
`issue@check@handbook-edit-before-regeneration`.

## A failure of git or of Cargo that a verdict on a project's documents depends on is an error carrying the reason, never an empty answer `subject:failed-git-or-cargo-is-an-error`

A failed invocation of git or of Cargo, and a text or an output of either that its reader cannot
read, is an error that carries the tool's reason wherever a verdict on a project's documents
depends on it, never an empty answer. An empty answer reads as a project that holds nothing: a walk reported as holding no
document is a run that checked nothing and said so as a clean verdict, and a manifest read as one
stating nothing, or a failed `cargo metadata` read as a graph with no dependency, is a verdict on a
project Cargo itself refuses. A verdict about that empty project cannot answer the
caller’s question. See `design@check@meaning-of-a-pass`.

The invocations of git this covers are `design@git@failed-git-is-an-error`, and the reads of Cargo
`design@cargo-reader@failed-cargo-is-an-error`.

## A generated file's content is a function of the walked tree `subject:generated-files-are-pure`

Edit the sources of a generated file. Each is what its generator returns over the model, which is what lets the
check verify one by regenerating it and comparing, as `path@check@src/check/generated.rs` does,
rather than by writing the file and reading it back.

**The purity is a property to preserve, not one to observe.** A generator that embedded a
timestamp, a hostname, or anything the walk does not see would break both consequences at once: the
check would report a file stale that nobody had changed, and `generate` would rewrite on every run.

## A pass establishes conformance to the applicable mechanical checks `subject:meaning-of-a-pass`

### What was examined?

A pass concerns the inspected tree, the declared walk and the rules
applicable under that configuration. For instance, the checker resolves
recognised references against the declared homes wherever the rules
require resolution. An unreadable input required for
a verdict must stop that verdict. A deliberate exclusion limits its scope.
A file outside the walk may still contain a broken citation.

### What changes during migration?

With `legacy-records = true`, a pass allows missing internal headings
even on new design subjects, older issue forms and registers, instruction
pointers that no longer resolve and leftover register indexes.
See `design@model@record-migration-window` for the exact conditions.
Use `klarch migration` to locate deferred work. Remove the setting
and rerun the checker to establish readiness.
A passing check alone cannot show that the transition is complete.

### What remains a matter of judgement?

Contributors still have to judge whether a decision holds, whether its
grounds are sound and whether relevant knowledge is absent. A well-formed
link alone answers none of those questions.
