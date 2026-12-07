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
`design@check@phases-gate-the-report`, and an extension prepares only once the last phase is
reached, per `design@check@an-extension-prepares-once-the-first-three-phases-pass`.

Three things follow, and the rival in which each check reads the tree for itself pays for each of
them; the paragraph after them states the one exception.

**The single walk is a property of the design rather than of anyone's care.** One run reads each
live document once and parses it once. `model` scans each line once; an extension scans the same
parse again, as often as its checks need, per `design@check@an-extension-builds-its-own-model`.

**A check is tested against a model assembled in memory**, so most tests need no fixture on disk at
all, which keeps a planted-defect corpus cheap to build.

**No check writes to the tree; `check --fix` writes before the model its checks read is built**,
per `design@check@fix-before-the-checks`. Every generated index is rendered into a `String` and
compared. A check that regenerates by writing the file, comparing,
and writing the old bytes back mutates the tree it is checking, and a history replay over it
needs a discarding checkout between commits.

**A check whose subject is filesystem state is the one exception, and it says so where it
lives.** Whether a vendored corpus matches its pin, whether an archive has provenance, whether a
needed release is present: there is no model to hand such a check, so an extension reads that
state while it prepares a checkout, per `design@check@an-extension-plugs-in-through-phased-hooks`.
That is a different thing from a check over documents, which stays pure. A check over a
document the model does not read is pure too: the extension that reads it hands it the text.

### A finding is classified by the phase that produces it, the report stops at the first non-empty phase, and every check runs at the last `##phases-gate-the-report`

Findings are not independent. Some say what the model could not read or resolve, and every
finding computed from that model afterwards is then unreliable in both directions, missing and
false. A list that mixes the two advertises a completeness it does not have. So a run is four
phases, each of the first three building one input of the next. The first three are `model`'s, as
`foundation`, since a tool over the record needs to know the model can be trusted and needs no check;
the last is `check`'s:

| phase | produced by | what it reports |
| ----- | ----------- | --------------- |
| 1 | `Manifest::parse`, and each extension's resolution of its tables | a declaration the tool refused, which is then absent from the configuration |
| 2 | `tree` of `path@model@src/tree.rs`, over `check`'s declared paths, the paths each extension declares and every document's parse | a file the walk could not read or refused, a tracked-and-ignored file, an anchor or a register home that is not there, a declared path that does not exist, a home a walk row keeps out, a root CLAUDE.md a walk row or an extension's generated list keeps out, a heading markdown reads and the checker does not, per `design@model@headings-open-with-hash-marks`, a home, in a Component other than the root, of a register the root alone carries, per `design@model@goal-register-carried-by-the-root-alone` |
| 3 | `Entities::build` | a slug or an entry id where none may sit, or defined twice; a level-two heading of a section home with no slug; a skill's or an agent's name a reference cannot spell, or that its frontmatter contradicts |
| 4 | every check, `check`'s and each extension's | everything computed over a complete model, an installed agent file missing, differing or unshipped, a root CLAUDE.md that does not import a shipped primer, `.gitignore` files that do not cover the machine-local instruction file and a commit that holds it included: no check reads those, the installed bytes come from the survey, the model is right about the tree over a stale copy and over a missing one, and a present local file is walked like any untracked document |

A finding is classified by **the place it is produced**, never by a label at its site, so a
finding added to a building step is gated because of where it is raised, and nothing in the
last phase can undermine anything, because no check reads another check's findings. The run
stops at the first phase that produced anything, prints those findings, and opens its summary
with the phase, the count and the phases not judged, so a stop is never mistaken for a pass;
a clean run names every check it performed. The whole report stops: the per-document form,
hiding only what an unread file could have defined, is three times the machinery for facts
that mostly have no per-file scope, and `register@check@tripwire` guards that choice.

**The installed agent files are the last phase's.** A required document is walked, so one missing leaves the project's own text unread; an installed copy is outside the walk and defines entities alone.
`Model::build` builds over a stale copy, which still defines its entities, and over a missing one, whose
references are then reported as unresolved, beside the finding that names the install. An installed copy raises no finding of phase 3, per `design@model@installed-entities-from-the-tree`.

**One producer chain, and a rule for a second.** The manifest feeds the walk, the walk the
model, the model the table, and every check consumes the table. A future check whose findings
another check reads would be a second chain, and nothing prevents one: such a check is a phase,
not a check of the last one, and it goes before its consumers. A tripwire names the event.

The designs this decision did not keep: `rejected@check@per-document-phase-gate` and
`rejected@check@installed-files-before-the-last-phase`.

### A command whose output an incomplete model would make false runs the first three phases first, and refuses over it `##a-writer-refuses-over-an-incomplete-model`

The phases are those of `design@check@phases-gate-the-report`. **A writer refuses over an incomplete model**: `index`,
`new-component` and a writing command of an extension, such as thaum's `rules bump`, run the first
three phases before touching anything and exit 2 naming the
phase, since an index generated over such a model lists rows nobody asked for. The generated files
of a commit that `klarch history` writes again through its hook are refused the same way, the
phase named, as a refusal of the rewrite, exit 1, no ref moved, per
`design@check@check-publishes-the-generated-files-of-a-commit`. `id`, which writes
nothing, refuses the same way, since its `free` is a finding computed over the table, false where
an unread file defines the id; `show`, `issues` and `tripwires` answer ungated, since what they
print exists whatever else the model misses. `init` writes where
no model exists yet: its guarantee is that it judges every destination before its first write, per
`design@create@init-asks-no-confirmation`, and it writes the indexes, as `check --fix` does, only
once the three phases find nothing over what it wrote. `check --fix` writes
no generated file over such a model either; it prints the stopped report and exits 1, having
repaired before that gate only the installed files, whose bytes do not depend on the model, per
`design@check@fix-before-the-checks`. `commits` judges
no message's references against a commit whose tree stops early, and says so, since a message
judged against an incomplete entity table is judged against nothing. The scan for citations of the
range by SHA needs no entity table, so it still reads that message, per
`design@check@branch-shas-are-refused`. What a writer writes is read off the walked documents, so
no writer needs to refuse a stale install.

**Relies on:**

- `design@check@phases-gate-the-report`

### An extension prepares its tree only once the first three phases find nothing `##an-extension-prepares-once-the-first-three-phases-pass`

An extension prepares its tree when the last phase of `design@check@phases-gate-the-report` is
reached, so a run that stops earlier resolves no release and fetches nothing, whatever it would
have judged. The rival, preparing before
the gate, would resolve and fetch for a run whose report the gate then stops.

**Relies on:**

- `design@check@phases-gate-the-report`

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
