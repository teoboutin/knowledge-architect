# knowledge-architect design: The phases of a run

## 8. The phases of a run

### A finding is classified by the phase that produces it, the report stops at the first non-empty phase, and every check runs at the last `##phases-gate-the-report`

Findings are not independent. Some say what the model could not read or resolve, and every
finding computed from that model afterwards is then unreliable in both directions, missing and
false. A list that mixes the two advertises a completeness it does not have. The constraint derives
from `goal@documentation-has-a-structure-and-a-model`: a run's report never presents a finding
computed over what the model could not read as a finding over a complete model. So a run is four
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
a clean run names every check it performed. The whole report stops. The rival, a per-document
gate hiding only what an unread file could have defined, would let a citation finding in one file
print while another file is unreadable; it would trace which entities the unread file could have
defined, which the session that recorded this head estimated, with no measurement, at three times
the machinery of the whole stop, and the
tree-level facts of phase 2, a home that is not there or a refused declaration, have no per-file
scope to trace.

**The installed agent files are the last phase's.** A required document is walked, so one missing leaves the project's own text unread; an installed copy is outside the walk and defines entities alone.
`Model::build` builds over a stale copy, which still defines its entities, and over a missing one, whose
references are then reported as unresolved, beside the finding that names the install. An installed copy raises no finding of phase 3, per `design@model@installed-entities-from-the-tree`.

**One producer chain, and a rule for a second.** The manifest feeds the walk, the walk the
model, the model the table, and every check consumes the table. A future check whose findings
another check reads would be a second chain, and nothing prevents one: such a check is a phase,
not a check of the last one, and it goes before its consumers.

The design this decision did not keep beside its inline rival:
`rejected@knowledge-architect@installed-files-before-the-last-phase`.

### A command whose output an incomplete model would make false runs the first three phases first, and refuses over it `##a-writer-refuses-over-an-incomplete-model`

The phases are those of `design@knowledge-architect@phases-gate-the-report`. **A writer refuses over an incomplete model**: `index`,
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
nothing over such a model either, an installed file included; it prints the stopped report and
exits 1, per `design@check@fixes-after-a-full-check`. `commits` judges
no message's references against a commit whose tree stops early, and says so, since a message
judged against an incomplete entity table is judged against nothing. The scan for citations of the
range by SHA needs no entity table, so it still reads that message, per
`design@check@branch-shas-are-refused`. What a writer writes is read off the walked documents, so
no writer needs to refuse a stale install, as `rejected@knowledge-architect@installed-files-before-the-last-phase`
would have every writer do.

**Relies on:**

- `design@knowledge-architect@phases-gate-the-report`

### A run's findings are ordered where the run collects each family, `agents` first and each family by its source, and the renderer prints them in that order `##findings-ordered-where-collected`

A report holds its findings, per `design@knowledge-architect@a-finding-is-an-enum-of-kinds`, in the
order a reader acts on them: the families in the order the run
calls them, `agents` first, then the other built-in families, then each extension in registration
order; inside a family, by source, a source's path and then its region's start, a finding with no
source first, a sort that keeps the order of findings at one place. `model` sorts each family of
phases 1 to 3 as it collects it, and `check` each family of the last phase and each extension's,
with the one function `sort_by_source` of `model`; `render` prints the report as it is and sorts
nothing.

`agents` comes first since a stale install explains a reference finding below it: a missing shipped
file's entities are unresolved, and the install is the repair of both. The rival, one sort by path
and line at the renderer, loses that order, since the findings of `agents` and of `references` on
one file would interleave.

`commits` sorts its findings once, over the whole range: by the same families, the findings it
raises itself after the six of the last phase and before the extensions, each extension's ranked by
the check that raised it; inside a family, a finding with no source first, then by commit, oldest
first, and inside one commit its message before its files. Family first over commit first, the
rival, is a fork: the reason `agents` comes first holds inside each commit under both, so it ranks
neither. The session ranked keeping one family's findings over the whole range together, so that one
repair is read once for every commit it applies to, above keeping one commit's findings together,
so that one commit's repairs are read together, which no goal ranks. The findings `commits` raises
itself are of a built-in family, so they come before the extensions, as the built-in families of a
run do. Inside one commit, its message before its files has no argument over its files first, the
rival: a tree's finding can explain one of its message, such as a reference to an entry the tree
does not define, which ranks the files first. The built order stands until
`issue@check@commits-stops-at-the-first-failing-commit` is designed, which argues the files first
and weighs both choices of this paragraph.

**Relies on:**

- `design@knowledge-architect@a-finding-is-an-enum-of-kinds`
