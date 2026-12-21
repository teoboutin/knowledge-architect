# Independent record review: value of guidance and instruction admission

Subject: working tree on `engineering-knowledge`, compared with 5903869bc.
Changed subjects reviewed:

- `design@knowledge@value-of-guidance`, which is new (`crates/knowledge/docs/design/methodological-knowledge.md`).
- `design@methodology@instruction-admission`, which is rewritten (`crates/methodology/docs/design/instruction-delivery.md`).

I read both subjects cold first. Then I compared them with:

- the owner exchange in `target/need-exchange.txt`;
- the delivered `author.md` and `review.md`;
- local premises in `docs/principles.md`;
- the subject as it stood before the branch (`5b3a0ef6d^:crates/methodology/docs/design.md`);
- the v0.12.0 admission standard (`crates/agent-skills/fragments/admission-{need-test,evidence,repair-shape}.md` and the agent-configuration skill);
- the working notes (`docs/plans/engineering-knowledge/authoring.md`), committed and working copies.

## Overall judgement

Read cold, the two subjects explain the problem well:

- A rule that judges each clause by the act it changes can reject explanations. It can also make duties easier to defend than techniques.
- The upstream-issue example shows the old question's real merit. The new subjects keep that merit through the need/contribution/delivery split instead of discarding it.
- The five-gap table and the "intervening before an incident" section are understandable and match the delivered method.
- Hedging is good. The incentive explanation is marked as plausible with limits. The record says the project has no measure of how often the standard produced duties. It also says that one change in a single situation can justify teaching a technique.

The main weaknesses are in how the subjects connect to the existing project and its history, rather than in the reasoning itself:

1. Three things from the old standard are lost or weakened: its route, its evidence and some of its specific protections.
2. Existing local principles already state much of this reasoning. The new product subjects neither cite them nor say how they relate.
3. A few claims are stronger than the evidence, or are attributed more loosely than the exchange supports.

## Findings, most consequential first

### 1. Existing local principles already hold much of this reasoning, and the record never relates to them

`docs/principles.md` already contains these principles, all applying to `*` or to `methodology`:

- `##economy-of-delivery`. Its first row is *"Economy of knowledge — What would a future reader lose if we omitted it?"* That is almost word for word the reformulated need question the exchange proposed (§2: "What would a reader lose if this material were absent?"). The method's `### What would the reader lose without this passage?` also matches it.
- `##responsibilities-and-techniques` ends: *"Demand stronger reasons as recurring cost or restrictions on judgement increase."* That is Q852 and the core of value-of-guidance's "How much justification does a change deserve?".
- `##evidence-for-methods`: *"A reasoned argument can justify offering a new method … Consider the evidence more carefully as the cost of requiring the method increases."* That is Q851 and most of instruction-admission's "What justifies intervening before an incident?".
- `##trace-knowledge-loss` asks whether knowledge was recorded, selected, reached the reader in time, and was understood and applied. That is close kin to the knowledge/activation/interpretation gaps.

The pre-branch subject cited `principle@economy-of-delivery`. The rewrite drops that citation and adds no other link to a principle. As a result:

- **A future contributor cannot tell which is the authoritative home.** The same argument now appears in up to three places: the local principle, the knowledge design subject and the methodology design subject. This conflicts with `principle@one-home-for-a-claim`. It also conflicts with the record's own `##learning-from-our-own-use`, which says the product design should explain the response and a local principle should hold only the *additional* local choice. Now that the shipped method teaches these questions, should the local principles shrink? Or do they carry an extra local judgement? The record doesn't say.
- **Two economy triads now coexist without explanation.** The principle has *knowledge, delivery, expression, in that order*. The method's cost section has *Work, Delivery, Expression*. The exchange (§6) called work/delivery/expression "the three kinds of economy we already established", which misstates the principle. Economy of work lives in a separate principle, `##lifetime-cost-of-work`. The working notes recognise this (`authoring.md`, "How to use the comparisons": "complements the economy of knowledge, delivery and expression"), but that explanation is not in the durable record. A maintainer comparing the method with the principle will see a contradiction. I recommend that value-of-guidance or instruction-admission say this: the need question *is* the economy-of-knowledge question, applied to agent-facing text. The work/delivery/expression list judges what a proposal *imposes*, which is a different choice from what to preserve.
- **The departure looks larger than it was.** The record and the exchange treat abandoning the real-use evidence requirement and scaling justification to burden as the main departure. The project had already adopted both as local principles, and `##evidence-scope` already says reasoned arguments can support a change without an incident. That departure dates from the foundations revision (b587c252d), not from this discussion. A contributor challenging the choice needs to know where it was actually made.

### 2. The old standard is hard to reach, and the record does not carry the evidence behind its strongest empirical claim

- The record never says that "name the act that would differ" was the project's actual admission standard, where it lived, or that the owner replaced it in this discussion. "Consider requiring each clause…" reads as a hypothetical. The standard was real: `crates/agent-skills/fragments/admission-need-test.md` at v0.12.0 (unit: "a sentence, or a clause"), then the pre-branch `instruction-admission`. `principle@recover-the-problem` and the record method ("What did the owner actually agree to?") both call for a route to what was replaced. That way someone can later check whether a protection was dropped deliberately.
- "We have evidence of leads removed on these grounds." That evidence is cited only in the *committed* working notes: commits 97b133860 and 86a94ebe3 (`authoring.md:210` at HEAD). The working copy still has the line for now, but the plan is temporary. `##evidence-scope` itself says "Retain the evidence on which a lasting decision depends." The record should name those commits, or point at a durable grounding entry.
- The slug `instruction-admission` survives. Its title has moved from "Test an instruction by the act it changes" to its near opposite. The owner agreed (Q848) that this is not a binary test and that the old name should go. A stable slug may be worth keeping, but nothing explains that "admission" no longer means a gate. Only the method's `%%` comment cites it, so renaming it now costs little.

### 3. Protections in the replaced text that are lost or weakened

Compared with the pre-branch subject:

- **Why the version-check dispute was decided as it was.** Old text: *"Treating a recorded step as exempt would admit the same behavioural rule on one surface and challenge it on another."* New text: "Respect the decision. Separately establish who needs help…" The conclusion survives, but the reason for it is gone. That reason is the inconsistency between authoring and audit that motivated a common standard (see also `##authoring-occasion`). Without it, a future editor could plausibly re-exempt recorded decisions.
- **Qualifications that ordinary judgement can correct.** Old text: *"Keep a qualification only when a plausible reading or known mechanism would otherwise lead to a materially different act that ordinary judgement cannot reliably correct."* The new subject keeps only "An imaginable mishap alone gives little reason to restrict the choices of every reader". That sentence covers *restrictions*, but not the steady growth of caveats and exception clauses. The method's "Require an action" row comes close ("what would be at risk if a competent reader could choose another approach"). The record has no equivalent. Under the new, more generous stance on explanation, this was the main brake on qualifications. Was it dropped on purpose? I recommend stating that.
- **Generalising the mechanism rather than the domain.** Old text: *"This same test applies to a destructive cleanup or a lost record. A separate exception for code changes would miss both."* This point is gone. The module-move example is reused, but only to show that a technique can be justified before any incident. Its old lesson ("preserve reach as part of the move's contract", stated through a mechanism shared across domains) no longer appears in either subject.
- **When a conformance reminder *is* warranted.** At v0.12.0, a conformance rule was worth text "only where the default behaviour is systematically wrong". A lapse at one point of delivery was fixed by moving the text, not by adding more. The new conformance row and the activation row preserve the spirit. Neither says what *would* justify a reminder. Without that, a reader can only investigate and never conclude. This is a smaller loss and could reasonably live in the method instead.
- **Narration in agent-facing text.** The old standard rejected sentences narrating an instruction's origin ("learned by getting them wrong"). Under the contribution list, origin narration could now pass as "Understanding". `##instruction-rationale` partly covers this by sending reasons to the register and to `%%` comments. Nothing says whether narration in delivered text is now acceptable. This is minor, but a future auditor will meet the question.

### 4. Claims that go further than the argument or evidence

- **"Neither benefit depends on changing the eventual action"** (value-of-guidance, after the table). That holds for the map. It does not clearly hold for "a worked example can let a contributor recognise an exception", because recognising an exception *is* a changed action in that case. The old standard also admitted both items: an example "passes when it shows how … an instruction applies", and a map supplies "a fact it must use". So these are not counterexamples to the old test. The record's own limits paragraph concedes most of this. What it actually establishes is narrower:
  - the unit was wrong (clause versus passage in context, e.g. leads);
  - the burden of naming an act in advance favours duties;
  - recovery effort was not counted as a loss.

  Saying exactly that would make the case easier to challenge and harder to overturn on a technicality.
- **"Requiring a disposition of each clause would recreate the incentive to prescribe an action to justify its place"** (instruction-admission, opening). That mechanism doesn't follow. A per-clause written disposition can name any contribution, such as Understanding or Orientation, so it creates no pressure towards duties. The exchange gave a different reason: it avoided asking for an admission report and answers to every question because the judgement is about a passage in context and is not binary. The record should give that reason, or argue for its own.
- **"The owner observed questionable choices of mutations in ordinary work."** In the supplied exchange, the *assistant* wrote "as you experienced with registrations of handbook fragments". The owner neither confirmed nor elaborated, and the exchange describes the problem as "wasteful when applied to a trivial change", not as "questionable choices". I found no supporting source in the plans, the principles or the testing records. I could not read the earlier session transcript (`journal transcript` needed a family I couldn't identify). If an earlier owner message supports this, cite it. If not, attribute it to the discussion as an example and keep the owner's actual words. The next sentence's hedge ("a hypothesis about the incentives") is good.

### 5. Attribution of the self-justifying-test insight

The owner made two points: orders became the default form, *and* "to pass its own condition it needed to be a compulsory test with a clear resulting action". The record attributes the first to the owner. It presents the second only as "It also applies to a compulsory test…", then turns it into a different mechanism ("justify that test by pointing to the deletions it required"). The owner's point is about the test's *form*: judged by its own criterion, it had to be binary and compulsory. That point directly motivates Q848, dropping "test" and the binary framing. Credit is not the issue here, since the record under-attributes rather than over-attributes. The issue is that the link between the insight and the renaming is lost.

### 6. Smaller observations

- Owner decisions Q848–Q852 (separate the three questions, examine coherent contributions in context, five gaps, abandon the general real-use requirement, scale the burden) are presented as design without saying the owner agreed to them. A brief "the owner agreed…" would help someone judge whether challenging them needs an owner ruling. This could also come from the planned exchange export (record method, "Keep the circumstances"). I count this as useful, not essential, if that export happens.
- The interpretation gap is the one new row the exchange argued for explicitly. Its motivating case is already recorded in `##presentation-and-meaning` (the paragraph the owner misread). Linking that row to it would ground the row cheaply.
- Two subjects answer "how much justification": value-of-guidance's "How much justification does a change deserve?" and instruction-admission's "What justifies intervening before an incident?". The split is defensible: the problem goes in `knowledge`, the product response in `methodology`. But neither says which one owns the burden-scaling argument, and both also overlap with the principles (finding 1).

## Owner authority

Apart from the mutation attribution (finding 4), I found no case where the owner's authority is overstated. The owner's claim that *every* instruction became a compulsory order is sensibly softened to "a plausible explanation, with limits". "Respect the decision" in the version-check paragraph matches the recorded resolution.

## What belongs elsewhere

These are correctly left to the method or the notes, and I don't count them as omissions:

- the eight-row contribution table;
- the running design-subject example;
- the list of positive opportunities to ship (the model/input/logic/render approach, oracles, named concepts);
- the method's proposal/support table.

The record keeps enough of each (oracle example, the reason for one running example) to explain why it exists.

## Coverage and uncertainty

- **Covered:** the full delta in both subjects; the delivered `author.md` and `review.md` delta; the changelogs; the pre-branch subject; the v0.12.0 admission fragments and skill; the relevant local principles; the committed and working plan notes; the referenced subjects (existence and gist).
- **Not covered:**
  - other parts of the owner discussion beyond `need-exchange.txt`, including whether an earlier exchange supports the mutation remark;
  - the 0f0fe26db configuration guidance;
  - the full chain of commits between v0.12.0 and the branch, so a protection could have been dropped deliberately somewhere in between;
  - no `cargo klarch check` run (excluded by the assignment), so reference resolution is checked only by grep.
- **Uncertain:** whether the owner wants the local principles in finding 1 kept as local premises or treated as now delivered by the product. That decision belongs to the owner. The record should at least name the open question.
