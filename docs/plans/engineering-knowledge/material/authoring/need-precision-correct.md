# Independent review: precision and discretion in `author.md` and `review.md`

Subject: working-tree changes on `engineering-knowledge` relative to
`745094b77`, as delivered in `.knowledge-architect/handbook/methods/author.md`
("How much can the reader decide?" and "Separate the choices in one
situation") and `.knowledge-architect/handbook/methods/review.md` ("When two
readings seem possible"). I read them as an adopter would. I did not consult
design notes, plans or other review reports.

## Coverage

- Read both methods in full, not only the hunks. Also read `design.md`, the
  first half of `investigate.md`, `references/foundations.md` around its own
  "When two readings seem possible" paragraph, and `roles/general.md`.
  Searched the handbook for "precision", "discretion" and "delegat".
- Compared the published files with the bundle sources. They differ only
  in link schemes, `{{command}}`/fragment substitution, `%%` notes and the
  project addition. The new prose is identical. Changelog entries exist in
  both changelogs and match the content.
- Tried the examples against the methods' own tests (the two-readings test,
  "Identify the occasion", line 191 of `author.md`). Applied them to one
  nearby case: a review that finds a defect in a calculation the plan meant
  to optimise. I also tried "Prefer a closing examination", from `review.md`,
  and AGENTS.md's "every contribution" against the new review table.
- Not examined: how `cargo klarch operation start` assembles a reviewer's
  brief. So I can't confirm whether a managed reviewer of instructions
  actually receives the new `review.md` section (see finding 3). I didn't
  run any gates or generation.

## Overall assessment

Both additions target a real gap. The old one-line distinction in
`review.md` ("an ambiguity about the obligation" against "two legitimate
ways of meeting it") is now a usable technique. "Hold the circumstances
fixed… try an alternative one of them might think forbidden" is the
strongest new tool: it brings out a difference in what readers think they
owe even when they currently act the same way. The author-side triple
(settled / judged / unresolved) and "Silence alone cannot establish that a
choice was delegated" are sound and fit `design.md`'s "explicit
delegation".

The most important defects are in the examples. Adopters are most likely
to copy them, and in three places they teach something the prose doesn't
intend.

## Findings, most consequential first

### 1. The 2×2 table equates naming a technique with removing the reader's choice (author.md:207–210)

The columns are "Author chooses the technique" and "Reader chooses the
technique". The precise author-side example is "For any change to the
convergence criterion, ask a numerical analyst to examine the stopping
condition." Three pages of the same method say otherwise:

- `author.md:191`: "A recommendation to find a specialist leaves the
  choice open."
- `author.md:173–176` and the handbook-wide convention (AGENTS.md's
  essential responsibility / guidance / capability table): whether a named
  action binds the reader depends on whether it's an essential
  responsibility, not on how specifically it's worded.

So the table mixes two independent axes: how *specifically* the text
names a technique, and how far it *binds* the reader. The vague
author-side cell carries a force marker ("Always…"). The precise one
doesn't, so in a guidance section an adopter's reader would take it as a
recommendation.

**The example fails the new review test.** Apply `review.md`'s
two-readings test to the "precise" cell. One reader thinks the numerical
analyst is required. Another thinks they're recommended. One reader would
accept a numerically competent physicist. Another wouldn't, because the
text names a role, not a competence. That is exactly the "Ambiguous
responsibility" row of `review.md:112`. The method holds the example up as
precise, and the companion method would flag it.

**Consequence.** Adopters learn that writing a technique specifically
makes it the author's choice. Some will write specific guidance and
believe they've bound the reader; their readers, following the handbook
convention, treat it as optional. Others will avoid specific help for
fear of removing latitude, which is the opposite of what the section's
third sentence wants ("You can give detailed help with a choice and still
leave it open").

**Repair room.** One option is to relabel the columns by force (e.g.
"Required" / "Left to the reader"). Another is to keep them and give the
precise author-side cell an explicit binding form with its reason, as
line 190 already describes ("identify those calculations and explain the
need for that expertise"). Either way, say what the reader may substitute
(a role, or a demonstrated competence).

### 2. The defect example files a contested scope change under "settled" (author.md:219–227)

The scenario: the plan was to optimise a calculation and assumed the
existing result as the test reference. A reviewer finds the calculation
sometimes wrong. The table says:

- Settled: "Establish that the optimised calculation is correct. Matching
  a known error cannot establish that."
- Unresolved: "Must existing users be able to reproduce earlier published
  results?"

The settled row depends on the answer to the unresolved row. If users
must reproduce published results, the obligation may well be "reproduce
the existing output", possibly alongside a corrected mode, and matching
the known error is exactly what's needed. The original undertaking was an
optimisation, presumably behaviour-preserving. Turning it into "make it
correct" changes the commitment. `design.md` ("Preserve current
commitments until the owner changes them") and `author.md:151–152` ("Keep
the commitment in force until the owner changes it") both reserve that
change for the owner. `review.md:180–182` also treats a defect found on
the way as something to weigh (issue vs critical path), not as an
automatic expansion of scope.

**Consequence.** This is the case the section exists to teach: a review
uncovers an unexpected defect that invalidates a premise. Yet the worked
answer models an author deciding a scope question unilaterally and
presenting it as settled. An adopter copying the pattern would write
briefs that order the fix and leave the compatibility question as an
aside.

**What would hold.** What is actually settled is narrower and
independent of the open question: the existing output can no longer serve
as evidence of *correctness*. Whatever the obligation turns out to be, a
test oracle must not take the old output as ground truth for correctness.
What the optimised code must produce (corrected output, old output, or
both) is the unresolved row. Placing it there would also show the
dependency between rows that the "Try changing a premise" paragraph is
about.

### 3. The new `review.md` section is cut off from its pointer and mixes two occasions (review.md:70–71, 99–127)

- `review.md:70–71`: "If the reviewer receives only a role and an
  assignment, point them to this section for ways to examine the
  passage." "This section" is the h3 "Reviewing instructions for agents".
  The new material is a *sibling* h3, so it falls outside the section the
  pointer names. A main session following the pointer literally, or a
  reviewer who stops at the next heading, misses the technique the change
  adds. I couldn't verify what a managed reviewer's generated brief
  contains, so this is a plausible loss, not a demonstrated one.
- Both h3s sit under "## Give readers a clear starting point", which is
  about preparing a review. The nesting is pre-existing, but the new
  section is about carrying out a review and makes the mismatch larger.
- The final paragraph ("If two requirements appear incompatible…") is a
  different occasion: two requirements in conflict, not one text with two
  readings. A reviewer looking for guidance on conflicts wouldn't look
  under "When two readings seem possible". `author.md:12–27` and `:125–127`
  cover conflicts from the author's side. Neither points here.
- `references/foundations.md:70–76` has a paragraph with the same lead,
  "When two readings seem possible", and a different, lighter procedure
  (recover intent, separate a mechanism, recognise deliberate discretion,
  ask the owner). For a change to foundations made through instructions,
  the reader gets two non-identical procedures under the same words, with
  no cross-reference. They don't contradict each other, so this is low
  severity. But "recognizing deliberate discretion" there and "Legitimate
  discretion" here could usefully share a reference.

### 4. "Difference of judgement" has no exit when the evidence doesn't settle it (review.md:114, 117–121)

The user's question was whether a reviewer can tell different
interpretations from legitimate choices and genuine disagreements over
evidence. The table separates the first two well. The third row conflates
two things:

- a disagreement over *facts* (does this reviewer have the expertise?),
  which "examine… the evidence of expertise" can resolve; and
- a disagreement that *survives* full evidence because competent people
  weigh the risks differently.

The row's direction ("Examine the risks… Identify any consequential
gap") only covers the first. It says nothing about what the second means
for the *instruction* under review. It might be legitimate discretion
after all, or a choice "clear yet poorly supported" (the paragraph at
117–121, which gives the right exit but isn't linked to this row), or a
question for the owner. "Identify any consequential gap" also doesn't say
whether the gap is in the work reviewed or in the text. A reviewer of
instructions can drift into judging the underlying calculation review
instead of the passage.

**Nearby case tried.** "Prefer a closing examination after consequential
findings and repairs" (`review.md:163`) together with "Verify
straightforward repairs directly" (`review.md:187`). Two readers disagree
whether a given repair is straightforward. Both readings are permitted,
the evidence is shared, and they still differ. The table leaves the
reviewer to infer from the following paragraph whether to recommend
better support (e.g. what makes a repair substantive) or nothing.

### 5. The "precise, reader chooses" exemplar omits the occasion (author.md:204, 210, 212–215)

The scenario says the project "*sometimes* wants a specialist". The
precise author-side cell names the occasion ("For any change to the
convergence criterion"). The precise reader-side cell doesn't: "Decide
which expertise to seek by tracing what the change can affect." That
presupposes some specialist is always sought. It doesn't say whether
tracing can conclude that none is needed. The paragraph after lists the
latitude (both kinds, or another risk) but not that one.

That is the boundary the definition of **precision** says the text should
locate, and the one `author.md`'s first essential responsibility
("Identify the occasion") requires. **Consequence:** adopters may read
precision as "give helpful examples of considerations" rather than "say
where the choice begins and ends". Sentence three ("detailed help…")
encourages that reading.

### 6. Duty direction in the "Missing design decision" row (review.md:115)

"Raise the open question with the person who can settle it." For a
managed reviewer this conflicts in spirit with AGENTS.md and
`author.md:23–24` ("Workers raise it with the main session"). It also
blurs `review.md:183–185` ("Reviewers advise… The main session can
resolve…"). A main session will read it correctly. A worker reviewer has
no route to the owner and may either over-reach in tone or think the duty
was discharged by mentioning it. Adding "(as a worker, report it to the
main session)" would match the existing pattern. The row's example
("external certification") also doesn't show *two readings*. It
introduces a fresh concept, so a reviewer can't see how this category
shows up when readings diverge. A version continuing the specialist
example (no one has decided which calculations need a specialist) would
show the link to row 1. As it stands, the overlap between "ambiguous
responsibility" and "missing decision" goes unmentioned, while
`author.md:227` handles it explicitly ("If the project has yet to decide…").

### 7. The new section has no slot for a clear text whose premise has failed

The review taxonomy is about divergent readings. The case in finding 2,
a clear instruction overtaken by a discovered defect, isn't a two-readings
case. A reviewer would have to force it into "Missing design decision".
The author side covers it ("Try changing a premise behind your suggested
technique"), and `review.md:75` ("Vary a condition…") partly covers it on
the review side. Whether it needs its own row is a judgement call. I
mention it because this is the scenario the review brief asked me to try,
and the review section's own frame doesn't name it.

### 8. Smaller points

- **Term collision.** "Precision" is now a defined term in `author.md`,
  bolded at line 200. The same file uses it in the numeric sense at line
  267 ("A precision change can be harmless for display…"). The running
  example is numerical (convergence, numerical accuracy). In a scientific
  project "Precise" next to "numerical accuracy" will be misread at least
  once. Consider a different term, or don't present it as a defined term.
- **Open-ended imperative in guidance.** "Tell them how to recognise when
  the technique stops serving its purpose" (`author.md:230–231`) has no
  qualifier. Read with no sense of proportion, it attaches a "when this
  stops working" clause to every suggested technique. The method's own
  cost section (`author.md:133–152`) warns against that. "When a premise
  is likely to change…" would keep it proportionate.
- **Lost nuance from the old text.** The old line asked "whether *both*
  [techniques] could achieve the required result". The legitimate-discretion
  row now checks only "the chosen reviewer". It's minor, but checking
  both choices is what shows the discretion is legitimate, not just that
  this instance passed.
- **"Before requesting a wording change, show the competing readings"**
  (`review.md:117`) works for ambiguity. It fits text that is vague
  without being ambiguous less well ("Choose a suitable review" may yield
  no reading at all). The "or the quality of the decision" clause and the
  next sentences cover this, so it's only noted.
- **Pointer from "Silence".** "use design to decide who should settle it"
  (`author.md:236–237`) leads to `design.md`'s table, which is about the
  session against the owner. Whether to leave a choice to *future readers*
  is only addressed at `design.md:152–154` ("Settle those choices before
  delegation"). It's workable, but the reader has to make the connection
  themselves. The silence principle also helps a worker facing silent
  instructions, and it lives only in the authoring method, which workers
  may not receive. Whether it belongs in `design.md` too is a judgement.

## Latitude

I found no useful latitude removed. The review section explicitly protects
legitimate preference ("A different preference alone gives no reason to
change the instruction"). The author section explicitly prefers
non-exhaustive examples. The latitude risk runs the other way, through
findings 1 and 5: adopters may misjudge what their own wording binds.

## Uncertainties

- Finding 3's practical impact depends on how reviewer briefs are
  assembled, which I didn't trace.
- Findings 2 and 4 involve judgements about what the authors meant the
  example to show. I tested them against other passages of the same
  methods, not against the design notes, which I was asked not to read.
- I didn't test how the bundle renders `%%` notes, and assumed they're
  stripped for adopters.
