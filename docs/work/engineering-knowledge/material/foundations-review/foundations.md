# Foundations review: eight assumptions and fifteen principles

**Revision:** `2d84916a6`, compared with `6f00a7d4f`.

## Verdict

The set is coherent and most of it held up under boundary cases. I found no principle posing as a goal and no contradiction that blocks the switch.

Three passages need attention before the drafts replace the registers:

- The rule about who may authorise irreversible loss disappeared (finding 1).
- The cooperation assumption covers only half of its title and omits why it exists (finding 2).
- An owner ranking was softened while five other places still state the old version (finding 3).

Findings 4–6 are gaps the switch would make permanent. Findings 7–8 are smaller improvements.

| # | Finding | Kind |
| --- | --- | --- |
| 1 | Authority over irreversible loss dropped | Demonstrated text change. The owner should confirm it. |
| 2 | Cooperation assumption incomplete | Demonstrated gap. A faithful edit repairs it. |
| 3 | 0.x migration ranking softened | Demonstrated inconsistency. The intended reading is the owner's call. |
| 4 | Assumptions lose their record of dependants | Risk at the switch |
| 5 | `test-scratch-lifetime` skips the project's own test for local guidance | Demonstrated delivery gap |
| 6 | Reasoning for review-tool designers has no home | Demonstrated internal inconsistency |
| 7 | `one-computation-per-answer` omits independent oracles | Risk of misapplication |
| 8 | Two discovery weaknesses | Opportunity |

## Findings

### 1. `protect-project-work` no longer says who may authorise irreversible loss

**Where:** `docs/design/tools-and-workflow.md:236-305`

**What changed**

| Text | Before | Now |
| --- | --- | --- |
| Principle | "Keep irreversible decisions with the owner." | "Respect decisions reserved to the owner." |
| Enclosing subject | "The main session may delegate that investigation. Only the owner can authorize irreversible loss." | Removed. Only pruning keeps an explicit owner reservation. |

**Case.** A contributor designs a cleanup command. The main session investigates an unrecognised scratch directory and concludes it is abandoned.
- The old text sends the deletion to the owner.
- The new text asks whether the decision is "reserved" and names no reservation covering this one.

**Evidence that this was unintended**
- In Q1274 the owner agreed to "reconsider its conservative wording". The reasons offered were ownership, agreed replacement and recovery cost.
- Neither that proposal nor the completion report mentions moving authority over irreversible loss.
- `goal@owner-direction-and-authority` keeps owners in control of "irreversible commitments".
- The project's own account, "A clear instruction can quietly change who decides" (`methodological-knowledge.md:137`), describes this failure.

**Contrary evidence**
- `owner-reservations`, the participation design and the shared Design method still treat irreversible actions separately. The rule is weakened where tool designers read it, but survives elsewhere.
- The old sentence may have been too broad. The owner has said that losing data under adversarial conditions is "sometime ok too" and that we have "no reason to be more conservative" than Git.

**The opposite edge is also open.** The principle asks what recovery would cost but never says what follows when recovery is cheap. A reviewer can still demand a recheck for every conceivable race. The retiring `judge-failures-in-context` used to answer that locally.

**For the owner:** does every irreversible loss need your word, or only loss outside a disposal the operation already defines?

### 2. The cooperation assumption covers owners only and omits its reason

**Where:** `crates/knowledge/methodology/docs/design/participation.md:96-111`

**The agent half is missing.** The title says "Owners and agents cooperate". The body begins "We design for owners who engage in good faith" and never says what is expected of agents. Yet the project relies on that expectation:
- In answering Q551 the owner said "we already operate under the assumption that agents are not sabotaging the work". That answer settled that reviewer guidance comes from the reviewed revision.
- `owner-word-mechanism` says release approval is "not a barrier against an agent". An agent holding the owner's token could approve it.

**Case.** A reviewer reports that an agent could approve its own release, or edit its own review brief. Nothing in the assumption says whether that is a defect or an accepted condition.

**The reason is missing too.** In answering Q239 the owner explained the origin. Agents had added many instructions for an "adversarial owner" who refuses, forgets or changes the subject. The owner called this "quite problematic" and wanted boundaries against "adversarial operating conditions". Neither the passage nor its subject records this.

**Consequence.** A future contributor sees advice about pauses in cooperation, but not that the assumption exists to stop that kind of over-design.

**Repair:** a faithful edit using the owner's two statements. Keep the existing limits on silence and on owners missing mistakes. State that trusting agents' intent does not mean trusting their accuracy or resource cleanup. `managed-resource-lifetime` already makes the cleanup half of that point.

### 3. The 0.x migration ranking is weaker than the ruling it replaces

**Where:** `docs/design/versions-and-releases.md:349-412`

**What changed**
- The old subject recorded that the owner ruled migration "ranks as the lowest cost" during 0.x.
- The new principle says the owner "gives preserving useful capabilities priority over avoiding migration". It also asks readers to compare adaptation work with the cost of supporting both behaviours.

The new text ranks capability above migration. It no longer ranks migration below everything else.

**Places still relying on the old ranking**
- `.knowledge-architect/guide.md:281-287` calls "a migration is the lowest cost" a restatement of this home.
- `.knowledge-architect/changelog.md:52-53` applies the ranking in release review.
- `crates/cli/docs/open-issues/the-typed-forms-head-defeats-its-rival-by-a-migration-alone.md` rests its question on it.
- `docs/design/naming-and-packaging.md:28-30` and the two-segment identifier subject in Model's `entities-and-headings.md` both use it to discount a migration.

**Case.** The CLI issue asks whether to keep two forms of one function only because removing one would break extension builds.
- Under the old ranking, that argument is nearly defeated.
- Under the new text, it is an open comparison.

**Contrary evidence.** The new comparison is good reasoning and fits the owner's December 20 explanation. The owner also reserved the ranking for stable releases, which the text respects. However, Q1267 presented three distinctions and did not say the 0.x ranking would soften.

**For the owner:** is migration still the lowest cost during 0.x? If so, restore that sentence with its attribution. If not, revise the dependants above.

### 4. After the switch, nothing will show what depends on most assumptions

Retiring the component lists was a deliberate and sound decision (Q793). The owner also asked that readers receive "the list of subjects that rely on the principle/assumption" (Q794). For assumptions that list would currently be empty.

I counted citations outside the active registers, plans, tests and syntax examples.

| Assumption | Citations | Declared reliance |
| --- | --- | --- |
| `cooperative-participants` | 0 | 0 |
| `main-session-coordination` | 0 | 0 |
| `git-development` | 0 | 0 |
| `independent-engineering-judgement`, `no-prior-context`, `routine-agent-access` | 1 each | 0 |
| `identifiable-authority` | 1, in an issue | 0 |
| `linear-development-history` | 3 | 0 |

Among principles, only `one-computation-per-answer` has declared reliance, from four entries.

**Case.** Several sessions start directing one change together. The assumption says to revisit "coordination, handoff and journal discovery". The retired list names `journal`, `execution`, `transcript` and five others. The new passage links to two journal subjects through its enclosing subject, and nothing links back.

**What to do.** Before deleting the lists, use the seven specific ones as leads and declare reliance where an argument would fail without the premise. Two starting points are `owner-word-mechanism` on cooperation and `init-runs-git-init` on Git. Do not convert the lists mechanically, because they record scope rather than reliance.

### 5. `test-scratch-lifetime` does not pass the project's own test for local guidance

`additional-local-choice` says that if a difficulty would face an adopter, we should examine whether the shared instructions address it. Leftover directories after a failed assertion would affect any Rust project.

I searched the shipped handbook for temporary and scratch directories. It teaches nothing about how long a test should own one.

**Consequence.** Our tests stay clean because of a local reminder, and adopters do not get the lesson. This is the false confidence `additional-local-choice` warns about.

**Contrary evidence.** Q1277 kept the principle knowingly, for local conventions such as the `klarch-` prefix and the lint's limits. Those are good reasons to keep a local passage. The discussion did not mention that adopters receive nothing.

**Design choice:** teach the general lifetime problem in Implement and leave the prefix, lint and `CARGO_TARGET_TMPDIR` details local. The local passage would then read more like design than a principle, so its declaration is worth reconsidering.

### 6. Reasoning promised to review-tool designers has no destination

`methodological-knowledge.md:154-162` separates two uses of the distinction between a defect and a challenge to the criterion:
- Reviewers need it. The shared briefs now teach it.
- Designers of review tools need it too, for report formats, aggregation and readiness decisions. The passage says to "preserve the reasoning behind those product choices where their designers can find it".

Q1279 retires `distinguish-review-findings` on the first ground only. The plan names `review-axes` as its home, but the part I read covers choosing perspectives and access to evidence. My search of the Orchestration, Agents and Methodology designs found no account of the tool choice. `adverse-conditions` touches it in one sentence, for reviewers.

**Case.** Someone automates merge readiness by counting unresolved findings. A reviewer's challenge to a goal then blocks a merge like a defect.

**Repair:** a short explanation in Orchestration's design would suffice. A sixteenth principle is not required.

### 7. `one-computation-per-answer` gives no limit for independent checks

**Where:** `docs/design/tools-and-workflow.md:112-139`

The principle says that where inputs, scope and meaning agree, "share the logic that determines it". A test oracle answers the same question about the same inputs on purpose. Read literally, the principle tells a contributor to reuse production logic in the test, which hides any error both share. "Where can the answers legitimately differ?" does not mention this case.

**Evidence that the exception matters here.** The history design checks its replay against Git's own rebase and autosquash. That second computation is valuable because it is independent.

**Contrary evidence.** The oracles reference and every reviewer role teach independence. I found no case of this misuse. One sentence would settle it. The new "second caller" passage in the shared Design method has the same gap.

### 8. Two discovery weaknesses

- **The root design map is out of date.** `docs/design/README.md:23` describes `tools-and-workflow` as covering printed paths and unchecked requirements. That document now holds eight principles and four assumptions. A reader looking for resource ownership, recurring cost or session coordination gets no clue. The planned collections will help, but the map is still the route into the subjects.
- **"Look for the additional local choice" is unclear in a list.** The owner called this principle very important, precisely because we develop the methodology we use. The body says so, but the title does not. Mentioning shared instructions and local guidance would let a reader recognise it. The slug can stay.

## Challenges the proposal withstood

| Case tried | Result |
| --- | --- |
| An adopter merges main into a feature branch, then squash-merges | In a trial repository, `commits` passed and `history reword` refused safely, naming the merge. This matches the distinction in `linear-development-history`. |
| Someone contributes support beyond Git or linear history | Both assumptions say what to revisit, and the enclosing subject welcomes compatible extensions. This matches the owner's Q19 answer. |
| Two tool versions share one clone | The example in `start-from-adopter-needs` is properly conditional. The owner said version bumps do not happen mid-branch. The pool design handles mixed versions separately. |
| A principle demands an automatic converter | `migration-by-hand` matches the owner's statements: automation is exceptional, agents repair ordinary findings, and false confidence is a risk. |
| An owner never answers | `identifiable-authority` and `cooperative-participants` keep the question open without forcing an answer. |
| A worker returns while a child process still writes | `managed-resource-lifetime` keeps the checkout out of reuse and leaves isolation to adopters. |
| Portability becomes a promise to every platform | The passage rules this out explicitly. |
| An interrupted review or failed query | `incomplete-verification` keeps supported findings and withholds the rest. |
| The main agent is weaker than expected | The assumption describes capabilities and signs of failure, as agreed in Q236, and names no model. |

## Comparison with the plan

I formed most candidate findings before opening the plan. The inventory agrees with it: 13 principles kept, 17 retired and 2 new.

| Comparison of draft with active text | Entries |
| --- | --- |
| Body identical | 17 |
| Reworded | `no-prior-context`, `structure-for-judgement`, `conventions-for-modelled-knowledge` |
| Only a now-redundant pointer to its own subject removed | `preserve-opportunities-for-judgement` |
| New | `additional-local-choice`, `managed-resource-lifetime` |

I found no lost reasoning in the three reworded entries that would change a decision. The plan does not mention findings 1, 2 or 3. It records the decisions behind 4, 5 and 6 without these consequences.

## Knowledge at risk at the switch

- **The register introductions.** They explain when to depart from a principle, and that some assumptions are necessary while others describe a common case. The plan says to keep them. Without them, `linear-development-history` could read as a requirement.
- **The purpose of the Git and linear-history assumptions.** The owner added them "so that design would not get argued as wrong because it would not work outside these conditions" (Q19). Neither passage says this.
- **The seven specific component lists**, as described in finding 4.

## Coverage and limits

- **Read in full:** all 23 declarations with their immediate surroundings, the goals, both active registers, the foundations reference and `recording-foundations.md`.
- **Read in part:** the shared methods, mainly through the diff and targeted searches. My claims that something is absent rest on those searches.
- **Discussion:** I read the exchanges for Q1015–1017 and Q1243–1289. Earlier owner statements came from keyword searches of the conversation, so an unmatched earlier ruling could change findings 1 or 3.
- **Not examined:** earlier worker reports in the journal, tool output omitted from the conversation view, and discussions outside this session.
- **Checks run:** `cargo klarch check` passed with no findings. I did not run the test suite.
- **State left behind:** the checkout is unmodified and nothing is still running. The trial repository remains in scratch under `trial/`.
