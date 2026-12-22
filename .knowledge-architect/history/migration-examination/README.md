# Examination of three migration cases · 22 December 2026

Continuation of the engineering knowledge discussion after L103269,
through the owner's approval of Q1391–1394. Historical evidence only.
Times are UTC and L numbers locate native messages. Includes progress
updates. Excludes tools, results and injected context. Links to this
checkout use a placeholder.

## Agent · 2026-12-22T11:10:50.512Z · L103272

~~~~text
I’ll check the migration report against the branch, look for earlier transcript archives, and update the live plan with the integration order and the code-comment question. I’ll separate what needs your judgement before merge from what can wait.
~~~~

## Agent · 2026-12-22T11:11:59.396Z · L103342

~~~~text
I found earlier archives for parts of the conversation, with substantial gaps between them. I’ll preserve a continuous text-only copy through your latest request, including progress updates. I’ll stream the native log and use the project’s redactor to avoid loading the entire session into memory.
~~~~

## Agent · 2026-12-22T11:13:25.923Z · L103421

~~~~text
The archive contains 612 owner messages and 2,015 agent messages. I verified the copy in Git. I’ll remove it from the live tree in the next commit and put the retrieval command in the plan. I’ll also flag the existing advice on mutation recipes for discussion, since it already suggests a cleanup policy.
~~~~

## Agent · 2026-12-22T11:14:36.655Z · L103444

~~~~text
I think we can keep the pre-merge discussion relatively focused. The migration has already received substantial independent scrutiny.

## What I recommend examining before merging

| Subject | What we should establish |
|---|---|
| **Quality of the migrated record** | Do representative subjects actually preserve the engineering problem, reasoning, alternatives and limitations? Can we understand them without reconstructing the discussion? |
| **Distribution of knowledge** | Does the separation between Knowledge, Model, Check, Query and Methodology make sense in practice? |
| **Implementation gaps** | Have we correctly distinguished agreed directions, existing defects and proposals still under discussion? |
| **Methodological authority** | Did the migration introduce unintended responsibilities or weaken existing ones? |

I would examine these through three concrete examples.

1. **Validity before exploration.** Follow the shared principle through Model, Check and Query. This exercises the distribution of knowledge and implementation gaps particularly well.
2. **Transcript review.** Examine how the record explains the owner's understanding of the project, reviewer independence and the corresponding responsibilities.
3. **Testing sensitivity.** Examine how we preserved the useful reasoning behind mutation testing while withdrawing its excessive procedural requirements.

If those readings reveal no recurring problem, I would be comfortable proceeding to integration.

## What can wait

The detailed choices about exploration validity, legacy support, custom registers, MCP response formatting and the defects discovered during migration can remain open. They have been recorded.

The smoke test deserves its own discussion after integration.

## Work completed

- Updated the [living plan](file://<project>/docs/plans/engineering-knowledge/README.md) with the completed migration, examination criteria and next steps.
- Recorded the [code-comment cleanup question](file://<project>/docs/plans/engineering-knowledge/implementation.md#sanitising-code-comments), including the danger of verification evidence encouraging unnecessary work.
- Archived the conversation through your latest request, excluding tool calls and results. Earlier archives were incomplete, so I retained the continuous exchange. Both the archive and its subsequent removal are committed, with retrieval instructions in the plan.

The branch now contains 44 commits. All passed the commit checks. The eight integration gates passed before the final two documentation-only commits.

**I suggest starting with validity before exploration**, as it gives us the richest example of what the migration achieved and where the new record structure might still fall short.
~~~~

## Owner · 2026-12-22T11:27:18.762Z · L103451

~~~~text
start with that. we do not need to make implementation conformant, but we have to identify the principles that must govern validity before exploration
~~~~

## Agent · 2026-12-22T11:27:23.143Z · L103454

~~~~text
I’ll trace the principle through Knowledge, Model, Check and Query, then use concrete failures to distinguish what’s settled from what still needs your judgement. I’ll keep implementation changes out of this discussion.
~~~~

## Agent · 2026-12-22T11:28:14.091Z · L103479

~~~~text
I think the migrated record has recovered the essential reasoning here, but it still leaves an important ambiguity about **what constitutes a valid representation of knowledge**.

The principal subject is [When can exploration trust the record?](file://<project>/crates/knowledge/docs/design/project-knowledge/reading-explanations.md#L59).

## 1. What are we trying to guarantee?

One of the investigations reproduced a particularly revealing failure.

- A document contains a citation to a design subject.
- The document becomes unreadable.
- `klarch check` correctly reports the problem.
- `klarch show` on the cited subject successfully reports that nothing references it.

With two citing documents, the result becomes even more convincing. The operation returns one perfectly correct citation, concealing the missing one.

This illustrates a fundamental problem with exploration. **An answer can consist entirely of correct information and still lead its reader to a false conclusion.**

I think preventing that situation is the primary purpose of validity before exploration.

## 2. Which kinds of validity matter?

The current record distinguishes three kinds. I would refine that distinction slightly.

| Kind | What must be established | Example of failure |
|---|---|---|
| Structural validity | The declared knowledge has been read and its constituent parts identified unambiguously. | An unreadable document or duplicate subject identifier. |
| Relational validity | The connections expressed between those parts have a well-defined interpretation. | A reliance on a nonexistent subject. |
| Compliance with project rules | The record satisfies the additional requirements imposed on its authors. | An obsolete generated document or a missing required changelog entry. |
| Semantic validity | The knowledge expressed is actually correct and its reasoning sound. | A design relying on an assumption that no longer holds. |

The distinction between the first three is particularly important for the architecture of our tools.

- **Model** should establish structural and relational validity.
- **Check** should additionally establish compliance with project rules.
- Contributors and reviewers must judge semantic validity.

There is a useful consequence here. We can decide where a new mechanical check belongs by asking what knowledge becomes unreliable if its condition fails.

For example, an invalid changelog category currently prevents interpreting that changelog correctly, but it does not prevent identifying design subjects or following their relationships. If we later make individual changelog entries first-class knowledge that can be cited and explored, that assessment could change.

## 3. Why require validity across the entire project?

The strongest argument for allowing partial exploration is that a broken record in one component need not affect a question about another.

However, making that distinction reliably would require understanding all the ways in which the damaged knowledge might participate in the answer.

An unreadable file might contain:

- The only citation to the subject being examined.
- A competing declaration of a project-wide principle.
- A qualification that applies to several other subjects.
- A relationship that a future version of our model will introduce.

Every new exploration capability would have to reconsider these dependencies. Every new kind of relationship could invalidate previous reasoning about which operations remain safe.

Given our operating conditions, I see very little benefit in accepting that complexity. A broken record is expected to be a temporary state during editing. Repairing it with checker diagnostics and ordinary filesystem tools is acceptable.

I would therefore preserve the existing agreement in full.

**One verdict establishes whether the complete model can be explored.** Every exploration operation uses it, independently of the question being asked. The verdict can be cached on the immutable model.

## 4. The remaining ambiguity about ordinary citations

This is where I think we need a little more discussion.

We have established that citations and semantic relationships carry different knowledge.

| Connection | Knowledge expressed |
|---|---|
| Ordinary citation | The author directs the reader's attention to another piece of knowledge. |
| Declared reliance | The reasoning depends on that other piece of knowledge. |

Suppose someone renames a design subject and forgets to update a citation in a Rust comment.

The reference no longer resolves. Should that prevent exploration of the entire project?

There is a reasonable argument against it. We still know every definition, the location of the broken reference and its intended spelling. We could represent the unresolved reference faithfully.

However, I now lean quite strongly towards requiring its resolution.

An ordinary citation is itself a piece of mechanically represented knowledge. We intend to use these citations to discover relevant design before modifying code, identify callers of a design decision and examine the consequences of changing one. A broken citation undermines precisely those capabilities.

Moreover, I think we should avoid designing the validity conditions around the exploration capabilities we happen to have implemented today. We have considerably greater ambitions for mechanical exploration in the future.

The principal inconvenience is editing. Someone who writes a citation before creating its target would temporarily lose access to exploration commands. I consider that acceptable under our operating conditions.

## 5. What I would settle first

**Q1375.** Do you agree with the four-way distinction above, particularly separating compliance with project rules from structural and relational validity?

**Q1376.** Should relational validity include **all recognised checked citations**, including ordinary citations in prose and source comments, alongside declared semantic relationships? I favour yes.

**Q1377.** Would you extend that to checked path references too? I lean yes, because the model also represents the relationship between knowledge and its implementation. This has the additional consequence that the rules determining whether a path exists and is part of the project become prerequisites for exploration.

**Q1378.** Should we explicitly establish that validity is determined by the integrity of the knowledge represented, independently of the exploration capabilities currently implemented? I think this is an important design principle for Model itself.

Once we settle these, I would examine the boundary between **exploration and diagnosis**, particularly `id`, `anchors`, and operations that generate or repair documentation.
~~~~

## Owner · 2026-12-22T11:38:44.935Z · L103486

~~~~text
I agree on all these points.
I am strongly in favor of strict requirements here. The operating conditions allow it I think. Even manual scripted  exploration is not that hard to perform for agents, I think even you has been reling on it quite a bit no ?
Our current exploration tools offer a good starting point, but once you know the layout and what to search where, manual exploration becomes relatively usable. klarch show for examining one subject stays quite useful still.
Overall we have to keep in mind that even if we offer powerful commands, most editing by agents will need to rely a lot on arbitrary tool calls.
Advanced mechanical exploration is most useful during investigation and design, before editing the project.
maybe we should consider that a plan state should not or rarely block mechanical exploration, under those conditions. Since during investigation and design, editing a living plan would be a quite common operation.
~~~~

## Agent · 2026-12-22T11:38:48.572Z · L103489

~~~~text
Yes. I’ve used `rg`, Git history and small scripts extensively during the migration. I’ll check how plans participate in lookups and citations, because that determines whether an unfinished plan can safely stay outside the validity check.
~~~~

## Agent · 2026-12-22T11:39:11.467Z · L103517

~~~~text
I found a practical distinction in the current model. An unfinished plan can already have open questions and an evolving outline. But its citations can appear in another subject’s incoming references, and another plan can depend on one of its named items. I’ll record the agreed validity rules and leave the treatment of drafts open for discussion.
~~~~

## Agent · 2026-12-22T11:40:12.904Z · L103531

~~~~text
Yes, I have relied extensively on manual exploration throughout the migration. Particularly for historical investigation, arbitrary text searches, comparing revisions and examining related implementations. I use `klarch show` most when I want to understand a subject in its enclosing context or discover its incoming references.

I think your observation about **when mechanical exploration is most valuable** is important. It gives us a practical basis for judging how restrictive its preconditions can be.

I've recorded Q1375–1378, including ordinary citations, path references and the independence of validity from currently implemented exploration capabilities.

## The particular case of living plans

I think we should distinguish two kinds of incompleteness.

| Situation | Consequence for exploration |
|---|---|
| A plan contains unanswered questions. | None. |
| A plan describes a solution that might be abandoned. | None. |
| A plan contains an unfinished explanation. | None. |
| A plan proposes creating a subject that does not exist yet. | Potentially none, depending on how the proposal is expressed. |
| A plan contains a broken citation to an existing subject. | A relationship has been lost. |
| A plan defines two items with the same identifier. | Another plan's reference to one of them becomes ambiguous. |
| A plan document cannot be read. | Its definitions and outgoing citations can disappear. |

The first three are already accommodated by our current representation. We deliberately gave plans very little required structure.

The last three are harder to exempt without compromising the principle we just established.

Plans participate in the knowledge model. We explicitly wanted contributors to discover ongoing work that might conflict with their own, and allowed plans to reference specific items of other plans. An exemption could undermine both capabilities.

## Where I think we have an opportunity

The interesting case is the fourth one.

Imagine we are designing a new representation of scientific measurements. During discussion, we establish that we will introduce a design subject explaining the distinction between absent and corrupt readings. We have already agreed on its responsibilities and even its identifier, but haven't written it yet.

We want to mention it in our living plan while continuing to investigate the existing design.

We already encountered something remarkably similar with paths. The current model provides a `planned` citation specifically to express that a file **does not exist yet**. Creating that file subsequently produces a finding, inviting the author to reconsider the plan.

We could generalise this idea to other kinds of knowledge.

However, I am increasingly doubtful that we need to. Consider the alternatives.

| Approach | Advantages | Costs |
|---|---|---|
| A. Exempt plans from relational validity | Very convenient during drafting. | Weakens the guarantees of incoming references and relationships between plans. |
| B. Keep plans subject to the same validity requirements, while allowing descriptions of intended knowledge in ordinary prose. | Simple model, strong guarantees, considerable drafting freedom. | Authors cannot use a proper citation before establishing its target. |
| C. Introduce explicit forward references to knowledge that will be created. | Preserves mechanically identifiable intentions. | Additional syntax, resolution rules and maintenance obligations. |

**I favour B for now.** Particularly because we have already relaxed the relationship between implementation and recording. An agreed design subject can be written immediately, even when its implementation is months away.

There is also a more fundamental distinction here that might be worth preserving.

**The freedom to draft should come primarily from having very few obligations about what a working document must contain.** Once an author chooses to express something as mechanically identifiable knowledge, the normal guarantees of that representation should apply.

This allows us to keep plans exceptionally flexible without introducing another partially reliable reading of the knowledge model.

## One remaining concern

We should investigate whether our existing citation lints interfere with that approach. In particular, if writing the proposed identifier of a future subject in ordinary prose or code formatting systematically produces findings, then B might offer considerably less freedom than it appears to.

That would be a reason to reconsider the rules about what constitutes a citation, or to introduce a dedicated form for proposed knowledge.

### Questions

**Q1379.** Do you agree with the distinction between an incomplete explanation and an invalid representation, and with accepting the former freely in plans?

**Q1380.** Would you favour B for now, retaining strict validity for the knowledge a plan actually declares?

**Q1381.** Should we investigate the existing citation lints against realistic living-plan edits before concluding that this approach is sufficiently flexible?

**Q1382.** I would also preserve the observation that mechanical exploration is particularly valuable before substantial editing, while arbitrary filesystem operations remain an expected and important part of agentic development throughout. This could help us avoid designing exploration tools around the ambition of replacing manual investigation entirely. Do you agree?
~~~~

## Owner · 2026-12-22T11:43:47.854Z · L103538

~~~~text
yes I favor B too. We already impose very little structure on plans, keeping them valid through design is not that big of a constraint I think.
q1379 yes
q1380 yes
q1381 yes maybe. If needed we might consider relaxing even more the structure of plans. I am increasingly doubtful citation across plans is of much use.
q1382 yes it is very important to future designI think
~~~~

## Agent · 2026-12-22T11:43:51.473Z · L103541

~~~~text
I’ll check which plan citations the project actually uses and try a few realistic draft edits against the checker. That should tell us whether the friction comes from plan structure, citation rules, or both.
~~~~

## Agent · 2026-12-22T11:44:37.850Z · L103585

~~~~text
The trials found little friction in ordinary drafting. An open question, a proposed identifier and repeated untitled-by-ID headings all passed. A full citation to a future subject failed, as did a link to a file that didn’t exist yet. I also found one historical use of cross-plan items worth examining against the retirement cost.
~~~~

## Agent · 2026-12-22T11:45:31.231Z · L103601

~~~~text
The investigation supports B. I found little reason to relax plan structure further specifically for exploration validity.

## What happens when drafting a plan?

I tried several edits in a fresh project.

| Draft content | Checker result |
|---|---|
| An unanswered question | Accepted |
| A proposed subject identifier, `measurement-format` | Accepted |
| Several headings with the same title | Accepted |
| A checked citation to a subject that does not exist yet | Refused |
| The same citation without backticks | Refused |
| A `planned` citation to a future file | Accepted |
| A relative link to a document that has not been created | Refused |

The main inconvenience is expressing a proposed citation in its complete syntax. Naming the prospective subject in ordinary prose works well.

## Are cross-plan citations worth keeping?

I recovered one concrete historical application. Our project foundations plan coordinated its implementation with the agent operations plan.

| Foundations phase | Dependency on agent operations |
|---|---|
| 2 | Operation drivers |
| 3 | Journal evidence |
| 4 | Handbook generation |
| 6 | Workflow integration |

Each dependency was expressed through a checked citation to a named heading in the other plan.

This is a defensible use. However, **the example demonstrates the usefulness of expressing dependencies between plans more convincingly than it demonstrates the usefulness of mechanically checking them.**

Neither of our current plans uses item citations outside archived material. The two historical plans also retired together, which avoided the principal inconvenience of this capability.

I would keep it provisionally and reconsider it when revisiting planning. I've recorded that question alongside the [drafting trials](file://<project>/docs/plans/engineering-knowledge/recording.md#validity-during-design).

## The remaining validity boundary

I think we can now settle which operations should require the common verdict.

| Activity | Proposed requirement | Reason |
|---|---|---|
| Exploring knowledge | Full validity | The reader relies on an interpretation of the record. |
| Preparing investigation assignments | Full validity | An omission can deprive an investigator of relevant knowledge without their awareness. |
| Diagnosing defects | No prior validity requirement | The purpose is to establish what is wrong. |
| Repairing defects | Preconditions appropriate to the repair | Some repairs necessarily operate on invalid records. |
| Generating derived documentation | Full validity of the knowledge being represented | Readers may rely on the generated result as an account of the project. |

Two commands merit particular consideration.

**`klarch id`** establishes whether an identifier is available. I favour treating this as exploration. It makes a substantive assertion about the record. The inconvenience of having to choose a name before writing a forward citation seems acceptable.

**`klarch anchors`** currently doubles as a diagnostic operation. It can identify where a missing register should be. I previously leaned towards preserving that distinction. Given our latest discussion, I am less convinced.

The checker should already explain where a missing register belongs. The generated AGENTS.md already supplies the project map. Keeping another operation available on a broken record for this purpose seems to bring relatively little benefit.

### Questions

**Q1383.** Should we treat both `id` and `anchors` as ordinary exploration operations, subject to the common verdict?

**Q1384.** Do you agree with the general distinction between exploration, diagnosis and repair above?

**Q1385.** For generation, I would examine separately what each generated document represents. Generating the collections of principles and assumptions clearly constitutes mechanical interpretation of knowledge. Publishing a handbook from its sources is a different operation. Do you agree that the distinction should follow the information being consumed and produced?

**Q1386.** Shall we retain cross-plan item citations for now, leaving reconsideration for later planning work?
~~~~

## Owner · 2026-12-22T11:46:45.395Z · L103608

~~~~text
agreed on all of that
~~~~

## Agent · 2026-12-22T11:46:48.703Z · L103613

~~~~text
I’ll record Q1383–1386, check the affected explanations against each other, and move to the second migration example, transcript review.
~~~~

## Agent · 2026-12-22T11:48:29.755Z · L103674

~~~~text
Recorded Q1383–1386 and verified the current discrepancies experimentally. On a project with an unresolved design citation, `check` correctly refused the record, while `id`, `anchors` and regeneration of the principles collection all succeeded.

The three discrepancies are now marked as implementation gaps. No software behaviour changed.

I consider the validity subject settled for integration.

## Second examination — transcript review

I compared three documents.

- [The design subject](file://<project>/crates/knowledge/methodology/docs/design/investigation-and-review/independent-scrutiny.md#L425)
- [The review method](file://<project>/.knowledge-architect/handbook/methods/review.md#L201)
- [The transcript reviewer brief](file://<project>/.knowledge-architect/handbook/roles/transcript.md)

This is a particularly interesting example because the migration initially lost an important distinction. Two independent reviewers recovered it.

### 1. What problem does transcript review solve?

The current design opens with this reasoning.

> First establish whether the work matches the account the owner received.
> They will direct future work from that understanding. The implementation
> and record can agree with each other while both depart from it. Recovering
> other valuable knowledge comes second.

I think this is excellent. It explains a failure that even thorough independent examination of the resulting project cannot necessarily uncover.

Consider three different discrepancies.

| Discrepancy | Who can discover it? |
|---|---|
| The implementation contradicts the recorded design. | A reviewer examining the implementation and record. |
| The implementation and record agree, but contradict what the owner was told. | A reviewer with access to the discussion. |
| An important discovery was made during investigation and subsequently forgotten. | A reviewer with access to evidence of the investigation. |

The distinction also explains why preserving intermediate messages matters. An agent can give an incorrect explanation during investigation, correct its understanding internally and ultimately implement the right solution without ever correcting the owner's understanding.

### 2. What the migration nearly lost

The earlier record preserved an observation that you valued discovering forgotten knowledge more than discovering harmless additions to a design.

That observation was genuine. However, the migrated subject initially presented it without the later conclusion from Q536–539, establishing the primacy of protecting the owner's understanding.

These are two different comparisons.

| Comparison | Priority |
|---|---|
| Forgotten knowledge versus harmless additional detail | Forgotten knowledge |
| Forgotten knowledge versus a misleading account of the project | Correcting the misleading account |

Both observations can be true simultaneously. Losing the second could have led a future maintainer to redesign the transcript reviewer around knowledge recovery alone.

I find this a compelling example of why our migration methodology needs examination of the discussion and historical context alongside existing records.

### 3. Does the knowledge reach the right readers?

I think the division of responsibilities works particularly well here.

| Document | What it provides |
|---|---|
| Design subject | Why transcript review exists, historical evidence of failures, competing considerations and limits. |
| Review method | When to commission it, what evidence to provide and how to divide a long discussion. |
| Reviewer brief | How to reconstruct what the owner had reason to believe and challenge it independently against the result. |

The reviewer brief even directs the reviewer to establish the owner's understanding before consulting a separate account of the outcome. This protects independence against the implementation influencing their interpretation of the original agreement.

All three accounts agree on the hierarchy of purposes.

### 4. One point I would reconsider

The current design subject says:

> The conversation is the only place where a reader can discover them.

This is too absolute. A forgotten discovery can also survive in an investigation report, an intermediate working document or historical work. Our own recovery demonstrates this repeatedly.

The distinction I would preserve is that **the resulting project alone cannot establish what the owner was told or what was discovered and subsequently omitted**. The conversation is uniquely valuable for the former. Several sources can help establish the latter.

This also gives us a clearer reason for treating the owner's understanding as the primary responsibility of transcript review. It is the capability that would be particularly difficult to replace through other forms of scrutiny.

### Questions

**Q1387.** Do you agree that the restored hierarchy of purposes now captures the intended design?

**Q1388.** Should we make the distinction about sources of evidence explicit in the design subject, as proposed above?

**Q1389.** I would leave the current requirement for transcript review after a design discussion unchanged during this migration. Whether short exchanges warrant an exception belongs in our later examination of the smoke test. Agreed?

**Q1390.** Do you find this division between the design subject, the method and the reviewer brief sufficiently clear? I think it is a useful example of how we should preserve reasoning behind methodology while delivering different instructions to its different participants.
~~~~

## Owner · 2026-12-22T11:53:52.633Z · L103681

~~~~text
agreed on all of that
~~~~

## Agent · 2026-12-22T11:53:56.517Z · L103686

~~~~text
I’ll clarify which evidence can establish what the owner was told and what later went missing. Then I’ll compare the testing rationale with the instructions authors and reviewers actually receive, keeping the broader comment cleanup discussion for after integration.
~~~~

## Agent · 2026-12-22T11:55:03.090Z · L103719

~~~~text
Recorded Q1387–1390. The maintained design now distinguishes evidence of what the owner was told from evidence of what contributors discovered. The existing transcript review requirement remains unchanged.

## Third examination — testing sensitivity

The relevant documents are:

- [Design rationale](file://<project>/crates/knowledge/methodology/docs/design/planning-and-implementation/verification-and-builds.md#L128)
- [Implementation method](file://<project>/.knowledge-architect/handbook/methods/implement.md#L312)
- [Correctness reviewer](file://<project>/.knowledge-architect/handbook/roles/correctness.md)

I find this one particularly instructive because it illustrates both the benefits of the migration and a remaining question about organising design subjects.

### 1. Recovering why the previous methodology failed

The design preserves an interesting historical progression.

1. Requiring a mutation discouraged introducing tests whose usefulness was questionable.
2. Providing a mutation tool made these experiments considerably cheaper.
3. Requiring verification of every claim encouraged agents to manufacture claims that were easy to demonstrate.
4. The combination produced increasingly elaborate verification of increasingly unimportant properties.

The design concludes:

> When a tool lowers the cost of answering a question, look again at who decides that the question matters.

I think this is an important insight worth preserving. It generalises considerably beyond mutation testing.

A mechanical improvement can undermine a methodology that implicitly relied on the cost of an operation to encourage discretion.

This is related to our earlier discussion of tools for renaming knowledge entries. The easier the mechanical operation becomes, the more important it becomes to preserve the judgement that should accompany it.

### 2. What replaces the previous constraint?

I would summarise the current methodology through four questions.

| Question | What it establishes |
|---|---|
| What consequential mistake could someone make? | The purpose of verification. |
| What evidence would settle whether today's change is correct? | Confidence in the present result. |
| What should a future contributor be prevented from breaking? | The purpose of lasting automated tests. |
| Could the proposed test actually detect that mistake? | Test sensitivity. |

The distinction between the second and third questions is particularly important.

An inspection of generated output can establish that today's change is correct. A lasting test of the assembly mechanism may protect hundreds of future changes. There need not be a separate permanent test for every individual addition to the generated output.

The implementation method conveys this well.

### 3. What historical knowledge survived?

The migrated subject preserves several concrete experiences.

- A defective binary survived 198 tests because the test driver executed an older binary.
- A parser rejected invalid input before the test could exercise a second validation boundary.
- Independent reviewers identified mistakes that the author's mutation experiments missed because the fixture happened to give two distinct objects the same role.
- Several realistic scenarios can detect the same injected fault while exercising different interactions.

These are valuable because they explain why apparently reasonable verification techniques can fail. The implementation method teaches approaches derived from them without imposing their particular solutions on every project.

The correctness reviewer also receives an independent responsibility to seek plausible faults the author's verification could have missed.

I found no remaining requirement to produce an exhaustive list of claims or perform mutations for every claim in these instructions.

### 4. Is this still one design subject?

This is the part I would question.

`design@methodology@testing-sensitivity` currently encompasses nine internal headings and roughly 150 lines. Its length is acceptable. However, I think it contains at least three independently useful explanations.

| Potential subject | Problem addressed |
|---|---|
| Choosing what deserves verification | The methodology can encourage extensive demonstrations of properties that nobody needs. |
| Establishing test sensitivity | Apparently convincing tests can fail to detect consequential mistakes. |
| Preserving the reasoning behind tests | Verification evidence can become obsolete, misleading or expensive to maintain alongside code. |

The second would retain the discussion of drivers, observations, oracles, hidden boundaries, overlapping scenarios and independent fault selection.

The first would preserve the historical progression of compulsory claims and mutation testing, and the distinction between present verification and lasting protection.

The third would give us a natural place to conduct our later discussion about sanitising comments.

This is an opportunity to apply our own criterion of **independently useful explanations**. A contributor designing a new verification tool needs the first explanation even if they have no particular interest in mutation testing. Someone reconsidering how test comments are written needs the third without having to reconstruct the entire methodology of test sensitivity.

### Questions

**Q1391.** Do you agree that the recovered explanation of why compulsory verification deteriorated is worth preserving, including the interaction with making verification cheaper?

**Q1392.** I would consider recording the more general lesson about automation changing the incentives under which a methodology operates, somewhere in methodological knowledge. Do you agree?

**Q1393.** Would you favour splitting this subject into the three explanations above? I lean yes.

**Q1394.** For the third subject, I would preserve the established problem and observations now, explicitly leaving the appropriate extent and timing of comment cleanup open for our post-integration discussion.

After this examination, I think we will have covered the three representative migration cases sufficiently to prepare for integration.
~~~~

## Owner · 2026-12-22T11:56:09.778Z · L103726

~~~~text
agreed on all of that
~~~~
