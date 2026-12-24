# Examples in Authoring: what to protect, adapt and move

**Subject:** revision `838845287`. Line numbers refer to the published `.knowledge-architect/handbook/methods/author.md` ("A" below). The authored source is `crates/knowledge/methodology/src/handbook/bundle/author.md`, a few lines longer because of its `%%` comments.

## Conclusions

1. **Keep most of the examples.** The strongest hold one situation fixed and change one thing, or show an author editing a draft. Cutting those for length would remove what makes the chapter usable.
2. **One example gives the wrong diagnosis (demonstrated).** The handbook-generation example at A:424 misses both silent ways I found to lose an edit. Repair it first.
3. **One explanation of delivery is incomplete (demonstrated).** A:198–210 says a method's description reaches readers through AGENTS.md. Every published worker role carries the catalogue too.
4. **Condense one passage.** "Try both relationships" (A:230–253) sends the reader into two long chapters for a lesson mostly taught nearby.
5. **Four small wording changes** would remove misleading or insider cues.

I would not remove any other table or example on the present evidence.

## Protect

| Passage | What it gives an author | Strongest contrary evidence |
| --- | --- | --- |
| **Rewriting "make the new results match"** (A:359–389) | The only complete path from draft, through settled, open and unresolved choices, to finished wording. The changed policy at A:387 stops readers concluding that comparing versions is always optional. | It is the longest section (about 2.3 KB). An earlier version filed a contested scope change as "settled" (`need-precision-correct.md`, finding 2). The current text fixes this by stipulating the policy first, so keep "Suppose you investigate and establish". |
| **Vague/precise against required/chosen** (A:349–357) | Shows that detail and obligation vary independently. All four cells concern one change. | An earlier version confused naming a technique with requiring it (same report, finding 1). The present column headings and "must"/"may" repair that. |
| **Outcome, criterion, warning, method, example** (A:407–418) | Shows why "make it testable" can leave a reader stuck. | Architecture works through the same idea. Its reader is designing code and this one is judging instructions, so both have a use. |
| **Five explanations for one untouched design subject** (A:83–106) | Keeping the observation constant makes the explanations comparable. It also starts by asking whether anything was wrong. | The table has no delivery row. The paragraph above it covers delivery, so the two must stay together. |
| **"If a check fails…"** (A:502–507) | A compact ambiguity with its repair. | It also appears in the prose reference, and an earlier study questioned that (`material/across/example.md`). A reader sent to Authoring alone still needs it. The duplication is cheap and deliberate. |
| **"When does it leave the record?" applied to a goal** (A:491–498) | Shows a form inventing a false rule. | The origin is the owner's recollection, with no measured frequency (`design@knowledge@presentation-and-meaning`). |
| **"Skip investigation when a reviewer…"** (A:541–550) | An instruction can survive word for word and lose its effect. | It looks like a repeat of the example just above. The source comment explicitly asks editors to keep it. |
| **Retired Git commands** (A:563–566) and **saving output before release** (A:468–470) | Each shows a consequence that a list of steps hides. | None found beyond length. |

Two short cases also deserve their space:

- **The stale upstream status** (A:49–53) shows that "wrong place" differs from "worthless".
- **"When you doubt the tests"** (A:163–167) shows a trigger the reader cannot recognise beside one they can.

## Repair

### 1. The generation example (A:424), high confidence

The text says: "If the edit is missing, check which source `methodology.toml` names." I tried three cases in the disposable checkout:

| What the author did | Result | Does the advice help? |
| --- | --- | --- |
| Added a source without declaring it | `generate` exits 2 and names the undeclared file | Not needed. The tool explains it. |
| Edited the published page directly | `generate` prints `rewritten` and the edit is gone | No |
| Declared a fragment that nothing includes | `generate` and `check` succeed, and the text appears nowhere | No. `methodology.toml` does name the source. |

This row is meant to model "how to perform it and interpret the result", so authors may copy its shape. Suggested wording:

> After editing a handbook source, run `cargo klarch generate` and read the published passage. If the edit is missing, check whether you changed the published page instead of its source. For a fragment, check that a page includes it.

Keep `{{command}}` in the authored source. The product risk to direct edits is already recorded in `issue@check@handbook-edit-before-regeneration`.

This also supports one general sentence in "Would an example help here?" (A:434): **"Try any command or claim in the example from where the reader starts."** The earlier study proposed a whole section on failed examples. One sentence would cover this case.

### 2. Who receives the catalogue (A:198–210), high confidence

- A:201 names only "the AGENTS.md catalogue". A:209 then says a worker "needs the lead in one of those places", which is hard to resolve.
- All eleven published roles list the shared methods. My own brief also listed this project's local reference. The handbook reference says the generator does this for methods and references.
- An author could therefore duplicate a lead that workers already have, or assume the design-method addition reaches them.

Suggested replacement for the last two sentences:

> A worker sees the description in its role's catalogue. It sees an addition to the design method only if it opens that method. If the lead must arrive sooner, put it in the role or assignment.

Keep the specification example itself. It is the best account of combining and ordering methods, and earlier reviews improved it.

## Condense or move

### "Try both relationships" (A:230–253), moderate confidence

- **Cost:** about 1.3 KB, plus a search through Design (31 KB) and Recording (28 KB) with no section named. The relevant passages are one paragraph in each.
- **Overlap:** the specification case already shows combination, dependency and return. A:285 already says a designer recognises a shared concern while a record maintainer decides where to explain it.
- **Unique contribution:** one case can raise a different question in each chapter.

Possible replacement, placed after A:228:

> Follow one case through your chapters and notice where the reader's question changes. Someone asked to show more digits first asks what precision the input supports. Once that is settled, a maintainer asks where to explain it so that import, calculation and display agree. Give each chapter the part that answers its reader's question. If several chapters need revision, [planning](../methods/plan.md) can help coordinate the edits.

**Strongest contrary evidence:** the plan says to "Keep the measurement example connected across design, recording and authoring" (`docs/plans/engineering-knowledge/authoring.md:336`). The replacement keeps that connection but drops the tour. If the owner values practising on real chapters, keep the passage and name the two sections: "Recognise an emerging area of knowledge" and "Which area and component should hold this explanation?".

This saves roughly 0.8 KB. The chapter is 31.6 KB, above its own 30 KB prompt to look for a split. That prompt is not a limit, and both my direct reads of these large chapters were complete.

## Small adaptations

- **Guidance that reads as a duty (A:327).** The guidance cell says "look for a reviewer who can assess…", an imperative like the responsibility above it. Only the row label marks it optional, and an adopter copying the sentence loses the label. Try: "For a calculation that changes a scientific result, **a reviewer who can assess** the underlying assumptions **may reveal more**." An earlier review found that a real duty had been weakened when it moved into this kind of table (`author-correct-1.md`, finding 1). AGENTS.md now states the review requirement directly.
- **Two meanings of "precision" (A:341 and A:426).** The chapter defines it as clarity, then uses it numerically. An earlier review raised this too. Try "Rounding a value can be harmless for display…".
- **An insider example (A:140–141).** "A trivial registration change" appears to come from registering handbook fragments here. An adopter cannot tell why it is trivial. Try "correcting a package description".
- **An unexplained harm (A:305–306).** "When participation itself was promised…" gives no case. Try: "If the owner was promised a say in the file format, learning of it after release is a loss even if the format works."

## Leave alone unless space is needed

- **The eight contributions (A:63–72).** This table changed nothing in my trial draft, and several cells are terse. "Interpretation" also means something different in the next table. However, it counters a documented pressure: an earlier test discounted text that changed no action, and commit `97b133860` reports deleting a lead for that reason. The plan asks to keep these examples available. If shortened, preserve Understanding, Orientation and Coordination, which that test most easily missed.
- **The presentation table (A:475–483).** The first rows tell experienced writers little. It is shared, short, and answers a real complaint about unrelated duties in one paragraph.

**An open choice.** "Would an example help here?" (A:434–453) teaches variation without showing it. One candidate is: "Correcting a catalogue label and changing a detection limit can each edit one line. Reading the page can settle the first and miss an error in the second." The latest commit put a sensor trial in Test Oracles instead, and the section's own advice favours leaving out unnecessary examples. Try it on a fresh author before adding it.

## Trial with and without examples

I drafted an adopter's addition about changing instrument calibration constants, first using only the chapter's general statements, then with its examples.

| Draft from general statements | Change prompted by an example |
| --- | --- |
| "When unsure about a calibration…" | "When a calibration constant changes…" (A:163) |
| "Have a suitable reviewer examine it." | States whether a metrologist is required or suggested, and what to examine (A:349) |
| "Compare with the previous release." | Requires agreement with a reference sample. Comparison only locates changes. Asks the owner about published results (A:359) |
| "Make sure errors can be traced." | "Recompute one archived run containing a known sample." (A:407) |

The general statements already covered placement and conflicts with existing duties. The contributions table and the two-chapter exercise changed nothing. **This is weak evidence.** I had read the whole chapter first, so I could not truly work without the examples.

## For the design record or plan only

- **Keep with the plan:** the three generation trials. They show an example passing every check while teaching the wrong diagnosis.
- **Consider for `design@methodology@teaching-a-method`:** an example's grammar can carry obligation when its label does not travel with it.
- **Already well placed:** the history of the need test, the owner's recollection about goals and the earlier faults in the precision table. Adopters do not need them in the chapter.

## Coverage and limits

- **Read in full:** published Authoring and Investigation; the authored prose, presentation, condition, instructions-role, handbook and recovery sources; the methodological-knowledge design; and `across-methods.md`.
- **Read in part:** the instruction-delivery design (nearly all), the authoring plan, relevant passages of Design, Recording and Architecture, recent Authoring diffs, and several earlier authoring reviews. I searched the remaining reviews for remarks about examples.
- **Observed:** the generation results, the catalogue in all eleven roles, section sizes and the quoted text.
- **Predicted:** every statement about what an author would infer, copy or miss. I observed no adopter or fresh agent using the chapter.
- **Not verified:** how often any misreading occurs, or behaviour in a separate adopting project. The generation trials ran in this repository.
- I reverted the probe edits, the checkout was clean afterwards, and nothing I started is still running.
