# Check design: The model, the phases and the findings

## The model, the phases and the findings

### The model is built once, and every check is a pure function over it `##model-then-checks`

`model` builds the model and gathers from the working tree what a phase and the resolver read, and
`check` gathers what the last phase alone reads and runs the checks, per `design@knowledge-architect@model-crate`.
A check never reads a file, spawns a process, or knows how the walk works. Anything a check cannot
fetch for itself is resolved by the caller and handed in: the generated files as committed, the
per-instance `register.toml` files, the shipped text, one listing of what exists and which of those paths are
directories, the files the walk does not cover, and git's answer for every path spelling a
reference in the run could ask about. An extension's checks read, besides these, what the extension's
own preparation read for the tree, per `design@check@an-extension-plugs-in-through-phased-hooks`.
The phases that precede the checks are pure over the same inputs, per
`design@knowledge-architect@phases-gate-the-report`, and an extension prepares only once the last phase is
reached, per `design@check@an-extension-prepares-once-the-first-three-phases-pass`.

Three things follow, and the rival in which each check reads the tree for itself pays for each of
them; the paragraph after them states the one exception.

**The single walk is a property of the design rather than of anyone's care.** One run reads each
live document once and parses it once. `model` scans each line once; an extension scans the same
parse again, as often as its checks need, per `design@check@an-extension-builds-its-own-model`.

**A check is tested against a model assembled in memory**, so most tests need no fixture on disk at
all, which keeps a planted-defect corpus cheap to build.

**No check writes to the tree; `check --fix` writes between two full checks, each over a model
built from the tree as it stands then**, per `design@check@fixes-after-a-full-check`. Every generated index is rendered into a `String` and
compared. A check that regenerates by writing the file, comparing,
and writing the old bytes back mutates the tree it is checking, and a history replay over it
needs a discarding checkout between commits.

**A check whose subject is filesystem state is the one exception, and it says so where it
lives.** Whether a vendored corpus matches its pin, whether an archive has provenance, whether a
needed release is present: there is no model to hand such a check, so an extension reads that
state while it prepares a checkout, per `design@check@an-extension-plugs-in-through-phased-hooks`.
That is a different thing from a check over documents, which stays pure. A check over a
document the model does not read is pure too: the extension that reads it hands it the text.

### An extension prepares its tree only once the first three phases find nothing `##an-extension-prepares-once-the-first-three-phases-pass`

An extension prepares its tree when the last phase of `design@knowledge-architect@phases-gate-the-report` is
reached, so a run that stops earlier resolves no release and fetches nothing, whatever it would
have judged. The rival, preparing before
the gate, would resolve and fetch for a run whose report the gate then stops.

**Relies on:**

- `design@knowledge-architect@phases-gate-the-report`

### Nothing selects a subset of the checks `##no-check-selected`

The checks cross the phases — what `registers`
asserts sits in phases 2 and 4, what `references` asserts in 3 and 4 — so a selection could be
honoured only with a second bookkeeping saying which part of a check a stop withheld. The
selection, and what it bought, is `rejected@check@only-flag-check-subset`.

### Every rule over a document is enforced, and no declaration exempts a document from one `##the-regime-has-no-opt-out`

The rules over documents are compiled in, and what the manifest declares about them adds to them and
removes nothing, so conformance of a document means the same thing in every tree this tool checks.
There is no flag, no list and no severity that holds a rule back: a rule either holds over a
document or the run fails. The constraint derives
from `goal@documentation-stays-consistent`: a tree that passes the checker conforms to every rule
`check` compiles in, and no project holds back any of them beyond the paths its manifest leaves out of the walk, which the checker does not read, and the agent configuration's documents an empty list of harnesses removes, which a paragraph below says are documents the project owes, not rules over the documents it has. The files the tool itself leaves out of the walk by construction are each judged where they are written, the installed agent files in the shipped text, per `design@check@installed-files-outside-the-walk`, and a harvested slice's files while the slice was live, per `design@model@a-harvested-slice-is-frozen`, after which the review before a merge judges a change of them, per `design@check@a-frozen-file-is-guarded-by-the-review`; the assembled changelog, where two changelog crates or more are read, per `design@model@assembled-changelog-from-two-crates`, is a generated file, held to the bytes rendered from the crates' changelogs, which are walked, per `design@model@assembled-changelog-location`.

**A declared register adds obligations and removes none**, which is what keeps
`design@model@registers-are-declared` inside this head rather than an exception to it. Declaring one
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

**One declaration removes obligations, and they are the agent configuration's alone.** A project
that declares no agent harness, per `design@check@agents-table`, owes no CLAUDE.md, a document a
component carries, per `design@model@components-carry-the-same-documents`, and no installed agent
file, which the harness adds to the project: these are documents the project owes, not rules over
the documents it has. Every
document the project carries is checked exactly as under the default.

**An exemption, where an extension offers one, names files rather than rules.** `check` offers
none. A file named is one that is leaving the tree, so the exemption expires with its subject; a
rule held back would have applied to every file and expired with nothing. The files of a
harvested slice, which no rule of `check` reads once the slice is frozen, leave the tree with their
milestone, so the same asymmetry holds of them. That asymmetry is the
whole of it: exempting a document that is about to be deleted costs the guarantee nothing, and
exempting a rule costs it everywhere at once.
