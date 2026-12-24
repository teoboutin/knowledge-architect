# How this project learned to set goals, and what other projects can take from it

This report asks what teaching material on foundations should offer a project that starts from nothing, and one that has lived with its goals for years. It reads the current page `.knowledge-architect/handbook/references/foundations.md` and its reviewer role `.knowledge-architect/handbook/roles/foundations.md` against the history that produced them.

## Conclusion

The current page holds sound tests and a sound rule on authority. What it leaves out is mostly why those tests are needed and when to reach for them. Five gaps matter most.

1. **Intent often forms in response to consequences.** The page opens by asking the owner to describe success. In the history, several purposes appeared only once the owner saw what a wording would do, or lived with an agreed set for a day.
2. **The pull towards a specification is unexplained.** Our own design record explains it well. An adopter does not receive that record. The page never says that a test of success belongs outside the goal.
3. **A mature project gets no signs to look for.** The page applies when someone already wants to reconsider. Nothing helps a contributor notice that a goal has started to mislead.
4. **Agreement was repeatedly mistaken for completeness.** The owner twice reported having nothing to add, then supplied a purpose that changed the reading of several goals.
5. **Showing the reach of a wording disappeared with the procedure around it.** The old procedure was too heavy. The protection it gave against hurried approval still matters.

I recommend adding a worked case and a few recognisable situations. I would not add steps.

## Evidence and how far it reaches

| Source | Locator used here | Limits |
| --- | --- | --- |
| Discussion of 15–22 December 2026 | Message numbers such as L27238, with question numbers | Text only. Tool results are absent, so an agent's report of a finding is testimony unless I checked it in Git. |
| Git history | Commit and file | Commit messages were mostly written by agents and paraphrase the owner. |
| Earlier review records | Files at a commit | Owner replies are quoted there. I read selected parts of two records of about 5,000 lines each. |

Question numbers restart in the first two days, and other series such as R1 to R17 or Q1 to Q96 belong to November reviews. I therefore pair every December number with its message.

One person owns the project, develops the method and is its main user. Nearly everything below comes from that situation. No evidence shows an unrelated team using the current page. I mark my own inferences.

## What happened

I counted goal headings and words in the goal files at each commit, excluding test projects.

| Commit and date | Goals | Words | Goals containing “It is met while” |
| --- | --- | --- | --- |
| 831519e8b, 1 October | 12, of which 7 for the whole project | 930 | 0 |
| 25410cd92, 31 October | 31 | 5,869 | 31 |
| cb8d5a22e, 10 November | 54, of which 21 for the whole project | 19,045 | 54 |
| 1561d6125, 10 November | 21 | 3,562 | 0 |
| b587c252d^, 19 December | 24 | 3,958 | 0 |
| b587c252d, 19 December | 26 | 1,777 | 0 |
| fac1c2216, 22 December | 27 | 1,943 | 0 |

**Short purposes came first.** The seven project goals of 1 October read much like today's. They said what the project was for and gave no measure. The clause “It is met while” entered the goals the next day at 7dfe8fd56, when every component had to state goals.

**Reviews then made goals precise.** A written standard and an independent reviewer arrived on 30 October. They answered a real failure. In another project of the owner, nine goal changes had been needed and the drafting step had caught none of the defects. The owner said they had approved those goals in a rush because the proposals read well (0701be4dd, `crates/agent-skills/docs/design/goals.md`, and 03d6ad224, `docs/plans/specs/goal-standard-and-review.md`).

**The owner named the damage in November.** They said goals had become “too detailed, often to the point of clashing with design territory” and blamed a procedure that “still pushes to close any ambiguity with the review rounds” (d687aa431^, `docs/plans/milestones/goals-at-the-root/README.md`, argument 2). Fifty-four goals became 21. Measures, fixed lists of cases and component goals all left.

**The problem returned in December.** Two goals were being revised to limit what gets recorded. Three review rounds produced 9, 13 and 6 findings, nearly all about a test the drafts had absorbed. After answering five questions and receiving five more, the owner stopped to say that most of it was design (2589d814d, `goal-setting-draws-design-into-the-goals.md`, and 4eb69e1f1).

**A conversation about kinds of knowledge replaced the procedure.** Between L27090 and L39616 the owner and agent separated goals from principles, assumptions, evidence and design. They drafted the whole set, had it read against the discussion and adopted it at b587c252d. One goal was reworded a day later at 2d1f447a0. Another was added two days later at 3f8e66cf7.

## Why the pressure points towards a specification

### The mechanism

Each step was reasonable when taken alone.

1. A goal binds, so its wording deserves care.
2. A reviewer looks for wording that can be read two ways. Almost any substantial sentence can.
3. The easiest repair adds a qualification.
4. The qualification is new binding text, so the next reader examines that too.
5. Only the owner can settle a goal, so each detail becomes a question for them.

In one review, 25 of the 28 serious findings in the third round concerned words added by repairs in the second (5c7233791, `crates/agent-skills/docs/design/goals.md`, “goal-review-stops-on-old-wording”). The total had fallen from 165 to 71 to 44 (2ddb8ae06, c97ae179b, 0e23e5fb9). Over the same two days the set grew from 10,215 to 13,439 words while gaining one goal, comparing 2ddb8ae06 with 7516c1390. A falling count looked like progress while the goals grew.

### Testing that explanation

The discussion offers a simpler account at L27936 and L27970, in which the project inherited a specification template. The history only partly supports it.

| Claim | What the evidence shows |
| --- | --- |
| The first version was shaped like a specification (owner, L27936, from memory). | Partly right. The early instructions already asked what would show a goal met. The seven project goals of 1 October carried no such clause. The shape grew quickly from the second day. |
| The template caused the detail. | Incomplete. The template was gone by 10 November and the spiral returned on 13 December. |
| Repeated review always inflates goals. | Contradicted. The thinner November set went from 78 reported findings to 20 to 13, with none blocking in the third round (5c7233791, `docs/goal-reviews/2026-11-10-goals-at-the-root-review.md`). |
| A mechanism inside the draft feeds the spiral. | Best supported. The early November goals carried measures and the December drafts carried a test. The set that settled quickly had largely been cleared of both. |

My reading is that review amplifies whatever a draft contains. Give it a purpose and it checks fidelity. Give it a mechanism and it perfects the mechanism. This rests on three episodes and the model doing the reviewing also changed, so it remains a hypothesis.

One further detail deserves teaching. The instructions already said to keep design out of goals and offered a test, which asked whether a sentence would still make sense in an empty project. The offending text passed it (2589d814d). A statement can be free of implementation names and still be a mechanism.

### Other sources of invented content

- **Required slots get filled.** When every component had to have a goal, several goals merely described how that component fitted the current split (d687aa431^, arguments 5 and 6). When a table asked when each kind of knowledge leaves, agents wrote that a goal leaves when it is achieved, as if it then stopped mattering (L75317).
- **A useful method gets promoted for its importance.** The rule that mechanical tasks belong to tools became a goal because it applied everywhere. It then needed exceptions (L27231).
- **An approximation gains authority.** Requiring a citation wherever knowledge “bears on” work began as a stand-in for a notion nobody had yet worked out (L27717, L27722).

## Methods that changed an outcome

### Offer the same outcomes without the disputed property

The question is whether the owner would still want a property if a better solution met every other purpose without it (L27231, accepted at L27238).

It changed the goal about rendering documents as a linked site. The owner replied that they had never clarified it well enough. They wanted people to explore a project, and now imagined an interactive viewer. They also wanted documentation for users of scientific software. A later question separated publishing for outside readers (Q38, L27853 and L27860). One goal about a form became two about purposes, `goal@human-exploration` and `goal@publish-documentation`.

**Limits.** The hypothetical must include the real costs. Asked about storing the record outside the repository, the owner called the experiment “kinda flawed” because a second service would itself bother them most (Q64, L28758). The question also says little about a project's central purpose, where no other purpose remains to compare. An answer that includes reasons does not turn a goal into design. Early on the owner thought a goal could not really be defended (L27209). They later agreed that goals have reasons and that explaining them is no problem (Q39, L27936). The later position holds.

### Imagine a welcome contribution

Would the owner refuse a contributor who added support for another case at no cost to existing users? The owner invented this test when asked whether Git and linear history were goals. They would merge such a change. The conditions had been written down so that designs would not be faulted for failing outside them (Q19, L27729).

That moved both conditions into assumptions. A whole scope goal had previously said that nothing would be built for a project with merge commits and that anything existing only for such a project could be removed (5c7233791, `docs/goals/adoption.md`).

**Limits.** A free contribution can still bring maintenance. The agent added that caveat at once (L27734). The test finds the difference between a promise, a silence and a refusal. It cannot say which one the owner should choose.

### Show consequences before asking for a statement

This is the strongest lesson the current page omits.

In early November the owner reported that their intent for a new component did not exist in a form they could state. It formed as consequences were shown. What helped was a goal shown under a heading that claimed the whole purpose, a criterion applied to every existing case and a list of what a rule would also exclude. The table of cases revealed that the draft had the default backwards (2295bd4d1, `goal-setting-has-no-step-to-discover-an-intent-the-owner-does-not-hold-yet.md`).

The idea was dropped on 10 November because thinner goals seemed to need it less (d687aa431^, “goal-discussion-before-the-draft”). December suggests the need survived.

- Shown a candidate and asked about it, the owner replaced a site with exploration (L27238).
- Shown a combined heading, they saw that small teams mattered more than Rust and that the two should separate (L39392).
- Asked how unstated scope should read, they supplied the contribution test (L27729).

**Limits.** The candidate can anchor the owner. Offering two that lead to different futures, and inviting a third, reduces that risk. The value came from the contrast, so I would not revive a mandatory discussion step.

### Ask whether a substitute would satisfy

The owner first valued design discussion because they could supply knowledge agents lacked. They later tested that explanation themselves. A questionnaire could collect the same facts, so it could not be the real reason. Taking part was how they came to understand their own software (L32088). This produced `goal@owner-participation-in-design`, separate from authority and visibility.

The move is to take a stated reason, imagine something cheaper that satisfies it and ask what would be missing. It reaches purposes the first two tests miss, because nobody had yet proposed the property to be tested.

### Read the draft against the conversation

The owner suspected that reasons had been lost and asked for readers who would not apply the old standard (L39392). Two independent readers compared the draft with the discussion. Both found that the case for small teams had lost its main argument, that agents make thorough documentation affordable as well as necessary. One found two commitments that had been weakened, bringing unsuspected constraints to a reader's attention and letting adopters build their own tools (L39541). The change is visible between 43194ecd0 and f25a5f3a7 in `docs/proposed-goals.md`.

An earlier reader had compared the draft mainly with an inventory made from the discussion and found different problems (L39385). The original exchange was the better evidence, since a summary has already lost what its author overlooked.

**Limits.** This finds what was said and lost. It cannot find what nobody has said. It also depends on the exchange surviving.

### Explain a reason when its absence would mislead

The agreed criterion was to include a motivation when a reader would otherwise be likely to misunderstand what the owner wants or why a distinction matters (Q234, L39541 and L39548). It avoids a required argument field, which would invite invented arguments. Facts supporting the motivation stay correctable elsewhere (Q39, option C).

### Try withdrawing part of a goal

Could the owner give up one part and still want the rest? If so, separate headings let them revise each independently (L27929). This is why exploration and publication stand apart. Our design record keeps the test. The page does not.

## Which old protections still matter

| Old mechanism | What it protected | What to keep |
| --- | --- | --- |
| Cases each goal requires, admits and excludes, shown before a ruling | Owners approving pleasant wording without seeing its reach | Show one or two consequential cases beside the wording. Leave them out of the goal unless readers would otherwise go wrong. |
| A fresh reviewer with every relevant statement | Drafters failing to notice their own overreach | Keep. The current role already starts from the discussion. |
| Sorting each sentence of a removed goal | Losing knowledge that had nowhere else to live | Follow what readers relied on. The full sorting produced a 5,027-line record for 54 goals and suits an exceptional rewrite at most. |
| Counting findings to decide when to stop | Reviews without end | Drop the count. Ask what each finding would change in what the project owes. |
| Exact approval of every phrase | Agents changing commitments quietly | Settle meaning with the owner. Let faithful edits proceed (Q43, L27977). |
| Marking a goal as the owner's words or an agent's proposal | Approval being mistaken for authorship | Keep during the discussion. |

The fourth row has a boundary. A clean round proves little, and stopping on the owner's word proves nothing about remaining defects. The page is right to rely on the owner's judgement of the whole.

## Revisiting goals in a mature project

### Why a misleading goal stays hidden

The owner explained that sessions never argue against a goal because nobody asks them to, so “a goal producing a wrong direction never surfaces” (L27238). Conflicts came up only when the owner happened to request something incompatible, and goals written in those moments often came out badly (L27250). The page now allows a challenge. A contributor still has to notice the occasion.

### Signs seen here

| Sign | What it turned out to mean |
| --- | --- |
| Work grows steadily to satisfy one commitment. | In another project a goal required rejecting invalid saved states. Validation grew to roughly 15,000 lines because deciding validity was practically impossible. The owner finally removed the feature. They warned that they might be overstating the story (L42360). |
| Unrelated choices cite the same goal. | Ordinary owner preferences were justified by the goal on owner authority, which existed to shape the product (Q97, L29141). |
| Caution seems out of proportion. | Strict privacy handling had escalated from that same goal, in the owner's view (L38293). |
| A redesign serves the purpose and breaks the words. | Replacing installed skills with a handbook would have breached a goal that required one skill per activity (cb8d5a22e, `crates/agent-skills/docs/goals.md`). |
| Every new case needs a goal edit. | The owner asked that the list of supported tools live in design because they did not want to reword the goal at each addition (L96, 44166974c). |
| A need recurs with no goal behind it. | Repeatedly redefining Git and verification procedures revealed a wish for a common workflow, distinct from good methods (L75728, Q922, L75872). |
| A method keeps producing an unwanted effect. | The owner attributed excessive recording mainly to the wording of the goals (L43199). |

These are prompts for investigation. A goal can demand growing work because it is worth the cost.

### An approach that worked

**Recover what the goal was protecting before judging it.** The rule against stating anything twice looked like overreach. Its history showed two concerns, reading cost and copies drifting apart, and an earlier inventory with nine inconsistencies across about ten texts (L27853). The rigid goal went and the concern survived as guidance.

**Look at what people derive from the goal as well as at its words.** A goal can be well phrased while designs claim more authority from it than it gives. Decisions that reject an alternative on its authority are the most revealing.

**Begin from present purposes, then compare with the old set.** The agent proposed this order so that missing purposes could appear (L27722). Starting with the old entries mostly yields better versions of them.

**Work on goals and consequences together.** Preliminary design clarified the goals here, and goals in turn redirected design. Waiting for one to finish would have blocked both (L27929, L39071).

**Follow a promise that changes status.** When the goal about tools became a principle, citations still resolved while the promise that the project would supply a command had lost its basis (`crates/knowledge/methodology/docs/design/project-knowledge/discovering-valuable-knowledge.md`, “maintaining-affected-knowledge”).

**Leave the result open.** On 17 December the owner said they had nothing new to bring (L27354) and saw nothing missing (Q59, L28697). The purpose of participation arrived the next afternoon (L32088). A goal adopted on 19 December was reworded on the 20th because it described documentation only through the difficulty of recovering knowledge (Q661 and Q669, L63281, L63396 and L63403). Neither was a failure of the earlier discussion. Using the goals raised questions that reading them had not.

## What transfers and what belongs here

| Transferable | Particular to this project |
| --- | --- |
| Classify a claim by what gives it authority and how it can be challenged. | Five named kinds with these homes and citation forms. |
| Test a property against alternatives with honest costs. | The answers on Rust, Git and repository storage. |
| Distinguish a promise, a silence and a refusal. | Welcoming other version control systems. |
| Read the draft against the original conversation. | Using two agents from different vendors, and archiving transcripts. |
| Let the owner read the whole set. | One file with 27 goals. The number carries no lesson. |
| Keep goals clear of component structure where that structure is only a design choice. | A ban on component goals. A product made of separately promised parts may need them. |
| Let agents raise a conflict while the goal stays in force. | Broad authority for agents to revise principles. |
| Preserve participation where understanding matters. | Making it a goal. Another owner may want only results. |

The last row matters. This owner values taking part for its own sake. A teaching page should help another owner discover their own position without assuming this one.

Two cautions apply to other settings. A regulated product or a contract may need the precise, testable obligations this project removed. The owner and agent both saw specification as a legitimate separate activity (L27977, L27999). And with several owners, the tests here can expose disagreement that they offer no way to settle.

## Current page compared with the evidence

| Topic | Page today | Assessment |
| --- | --- | --- |
| Authority and challenge | A goal stays in force until the owner rules. Conflicts are raised. | Well supported. |
| Tests for goals and boundaries | Present, with operating cost included. | Well supported. The welcome contribution example is close to the original. |
| Trying another implementation | Uses the website case. | Good. It gives the result without showing how the purpose emerged. |
| Discovering purpose | Questions to ask the owner. | Misses intent that forms through contrast. |
| Measures of success | Not mentioned. | Consequential gap. Newcomers commonly expect goals to be measurable. |
| Splitting goals | Suggests lists and headings. | Lacks the withdrawal test. |
| Reviewing ambiguity | Asks what each reading changes. Accepts several designs. | Good. Lacks the reason, so a later editor could remove it as vague. |
| Whole set review | Looks for lost purposes. | Good. Could say that a summary is weaker evidence than the exchange. |
| Occasions to reconsider | Starting, redirecting or examining the whole. | Lacks signs from ordinary work. |
| Afterwards | Reconciles references and displaced knowledge. | Good. Could name promises that change status. |

The role has a related imbalance. It asks for missing purposes, exclusions, mechanisms and impossible obligations, which matches the history. It does not tell a reviewer that proposing an extra qualification can itself cause harm. One sentence there may do more than any change to the page.

## Points to discuss

I suggest settling the first two before drafting.

**1. Should the page open with a contrast instead of a question?** A short exchange could show an owner asking for a website, two candidate futures and the owner discovering that exploration and publication are separate wishes. I lean yes. It teaches the questions by showing one at work. The risk is that readers imitate the example's topic.

**2. How should we explain the pull towards a specification to someone who never lived it?** I would show one goal gaining a measure, then an exception, then a definition, and finally forbidding a better solution. The one skill per activity goal is a true and compact case. I would place the warning beside review, where the harm occurs.

**3. Where should a new project put its test of success?** Many owners will offer a measurable target. I would accept it as useful, ask whether a better solution could fail it and keep it in design unless the number is itself the promise.

**4. Which signs belong in the page, and which in Audit?** A contributor meets these signs during ordinary work, while an audit can look for them deliberately. I would put three or four in the page and point Audit to them.

**5. How much reach should an owner see before agreeing?** One surprising case per consequential goal may be enough. The earlier full listing cost attention, and nobody measured whether owners used it well.

**6. What should a small new project skip?** The history says little here. The seven goals of 1 October took 12 weeks and several rewrites to return to a similar shape. I would tell a newcomer to write a few purposes, begin work and expect to revise them.

**7. Do we want to say that agreement is provisional?** I lean yes, with care. The goal binds now, and later discoveries are expected. Without both halves readers may either freeze the goals or treat them lightly.

A fresh reader could try this draft wording for the second point.

> A careful review can make a goal worse. Each doubtful phrase invites
> a qualification, and each qualification is one more thing the project
> must obey. Before adding words, ask whether the owner cares which
> reading a contributor chooses. If either would serve the purpose,
> leave the choice to design.

## Gaps and open questions

- **Use by other projects is untested.** Trials so far checked that text reaches an adopter. None showed an owner setting goals with this page.
- **Better models or a better method?** Both changed between October and December. The history cannot separate them.
- **The large validation story rests on testimony.** I did not examine that project.
- **Whether signs would have led to earlier discovery is unknown.** I collected them afterwards, knowing how each case ended.
- **Goals that were right to be strict are underrepresented.** The discussion concentrates on goals that misled. Authority over purposes and irreversible commitments stayed firm throughout, which suggests strictness worth keeping, though nobody examined it for this purpose.
- **My reading was selective.** I followed the main exchanges on foundations closely and searched the rest by vocabulary. An objection phrased in other terms could have escaped me.
- **Nothing was run beyond reading and counting.** I made no build and changed no tracked file. The word counts include headings and introductions, so treat them as a measure of scale.
