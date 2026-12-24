# Independent review: subject boundaries, introductions and shared premises in the recording method

## Scope and how I read it

- **Revision.** HEAD 8093cad7b plus uncommitted changes. The delivered
  `.knowledge-architect/handbook/methods/record.md` changed on disk while I
  was reviewing. My findings are against the later state
  (sha256 `efbca691…f6411c`, checked unchanged at 23:23 CET and again just
  before writing). In that state the shared-premise section includes the
  "promise to honour the recovery policy" case and the paragraph that begins
  "Ask which details could change…".
- **Order.** As requested, I first read the delivered `record.md` as an
  adopter would, in full, with `author.md` as the standard. Only after that
  did I read the design rationale: `design@knowledge@design-navigation`,
  `design@knowledge@shared-premises`, `design@knowledge@direct-reliance`,
  `design@methodology@partition-by-argument`, the diff to
  `docs/principles.md`, and the end of `docs/plans/engineering-knowledge/recording.md`.
- **Focus.** "Organise subjects for readers" through "Connect and maintain the
  account" (lines 242–406). I also read the earlier worked examples
  (lines 65–240), because an adopter will copy their structure.
- **Tool claims checked.** I ran `cargo klarch show design@knowledge@shared-premises`
  and `cargo klarch partition design --anchor knowledge [--bodies]` to test
  what the method says a reader receives.
- **Not done.** I ran no gates and no `cargo klarch check`. I did not compare
  against older editions beyond `fafa74047^`. I did no external research.
  Bundle and delivered texts differ only in maintenance comments and
  `{{command}}` substitution, so I reviewed one of them.

## Overall judgement

The new material is a real improvement on the edition before fafa74047. It
has three useful tests:

- **Imagined citation sentence.** It gives the reader a purpose against
  which to judge whether a subject is complete.
- **"Replace one solution" against "correct the premise".** This is a
  usable way to tell shared evidence apart from reliance.
- **Reproducer example.** It separates the dependency to expose (on policy)
  from the detail to leave out (directory layout).

A capable adopter could make reasonable boundary and restatement choices
from these. Two consequential problems remain:

1. The section on boundaries actively points shared facts towards
   introductions. The section on shared premises, and the design behind it,
   point the other way.
2. The method identifies the risk of correcting a shared premise but gives
   no connection for the common case. That case is a consequential fact that
   was cheap to establish. Of the tools available, the method omits the one
   it already offers elsewhere, the assumption entry with `Relies on`.

A third, longer-standing problem makes both harder to apply. The section
relies on vocabulary an adopter has not been given.

## Findings

### 1. The "Shared context" row sends shared facts into introductions; the shared-premise guidance and the design say not to (important)

**Evidence**

- `record.md:284`, table row:
  "Shared context | Several explanations start from the same understanding.
  | An area or group introduction can supply it to each reader."
- `record.md:258–260`, by contrast, gives the criterion for an
  introduction: "Which terms or conditions would a newcomer need
  *throughout*?"
- `record.md:318–332` (shared premise) says to explain the premise "in the
  terms that make each argument clear". It lets both explanations mention
  expiry without either citing the other. It never mentions introductions.
- The uncommitted diff deleted the old instruction "use the narrowest
  introduction they share … explain once beneath a group heading". The
  table row that expresses the same idea survived.
- The design states the opposite of the row:
  - `design@knowledge@design-navigation`: "Two uses of a fact in a large
    area give little reason by themselves to put it in every reader's path."
  - `design@methodology@partition-by-argument`: "Moving it to an
    introduction can obscure its local significance and deliver it to
    everyone else as well."
- The plan (recording.md, "Try the same distinction with introductions")
  settled that "a convention for reading an entire collection belongs at
  the entrance".

**Counterexample.** Within one area, the backup-recovery subject and the
backup-cleanup subject both start from "reflog entries can expire".

- The table row fits ("several explanations start from the same
  understanding"), so the adopter moves expiry into the group introduction.
- Everyone who opens any subject in that group now receives it.
- The local qualification each argument needs is weakened: which expiry
  setting, reachable or unreachable entries.

The method gives no criterion for telling this case from a real
collection-wide convention. "Several" in the table and "throughout" in the
prose are different thresholds, and the table is what readers scan.

**Consequence.** Introductions grow with facts that only some subjects need.
Each subject lookup carries more unrelated text, and the fact loses its local
framing. The pattern is already visible here: `cargo klarch show` on
`shared-premises` delivers about 35 lines of area introduction, including two
tables, before the subject.

**Remaining doubt.** A careful reader of the following section could resolve
the tension. But the table appears first and is the more prescriptive of the
two. Rewording the row to "a convention or distinction needed throughout"
would align it.

### 2. Correcting a shared premise: the test names the risk, but there is no route for a cheap but consequential fact (important)

**Evidence**

- `record.md:331–332`, second change: "Correct the shared premise. Who might
  now be drawing the wrong conclusion? … check both the recovery and cleanup
  arguments."
- The only connections offered:
  - to a policy or promise (`record.md:336–338`);
  - to preserved evidence "if establishing the behaviour took a difficult
    investigation" (`record.md:340–343`).
- Otherwise, "Neither needs to cite the other just because it mentions the
  same fact."
- `record.md:36–38` defines an **assumption** as "a condition we rely on".
- `record.md:383–392` lets a design declare `Relies on: assumption@…`.
- `design@knowledge@direct-reliance` says explicitly that "A design can rely
  on an operating assumption."
- The shared-premise section never mentions assumptions or `Relies on`.
  Grounding cannot appear in a `Relies on` list (`design@model@relies-on-list`:
  "design, principle or assumption"). So the evidence route gives only a
  prose pointer, not a declared dependency.

**Counterexample.** Default reflog expiry is a one-line lookup in Git's
documentation. So by the method's own test there is no difficult
investigation, and nothing connects the two uses. Later someone discovers
that expiry behaves differently for some kind of reflog in a configuration
the project supports.

- The person correcting the recovery subject has no incoming reference to
  follow.
- They have only the advice in Connect to "Search by concept too"
  (`record.md:380`).
- The second change test was meant to protect exactly this case.

The alternative the method already supplies elsewhere goes unmentioned: an
assumption entry, declared from both designs. That would make "who might now
be drawing the wrong conclusion" answerable with `cargo klarch show`.

**Consequence.**
- An adopter who runs the second test, and sees that both arguments are
  exposed, is told what to do only when the fact was expensive to establish.
- Expense of discovery and consequence of error are independent. The method
  ties the connection to the first.

**Remaining doubt.**
- The owner may intend assumptions to be reserved for project-level
  operating conditions, not technical facts. Nothing in `record.md` or
  `foundations.md` says so either way.
- The open issue
  `issue@knowledge-architect@which-relations-should-guide-knowledge-selection`
  ("Try a shared premise") shows this is consciously unfinished. But the
  delivered method does not say it is unsettled.

### 3. The section depends on vocabulary the adopter has not been given, and the tool's labels disagree (moderate, partly pre-existing)

**Evidence.** The following terms are used in lines 242–268 with no
definition anywhere in the handbook:

- "register", "design README", "register map", "design map" (three names
  for what seems to be one thing);
- "area" (defined only at `record.md:351`, a hundred lines later, in bold);
- "group", "area file opening";
- "subject lookup" and "design partition".

I grepped methods, references, roles and the handbook README. Only
`investigate.md` mentions "registers" and "design maps", also without
definition.

- **Tool names missing.** "Subject lookup" and "design partition" refer to
  `cargo klarch show` and `cargo klarch partition`, but neither command is
  named.
- **Structure not stated.** The method does not say that the area
  introduction is the text between the level-one title and the first
  level-two heading.
- **Label clash.** The tool's own output labels the group heading as
  "subject:". For example,
  `… — subject: Reading and maintaining explanations — …` appears in the
  partition listing, where the method would call it a group.
- **The design has the answer.** The register / area / optional group /
  subject / internal heading table in `design@knowledge@design-navigation`
  is exactly what an adopter needs. It is not delivered.

**Standard.** `author.md:411–412`: "Bring a term's definition to its first
use." `author.md:395–398`: give the project knowledge or a route to it.

**Consequence.** The instruction "Try entering through a citation halfway
through the collection" (`record.md:264–267`) cannot be carried out without
knowing which command performs a subject lookup. "Keep essential
qualifications within reach on either route" assumes the reader knows what
each route delivers.

**Verification.** I confirmed both tool claims:
- `show` delivers the "Reading map" pointer, the area introduction and the
  group heading, then the subject.
- `partition --bodies` prepends the register opening.

So the claims are accurate. They just cannot be used without the terms.

### 4. Two sections with overlapping headings give different tests for when a common account is warranted (moderate)

**Evidence.** The two headings:

- "When explanations share a premise" (`record.md:316`);
- "Find a home for a shared concern" (`record.md:345`).

They read as near-synonyms in an outline. The tests differ:

- Shared concern asks "who remains responsible for the problem if the
  implementation moves" and keeps "a project's interpretation of
  measurement uncertainty together", pointing back from the display.
- Shared premise asks "what establishes the premise" and creates a common
  account only for costly evidence, policy, or an evolving standard.

**Counterexample.** Is "reflog entries can expire" a shared concern? If the
history and worktree components both use it, the first section suggests a
home in a common parent. Or is it a shared premise to restate in each use,
as the second section suggests? The heading test at `record.md:115–120`
("Can a reader anticipate the answer well enough to choose what to read?")
fails here: neither title says which kind of shared thing it handles.

**Consequence.** Different contributors may apply different tests to the same
case, which produces inconsistent records. Neither section refers to the
other.

**Remaining doubt.** The distinction may be intended: a problem someone owns,
as against a fact several arguments use. If so, a sentence stating it in one
of the sections would settle it.

### 5. The paragraph about the reproducer lost its lead in the latest edit (moderate, introduced by the uncommitted change)

**Evidence.** In the HEAD+diff state before the on-disk change, the paragraph
began "When a project policy supplies the premise, cite it and explain the
local consequence." In the reviewed state it begins "Ask which details could
change without affecting the advice. For example, tell a reviewer…", and later
says "A policy change could affect that advice."

- Which policy is meant is never introduced.
- The instruction to *cite* the policy is gone.

`design@methodology@partition-by-argument` still treats this example as one
where "Repeating why a reproducer might disappear exposes a real dependency
on policy". That dependency is the point of the example, and the paragraph
now leaves it implicit.

The line breaks are also uneven ("For / example, tell a reviewer to save a
reproducer / outside…"), which suggests the edit is still in progress.

**Standard.** `author.md:439–445`: "Restore the lead that identifies who needs
a list or the example that makes a distinction usable."

**Consequence.** An adopter may learn "leave out volatile detail" but not
"cite the policy you depend on". The second lesson is the one connected to
the shared-premise question.

### 6. The two paragraphs on readers needing the same standard concern instructions, not design records (minor)

**Evidence.**
- `record.md:345–350` (evolving standard) and the reproducer paragraph both
  use examples of advice given to reviewers and authors. This sits in a
  section about how design subjects share premises.
- `author.md:262–263` already covers "A writer and reviewer need the same
  standard", with more specific delivery advice: name the method in the
  role, and give a path in the reviewed checkout.
- **No dividing line.** The record.md version does not say how "an evolving
  standard" (one maintained text) differs from "a fact" (restate per use).
  Git's reflog defaults also evolve across versions.

**Consequence.**
- The reader is left unsure whether this guidance applies to design subjects
  at all.
- The overlapping advice in `author.md` can drift apart from it.

### 7. A worked example models a subject boundary that the boundary test would reject (minor)

**Evidence.**
- `record.md:155–181` presents "Which tree should a pre-commit check
  examine?" as one subject. It has an internal heading "Which settings
  should follow the caller?", which covers clearing `GIT_DIR` across
  operations.
- The project's own record keeps these as two subjects:
  `design@git@repository-variables-dropped` and
  `design@git@index-file-variable-kept`.
- The plan says "Someone protecting repository selection from the caller's
  environment can use `design@git@repository-variables-dropped` across
  operations … Try two subjects with a common introduction … The teaching
  example can cross all these boundaries."

**Consequence.** An adopter who imitates the example combines an
independently useful rule into a broader subject, contrary to the
"Independently useful explanation" row. Nothing in the text marks the
example as crossing boundaries for the sake of teaching.

**Remaining doubt.** The word "excerpt" (`record.md:159`) partly signals this.
A single sentence would make the choice explicit.

### 8. The principle's slug now implies the answer the principle rejects (noted; acknowledged in the plan)

The `docs/principles.md` entry is retitled "Keep independently useful
explanations reliable", but keeps `##one-home-for-a-claim`.

`record.md:398–399` says to reconsider a slug that "now implies a false
answer". The plan acknowledges this ("keeps its existing identifier during
the transition"), so this is a tracked departure, not an oversight. It should
not be integrated without either renaming the slug or recording the
departure where readers of the principle will see it.

## What works

- **Citation sentence.** The test ("What could they get wrong if they never
  open the neighbouring subjects?") gives a concrete criterion for complete
  explanations. Both examples show it working in opposite directions.
- **Local qualifications.** "Explain the premise in the terms that make each
  argument clear. Keep the qualifications that could change the conclusion"
  handles the case where two uses need different qualifications of the same
  fact. An example is recovery caring about reachable entries and cleanup
  about unreachable ones.
- **Promise case.** "If cleanup also promises to honour the rewrite tool's
  recovery policy, point to that policy" correctly separates a real
  dependency from a coincidental mention.
- **Introductions and arguments.** "The introduction can still explain the
  conclusion readers need and point to the argument" resolves the obvious
  dilemma between orienting readers and keeping arguments challengeable.

## Counterexamples tried that did not produce findings

- **A decisive qualification that is itself independently useful**, such as
  detached-HEAD reachability, needed by both a cleanup subject and a worktree
  pruner. The boundary table's first two rows both apply. Combining them
  with the shared-premise section (restate locally, own subject for the
  independent question) gives a workable answer, so this is not a
  contradiction. A forward pointer from the boundary section would help.
- **An introduction stating a conclusion whose argument subject later
  changes.** The introduction's citation appears in that subject's incoming
  references, so `show` gives a route. Introductions cannot declare
  `Relies on`, but a citation suffices here.
- **Transitive reliance** ("declare A's reliance on C when it also matters
  independently"). This is consistent with the replacement test, though the
  two are not cross-referenced.

## Coverage and uncertainty

- **Lowest certainty: findings 1 and 2.** They are about how a typical
  reader weighs the table against the prose. I did not test this with
  separate readers or synthetic tasks, as the brief excluded that.
- **Snapshot.** The delivered text was being edited during the review.
  Finding 5 in particular may already be superseded.
- **Not examined:** `investigate.md` and `design.md` beyond terminology
  greps, or the full `author.md` routes for reviewers.
