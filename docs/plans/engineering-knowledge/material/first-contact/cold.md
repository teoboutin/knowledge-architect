# Cold review of first contact

Subject: engineering-knowledge at `fd1a226df`, compared with `25a993f02`.
Intermediate review. I found no blocker to continuing. There are three
gaps worth settling before integration, one stale-pointer repair and one
optional improvement.

## Overall judgement

The entry page works. From AGENTS.md alone I could say why the record
matters, look up a goal or design subject, pick a nested component, find
its shared rationale in the parent and explain what `check` cannot
establish. The weak points are at the edges of the lookup table. It
names a kind of knowledge without a place to find it, and it assumes the
reader already knows which component owns a symptom.

## Findings

### 1. The table offers no starting point for existing evidence

Medium. High confidence in the behaviour, moderate in how often it bites.
Introduced in this range.

`AGENTS.md:84` answers "What did someone observe, measure or report?"
with "The explanation using the evidence or a survey it cites". That only
helps a reader who already holds the explanation. The reader asking
"has anyone already established what this instrument writes?" is sent to
the thing they are looking for. Lines 74-75 promise a usual path or a
register citation, and this row has neither.

- Here the answer exists. `.knowledge-architect/guide.md:48` gives
  `docs/grounding/<subject>.md` in the owning component, and 19 such files
  are tracked. The guide row covers findings read outside the project.
- An adopting project gets no equivalent. A search of the shared handbook
  for "grounding" and "survey" finds definitions and no location.
  `record.md:59` and `record.md:356` ask contributors to preserve costly
  findings and point to them, without saying where.
- In a scratch project I added `docs/grounding/instrument.md` with no
  incoming citation. `check` passed, `anchors` did not list it, and the
  only way to `show` it was to know its path already.

Consequence: two contributors can choose different places, and a later
one repeats the investigation because nothing suggests where to look.
This is the loss the introduction sets out to prevent.

Contrary evidence: a cited survey is reachable from its use, and evidence
stated inside a design subject needs no separate home. The row is right
for those cases. I found no recorded decision to leave the home open. I
did not read the plan, which may contain one.

Recommendation: decide whether shared guidance suggests a conventional
place. If so, name it in the table and in record.md. If the choice is
left to each project, say so in the row, suggest a text search, and have
handbook.md ask adopters to name their location. No new register is needed.

### 2. A diagnosis starting from a symptom has no route to issues in other components

Medium to low. High confidence in the facts. The loss predates the range,
but the new table now shapes this route.

`AGENTS.md:74-76` and `:86` start issue lookup from a component.
`investigate.md:85` says only "Check issues for known limits". A symptom
often does not reveal its owner. I tried "a reader took a truncated
listing for the whole result". The map suggests `query`, which holds one
relevant issue. A second, a defect, is under `orchestration`.
`cargo klarch issues truncated` returns that defect immediately.

- The only delivered mention of `issues` is in `setup.md`, in a passage
  about migrating register listings. `--help` also lists it.
- `show 'register@*@issue'` gives counts per component, not titles.
- Earlier guidance told readers to run `issues` across every anchor before
  a diagnosis. Commit `05d4d8ffb` removed it, before this range.
- `guide.md:66` still says "Before diagnosing anything as a problem, run
  also:", with nothing left for "also" to refer to.
- `crates/knowledge/query/docs/open-issues/the-issue-listing-exceeds-one-tool-result.md:6`
  still states the removed instruction as current. Someone taking up that
  small change would misjudge its urgency.

Limits: the filter matches ids and titles only, so an empty result proves
little. The full listing here is about 80 kB. Restoring a mandatory full
read would be a poor repair.

Recommendation: in investigate.md, offer `issues <word>` as a technique
when the owning component is unknown, with that limit. Repair the guide
sentence and the issue's premise.

### 3. An adopting project can have an entry page that never says what the project is

Medium to low. High confidence in the behaviour. The empty source predates
the range; the conflicting guidance is new.

`klarch init` followed by `check` reports "PASSED: no findings". The
resulting AGENTS.md opens with "Working with knowledge-architect", and its
map is the single line `adopt  .`. No line says what the project does or
that this is missing.

- `setup.md:29` says "The project introduction explains the root".
  `project-knowledge.md:314` assigns it the same role.
- `handbook.md:20-21` says the introduction "can stay empty if the
  assembled page already gives readers what they need". On purpose and
  users it never can, because the map omits the root's description.
- Every other component must have a description. Removing one makes
  `check` fail. The root alone is silently exempt.

In that page the only concrete domain is the measurement importer. It is
introduced with "Imagine", but `AGENTS.md:68` and `:89` later say "the
importer" as if it were a component. A reader arriving at the table by
search could take it for one. That last point is a risk I infer.

Contrary evidence: setup.md does point adopters to the handbook guide,
which asks who depends on the software. A careful adopter will fill it in.

Recommendation: say that the introduction should at least state purpose
and users. Have `init` print that as a next step. A failing check would be
disproportionate for a new project. At `:89`, "In the importer example"
would remove the ambiguity.

### 4. Two directions still point to the component table this range removed

Low. Confirmed. Introduced in this range.

- `.knowledge-architect/development.md:53` tells someone adding a crate to
  check "the Component table in the project guide". It is gone.
- `README.md:103` links "Each component" to guide.md, which now sends the
  reader on to AGENTS.md.

`check` passes because the paths still resolve. Point both to the map. In
development.md, ask whether the new description distinguishes the crate
from its neighbours.

### 5. Optional: `anchors` breaks its own tree

Low. Register rows are printed at a fixed indent between connector lines
(`crates/knowledge/query/src/anchors.rs`, the final `outln!`). Under
`│  ├─ check`, the `design` row sits left of its owner. Full paths keep it
usable. Carrying the tree prefix onto those rows would show ownership.

## What I tried

| Task | Result |
| --- | --- |
| Diagnosis without an edit: `journal search` refuses in this session | Resolved by map, then `journal` records, then source. Both Claude and Codex session variables are set here, and `journal.rs:20-24` accepts exactly one. With the Codex variables unset it runs. The refusal is sound; its message does not name the ambiguity. An unusual nested setup, so not a finding. |
| Small change in a nested component: the listing and tree output in `query` | The map, the `query` register and the link to `design@knowledge@project-map` gave the intent quickly. The parent route worked as taught. |
| Lookup from a comment | The `design@` citation in `anchors.rs` opened the subject with its introduction and incoming references. `path@` citations, also common in comments, work in `show` although the AGENTS.md table omits them. |
| Mistyped lookup, `register@knowledge/query@design` | The error listed valid anchors. The map's "use the name before the path" prevents it. |
| Fresh adoption | All five project-level register lookups succeeded on empty homes. Nested components appeared correctly in the map. An ordinary directory in between created no false parent. |
| Migration from bare component strings | With a missing design home, `check` reported that first and withheld later phases. After I supplied it and a description, `check` passed. |

`cargo klarch check` passes on the subject.

## Challenges that did not become findings

- **Containment as a lead.** It could mislead where related components are
  not nested. The text says "may" and investigate.md also teaches
  following behaviour across boundaries. Sufficient.
- **The repeated importer example.** It could teach rote preservation. The
  text varies it with a second instrument whose convention differs, and
  architecture.md now shows a case where dropping a format is right.
- **Reading cost.** The three methods required before any change total
  about 8,750 words, the same three as before this range. For a one-line
  repair that is heavy. The changelog shows the requirement is deliberate
  and reuse is allowed, so I report the cost and not a defect. I have no
  evidence on whether readers comply.
- **The new authoring section on forms.** Clear and usable. Finding 1 is
  an instance of its own test: the evidence row fits its column least well.

## Scope and gaps

Read in full: AGENTS.md, guide, development, the investigate, design,
record, implement, author and review methods, the setup and handbook
references, and the cold and searcher roles. Read in part: the knowledge,
query and methodology design, the introduction source, `project_map.rs`,
`anchors.rs` and the handbook diff.

Not examined: the author's plan and discussion (only their titles and
isolated search hits appeared), crate relocation, managed worker briefs as
delivered, `init --rust`, Windows, and the full test suite. I am one reader
on one harness and already knew the review's focus, so this shows the
routes can work and not how reliably newcomers take them.

Scratch projects remain in `target/arrival-review/adopt` and
`target/arrival-review/up`. `adopt` was left failing `check` on purpose,
after I removed a description.
