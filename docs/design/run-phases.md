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
a clean run names every check it performed. The whole report stops: the per-document form,
hiding only what an unread file could have defined, is three times the machinery for facts
that mostly have no per-file scope.

**The installed agent files are the last phase's.** A required document is walked, so one missing leaves the project's own text unread; an installed copy is outside the walk and defines entities alone.
`Model::build` builds over a stale copy, which still defines its entities, and over a missing one, whose
references are then reported as unresolved, beside the finding that names the install. An installed copy raises no finding of phase 3, per `design@model@installed-entities-from-the-tree`.

**One producer chain, and a rule for a second.** The manifest feeds the walk, the walk the
model, the model the table, and every check consumes the table. A future check whose findings
another check reads would be a second chain, and nothing prevents one: such a check is a phase,
not a check of the last one, and it goes before its consumers.

The designs this decision did not keep: `rejected@knowledge-architect@per-document-phase-gate` and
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
no generated file over such a model either; it prints the stopped report and exits 1, having
repaired before that gate only the installed files, whose bytes do not depend on the model, per
`design@check@fix-before-the-checks`. `commits` judges
no message's references against a commit whose tree stops early, and says so, since a message
judged against an incomplete entity table is judged against nothing. The scan for citations of the
range by SHA needs no entity table, so it still reads that message, per
`design@check@branch-shas-are-refused`. What a writer writes is read off the walked documents, so
no writer needs to refuse a stale install, as `rejected@knowledge-architect@installed-files-before-the-last-phase`
would have every writer do.

**Relies on:**

- `design@knowledge-architect@phases-gate-the-report`
