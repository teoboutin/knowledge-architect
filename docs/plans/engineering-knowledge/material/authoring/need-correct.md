# Independent review: author.md and review.md changes (working tree vs 5903869bc)

Subject: uncommitted working-tree changes on `engineering-knowledge` to
`.knowledge-architect/handbook/methods/author.md` (new section "What would
help the reader?" with four subsections, lines 29–126) and
`.knowledge-architect/handbook/methods/review.md` (new "Judging the
proposal" paragraphs, lines 68–75), with matching bundle sources and
changelog entries.

## Verdict

The change is sound in direction and mostly usable as delivered. An adopting
author can add an optional technique, judge a removal and challenge a rule
with what they receive. The text separates observation from explanation
and says explicitly that the questions need no written assessment. I found
no defect that defeats the purpose. There are two moderate weaknesses worth
repairing before integration (F1, F2). The rest are low-severity weaknesses
or nits. Some of these are defensible choices, and I mark them as such.

## How I examined it

- Starting point: the root `AGENTS.md` method index → `methods/author.md`
  (the description is unchanged: "proposing, writing or reviewing agent
  instructions … changes arising from audits or retrospectives") and
  `methods/review.md` → "Reviewing instructions for agents".
- Compared the published handbook with the bundle sources
  (`crates/methodology/src/handbook/bundle/{author,review}.md`). The only
  differences are the expected ones: `%%` maintainer notes, `handbook:`
  links, `{{command}}`, `{{fragment:…}}` and the local `standards`
  addition. The new prose is identical, so adopters receive the same text.
- Read the unchanged material the new text interacts with:
  the rest of author.md, all of review.md, `references/retrospective.md`,
  `references/audit.md`, `references/handbook.md`, the leads of
  `methods/design.md` and `methods/investigate.md`, `roles/general.md`,
  and the subject definition in `methods/record.md`.
- I worked through four scenarios from the assignment: (a) adding an
  optional technique, (b) diagnosing a missed responsibility, (c) removing
  obsolete advice and (d) challenging a rule. I also read the text once as
  an author and once as a reviewer, looking for ambiguity.
- Not done (per assignment): design notes and earlier reviews, including
  the design subjects cited by the `%%` notes; gate runs; generation;
  external research; dispatch. I did not read the other roles, `implement`
  or `plan` in full.

## Scenario results

| Scenario | Result |
| --- | --- |
| (a) Add an optional technique (e.g. "when a test may miss the feared fault, try a mutation") | **Works.** "You can offer a useful technique before anyone has failed for lack of it" (l.33–34), "Teach a technique" (l.102), the cost section (l.111–126) and the unchanged guidance/essential split (l.145–170) all lead to the same result: offer it as guidance with an example, delivered with a pointer. |
| (b) Diagnose a missed responsibility | **Mostly works.** The table separates explanations well, and l.91–94 explicitly warns against inferring a cause from a missing edit. Weakness: delivery failure and the means of telling the explanations apart (F2). |
| (c) Remove obsolete or redundant advice | **Works with friction.** The removal test (l.52–72) and the "belongs elsewhere" example (l.46–50) help. The cost test is framed around proposals rather than existing burdens (F5). The comparison basis is narrower than the route a reader actually takes (F3). |
| (d) Challenge an existing rule | **Works.** The "Require an action" row (l.104) and the cost scaling (l.119–120) give a challenger the right arguments. Who decides is left to other methods (F6, a reasonable choice). |

## Findings

### F1 (moderate, ambiguity for both author and reviewer): where the author's support goes, and when the reviewer sees it

`author.md` l.36–38 says the questions "require no written assessment of
each passage". The next table (l.96–104, "What supports the proposal?")
asks the author to "show two plausible readings", "describe the
observation separately from your explanation", "trace how it could
happen… why the precaution is proportionate". It does not say to whom or
where this is shown. Meanwhile `review.md` l.46–48 tells the preparer to
let reviewers "form an initial assessment before hearing the author's case".
L.50–52 says explanations belonging to the result should live in the result.

Decisions this can produce:

- *Author:* writes a supporting case into the commit message or brief and
  reads it as satisfying the method. Alternatively, writes nothing and
  reads l.38 as an exemption from supporting the proposal at all. Both
  readings are plausible.
- *Reviewer preparer:* passes the author's whole case, including the
  causal explanation, to the reviewer. This anchors the reviewer, which is
  what review.md l.47–48 tries to prevent. Alternatively, the preparer
  withholds the observation as well. Then the reviewer cannot judge **need**
  for a "difficulty seen in practice", which review.md l.68–69 now asks
  them to judge.

The text already has the right distinction (observation vs explanation,
l.101). It only needs to connect it to the review handoff. For example, it
could say that observations go to the reviewer as routes to evidence and
the author's explanation follows the reviewer's first assessment. It should
also say whether lasting reasons belong in the project record. Consequence
if left: reviews of instruction changes vary in what reviewers receive, and
the independence review.md protects can be lost silently.

### F2 (moderate): diagnosis table omits delivery failure and the evidence that separates explanations

"What explains a difficulty?" (l.74–94) begins "trace what the contributor
received and what they did", which is right. But every row in the table
describes a deficit in the reader (knowledge, activation, interpretation,
capability, conformance). None covers the case where the instruction or
pointer never reached that reader. A worker can receive a brief without
the dispatching method, which unchanged l.137–139 calls out. A project
addition can arrive at the end of a method, after the choice (l.141–143).

Credible failure: a worker dispatched with only a role misses a project
rule. An author classifies this as **Knowledge** ("did they know the
subject existed?") and applies that row's response: "point to it where the
relevant code is maintained". The repair adds a pointer that the next
brief-only worker also never receives. The real gap is in the brief.

The technique that would distinguish these explanations already exists,
but 120 lines later in unrelated context: l.199 "compare its actual brief
with the published role". Session evidence is available through `journal
transcript` and `journal list`, which review.md and investigate.md
mention. The new section points to neither. L.91–93 says to state "what
would distinguish it from the alternatives" but does not give the author a
means of observing what the contributor received.

Suggested direction (the owner's choice): add a delivery row, or point
from the section to the brief-versus-role comparison and the journal
commands. Consequence if left: misdiagnoses steer repairs toward adding
text, which the section itself warns against (l.89, l.93–94).

### F3 (low–moderate): removal test compares against "surrounding material", not everything the reader receives

The Contribution row (l.43) defines contribution against "everything the
reader already receives". The removal test (l.54) instead says "try
reading the surrounding material with the passage removed". For a passage
in a shared method, the surrounding material differs by route. A
main-session reader sees the assembled method plus `AGENTS.md`. A worker
sees its brief and role. A local addition can duplicate the passage.

Credible failure: an author removes a method passage because the local
introduction repeats it, then checks that "nothing is lost" by rereading
the method. Brief-only workers still lose it. In the opposite direction,
an author keeps a duplicate because the method alone seems to need it. The
unchanged "trace both routes" paragraph (l.136–139) covers *moving*
instructions but is not connected to the removal test. One clause at l.54
("…from each route a reader takes to it") would fix this.

### F4 (nit / reasonable choice): the same lead-and-list point now appears three times

- author.md l.69–70: "Removing the lead might preserve every action while losing who should take them."
- author.md l.249–253 (unchanged "What survives an edit?"): "Restore the lead that identifies who needs a list…"
- review.md l.73–75 (new): "Look for a condition, reason or example that made the advice usable."

The review.md copy is justified because reviewers may receive only that
section (l.65–66). The two author.md passages address nearly the same
occasion (removing vs shortening) without referring to each other. The
cost section's own "Expression" test (l.125–126) argues for merging them
or adding a cross-reference. This is a defensible choice, not a defect.

### F5 (low): the cost test is framed for new proposals, not for keeping existing burdens

The lead says the questions help with "decisions about what to keep"
(l.36–37). But the cost subsection is titled "What will the change cost
each time?" and scales by "the more work *a proposal* imposes" (l.119).
Someone auditing an existing per-edit obligation can read this as applying
only to additions. That creates an asymmetry: removals must show nothing
is lost (l.52–72), while existing rules never have to justify their
recurring cost. The mutation-testing example (l.113–117) describes an
existing burden, which helps, but the framing does not. `audit.md` asks
"What can safely disappear?" without pointing here. Consequence: obsolete
but burdensome requirements are harder to remove than to add. This is
low because a careful reader will generalise.

### F6 (low / reasonable choice): owner authority is implicit in the cost and diagnosis guidance

"The stronger the case it needs" (l.120) does not say who must be
convinced. "Leaving the matter to judgement" (l.94) is a listed response,
but turning an essential responsibility into judgement changes a
commitment. `design.md` says that belongs to the owner ("Preserve current
commitments until the owner changes them"). An agent reading only
author.md could (i) resist an owner's deliberate request for a burdensome
local rule by demanding a case, or (ii) quietly demote a responsibility to
guidance as a "repair". The method's own fifth essential responsibility
(l.23–27) and AGENTS.md ("read design … before any change") mostly prevent
this. I record it as a reasonable reliance on unchanged material. A
half-sentence would make it explicit, for example: "present the cost to
the owner; changing a responsibility is their decision".

### F7 (nit): garden-path sentence (l.48–49)

"preserve the affected behaviour and how to tell when the workaround can
go in the relevant design subject" can be parsed as "when the workaround
can go into the design subject". The intended reading is "preserve … in the
relevant design subject" and "can go" means "can be removed". Reordering
fixes it: "preserve in the relevant design subject the affected behaviour
and how to tell when the workaround can be removed". Also, "design subject"
appears twice in the new text without a route to `record.md`, where
"subject" is defined (l.61). Authors of worker briefs in adopting projects
may not know the term.

### F8 (nit): vocabulary drift between the three new tables and the next heading

- The removal table uses **Recognition** (l.61). The diagnosis table uses
  **Activation** (l.86) for what appears to be the same concept. An author
  mapping a diagnosed gap to the contribution that fills it has to
  translate.
- The **Delivery** row (l.44) is about who needs a passage and when. The
  next section, "When will the reader recognise the need?" (l.128), *is*
  the detailed delivery guidance, yet its heading uses "need", which the
  new table defines differently (l.42). There is no pointer between them.

## Things checked that hold up

- Discretion is explicit: "Use them where the choice is difficult. They
  require no written assessment" (l.37–38). No new obligation is hidden in
  guidance, and the essential-responsibilities list is unchanged.
- Observation and conjecture are separated in three places (l.91–93,
  l.101, l.106–109). The claim about the limits of a single worker run
  (l.107–109) is well calibrated.
- Need, contribution, delivery and recurring burden are each addressed
  without paperwork. The cost scaling (work × reach × alternatives ruled
  out) gives a usable reason to choose a lighter form.
- `review.md` "Judging the proposal" is placed correctly (after
  preparation, before examination) and is reachable by a role-only
  reviewer through l.65–66. "A case where the advice helps and another
  where following it as a rule makes the work worse" is a good adversarial
  probe.
- The bundle and handbook prose match. Both changelog entries accurately
  describe the change.
- Consistent with `retrospective.md` ("Try removing a requirement,
  improving discovery, offering an example or automating mechanical work")
  and with the unchanged "What must the reader do?" section.

## Uncertainties

- I did not read the design subjects cited by the `%%` notes
  (`value-of-guidance`, `instruction-admission`, `evidence-scope`). F1, F5
  or F6 may already be settled there. The question is whether the
  delivered text conveys that settlement to an adopter, and I judged only
  that.
- Severity for F2 and F3 depends on how often adopters dispatch brief-only
  workers. I assumed this is common, because review.md and investigate.md
  both describe it.
- I did not exercise the text with a real author. The scenarios are my own
  walk-throughs, so they show plausible failures, not observed ones.
