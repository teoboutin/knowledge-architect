# Where principles, operating assumptions and goals belong

## What this changes for you

**The main gap is in Knowledge.** It hosts several principles and assumptions, but no subject there explains why declarations live inside design subjects. A thin version sits in Model (`crates/knowledge/model/docs/design/registers.md:162-199`). Most of the rest is only in the plan `recording-foundations.md`, and would be lost when that plan retires.

I'd write one Knowledge subject on how guidance reaches someone who has no reason to look for it. Model would keep identity, indexing and rendering. The missing pieces are below, most consequential first.

Unprefixed `L` numbers are native transcript lines. The checkout was `773a24376`.

## The reasoning, in order

**1. Why a register first (2026-12-04).** Source: `6c4ac13c5`, `docs/plans/specs/scoped-record-search/transcripts/1.txt`.
- The record search missed 16 changes. Five were collisions with a general rule, and "no citation does" catch those (file line ~805). The colliding entries shared a subject without relying on each other.
- In one search (K16), a proposal to exempt frozen plan files collided with 13 entries in three components. Together they stated one rule that none gave whole.
- Marking entries in place was rejected because it "keeps it piecewise" (file line 1291).
- The agent's standard added that recurrence alone does not make a principle (file line ~1576).
- An earlier test, "constrains work not yet built", had failed to discriminate over 178 entries.

**2. Goals, principles and assumptions separated by authority (2026-12-17).**

| Point | Source |
| --- | --- |
| A goal is something that "can't really be defended to exist". It constrains, while a principle guides. | Owner, L27210 |
| Test for a goal: with a better way to reach every other outcome, would the owner still want this property? Abstraction level does not decide. | Agent, L27230; endorsed L27239 |
| A session can argue against a principle, but not a goal. So "a goal producing a wrong direction never surfaces", and goals must be limited. | Owner, L27239 |
| Assumptions differ because "how an agent must react to those two kinds is a bit different". | Owner, L27239 |
| A premise of one implementation stays with that decision. | Owner on Q12, L27718 |
| Agents may revise principles under ordinary design authority. Owner protection would recreate a second category of goals. | Agent, L27998 (Q46); owner leaned the same way, L28007 |

**3. The reversal (Q778–818).**
- The owner proposed tagged entries inside subjects (L69169).
- The agent found the old objection had lapsed. A subject can now explain a whole problem, and an area can exist independently of components (L69195).
- It separated **classification, placement and accessibility**, which a register had answered all at once (Q778). The owner never answered Q778 or Q780 by number.
- The owner's reason was discovery. Finding relevant subjects becomes "looking at the provenance of the rules that govern the change at hand" (L69204).

| Alternative | Outcome |
| --- | --- |
| Separate registers | Dropped: split guidance from its reasons |
| Plain internal tags | Dropped: dependents could not cite the declaration itself |
| Addressable declarations | Chosen (Q782, Q790) |
| Classify whole subjects | Not pursued: one subject can hold several kinds |
| Keep a "register" as a logical collection | Rejected by the owner as "more confusing than helpful" (Q809, L69595) |
| Generated reading copies | Owner "slightly in favor", for human readers; agents should use the CLI (Q805–808, L69542) |

**4. Qualifications agreed along the way.**
- A principle must carry enough *why* to be applied alone. Otherwise it is "insufficient to promote deeper investigation" (Q783, L69244).
- Delivery timing may not match need, so "it has to go both ways" (L69204).
- Choosing a home for a broad declaration can be hard (owner, L69204).
- `Applies to` lists were dropped because prose explains scope better. 26 of 28 principles named every component (Q781, Q793).
- Readers should also see which subjects rely on a declaration (Q794, L69363).

## Later corrections

- **Not every principle deserved a home.** The owner objected that some were really shipped methodology (L69977). That led to the test: what would someone who followed our methodology perfectly still need here (Q827)? The first relocation group had already been drafted, and two of its declarations were later retired (Q1016).
- **Q1017 was reinforced.** The owner stressed that this matters "precisely because we develop that methodology" (L80296).
- **`tools-and-judgement` was retired** as methodology (Q1245, L91381).
- **Final set:** 30 principles became 15 (13 kept, 2 new), plus 8 assumptions (L92210).
- **A citation can resolve and still mislead.** A goal citation was swapped for a principle citation while the text still claimed the project owed a command (L80483, L81644). This is the best example of why the kinds differ.
- **The foundations review caught a weakened 0.x migration ranking** (journal 1995, 1999). It is now restored in `versions-and-releases.md`.

## Current record: missing or justified?

**Missing reasoning**

1. **Why the old objection lapsed.** Model says a register "separated the guidance from the circumstances". It omits that in-place marking was once rejected, and what changed. Someone could restore the register using the original, once-valid argument.
2. **Discovery as the purpose.** Neither Model nor Knowledge says that citations miss general-rule collisions, or that a principle is a route into its subject. Model's "could easily miss" is weaker than the evidence.
3. **Returning to the declarations.** Q784 was agreed, covering first reading, later reconsideration and reviewers.
   - Investigate (lines 62-65) teaches the initial reading and tracing back.
   - The knowledge table gives a "when to revisit" cue for each kind.
   - I found no method telling a contributor to reread when the work changes direction.
   - No reviewer brief asks for a check against principles, beyond the shared table and an audit addition. Review's plan example (`review.md:82-84`) names goals, assumptions and designs, but not principles.
4. **Why goals stay outside design subjects.** The foundations reference teaches the authority test well. The design record does not explain the danger of a goal hiding a wrong direction, or of a protected principle becoming a second goal. Model's goal subject argues only from component boundaries.
5. **The adopter fallback.** Q817 agreed to document a temporary area for unsorted declarations. The checker README (step 3) and CLI changelog only say to place each one under its explaining subject. A nearby hint about starting with "one general area" is in Check's own design.

**Thin in practice.** Only 3 of 23 declarations show any declared application: `one-computation-per-answer` (4), `cooperative-participants` (2) and `git-development` (1). `incomplete-verification` shows none, although six files cite it. The generated header does warn that reliance may be implicit. The Q794 benefit is therefore mostly unrealised, so don't present the lists as evidence of use.

**Justified departures**
- Declarations moved from level four to level three when subjects moved up a level.
- Model keeps the assumption/principle distinction, because it affects types and collection.
- Check and Query hold only local consequences. Query's rule that a single declaration brings only its own premises follows from Q797–798.
- Using principles as handbook fragments remains an open issue, as agreed (L69354).

## Examples worth using

- **Migration:** a contributor changing a format reads `principle@migration-by-hand`, and either acts on it or opens its subject. The owner used this case (L69204).
- **Git access:** "Give Git its own crate" earns no record. The problem is several tools needing Git safely, and the principle keeps future work on the shared wrapper (owner, L69463). It is illustrative: no such principle exists today.
- **Rust only:** this could be a principle by argument, or a goal because the owner simply wants it (L27239).

## Coverage and limits

- **Read:** the selected exchange in full, the later principle and assumption discussions, and both Knowledge areas. I read the relevant Model, Check, Query and handbook passages, and ran the live `show` commands.
- **Searched, not read in full:** the conversation before Q770. An earlier qualification in other words could be missing.
- **Absence claims** about the handbook and design rest on text searches plus the passages I read.
- **Earlier reports:** I read most of 1995 and 1999, but not 1997 (instructions delivered to adopters). It could bear on item 3.
- **Not tested:** whether agents actually return to principles mid-task.

I edited no project files, and nothing is still running.
