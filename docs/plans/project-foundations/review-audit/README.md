# Review independently and learn from actual work `##review-audit`

Phase 5. Supply the review method and reusable roles, specialized audit,
adoption and retrospective methods and the project's own intake instructions.
Coordinate the mechanics with `item@agent-operations@workflow-integration`
and `item@agent-operations@handbook-generation`.

## Builds

### Independent review (Q524–528)

Choose the conditions for review by asking what independent examination
could reveal. Giving a reviewer the author's full interpretation and an
exhaustive itinerary can reproduce the author's blind spots.

| Source of value | How to make use of it |
| --- | --- |
| Different understanding | Let the reader interpret the task or interface from the material available to its intended audience. |
| Different exploration | Let reviewers choose which dependencies, examples and counterexamples to pursue. |
| Freedom from commitment | Invite someone who has no investment in the chosen approach to challenge it. |
| Concentrated attention | Give a difficult concern enough room for sustained investigation. |
| Different information | Let a cold reader try to use a plan before learning what the authors meant. |

Teach the inward and outward perspectives alongside the comparison of
verification and judgement earlier in this document. The same reviewer
can examine both. For example, check whether tests exercise promised
behaviour, then seek consequential mistakes those tests could miss.
A separate reader can help when an independent starting point matters.

Use understanding, assessment and challenge together. Establish the
purpose and applicable operating conditions. Judge how well the result
serves them. Seek evidence that could defeat the reasoning or expose a
failure. Question the author's interpretation too. An adversarial case
outside intended use matters when it exposes a mistaken exclusion or
another consequence that matters within the project's responsibilities.
A counterexample alone cannot settle what the project should support.

Help the recipient judge a finding.

- What is established? Distinguish a demonstrated defect, a plausible
  risk, an uncertainty, a disagreement about design and an opportunity.
- Why does it matter here? Identify the affected use, commitment, reader
  or future change and the consequence for them.
- What follows? Distinguish necessary correction, useful investigation,
  an improvement that can wait and information worth communicating.
  Evaluate a suggested repair separately from the finding.

Use these questions to guide reasoning and ordinary textual reports.
A valuable review may find nothing to change. Welcome worthwhile leads
without making every improvement a condition of integration or treating
the volume of findings as evidence of thoroughness.

#### Organizing review assignments (Q529–533)

Separate three decisions in both the method and orchestration. A
**responsibility** identifies what to judge. A **technique** helps
uncover problems. An **assignment** gives one independent reader a
particular investigation. For example, a reviewer can examine the
correctness of a parser by devising adversarial inputs.

| Responsibility | Central question |
| --- | --- |
| Fitness for purpose | Does the work meet the actual need under intended conditions and serve the project's direction? |
| Correctness | Does the result work as intended and what supports that confidence? |
| Design quality | Can people understand, maintain and evolve this design for its intended uses? |
| Knowledge integrity | Can future contributors find and rely on the understanding they need? |
| Faithfulness to the undertaking | Did the session address what was requested, respect decisions and accurately represent its work? |

Combine responsibilities where examining the same material helps answer
several questions. Split one responsibility across readers when useful.
A cold reader needs an opportunity to judge the material before learning
the author's interpretation. A specification-first reviewer can derive
cases before seeing the implementation. Other reasons to separate work
include giving a substantial investigation sustained attention and seeking
independent judgements about a consequential choice.

Give sessions concrete examples to adapt when deciding how many readers
to involve and what to ask them. Avoid turning these into dispatch rules.

| Undertaking | Possible arrangement |
| --- | --- |
| Open an issue | One reader checks the substance and whether another contributor can pursue it. |
| Small correction | One reviewer checks the change, its consequences and verification. |
| Significant design discussion producing a plan | A cold reader tries to use the plan. A transcript reader compares it with the discussion. |
| Substantial feature | Give correctness, architecture, project knowledge and the transcript independent attention. |
| Implementation against an external specification | Add a reader who derives expectations from the specification first. |
| Large cross-component refactor | Combine focused technical investigations with examination across boundaries, knowledge review and transcript review. |

Keep transcript review recognizable and independently available. A
coherent result alone cannot reveal an omitted request, a qualification
lost during recording, an invented attribution or a consequential action
the owner should have heard about.

#### Transcript review (Q534–538)

The owner forms an understanding of what happened through participation
in the conversation. Give first priority to checking that the work and
the account the owner received agree. Recovering other valuable knowledge
that has gone unrecorded matters too, with lower priority.

Expect independent transcript review when design was discussed with the
owner. This includes discussions that change only project knowledge or
end without a plan. Otherwise leave its use to the session's judgement.
Consider how much the resulting project alone would leave invisible.

Read the relevant owner and main agent exchanges in full where available,
including progress messages, later corrections and qualifications. Follow
the conversation into the result to find missing outcomes. Work back from
the result and claims made to the owner to check their basis. Use targeted
examination of the tree, history, reports and tool evidence. Look beyond
passages selected by the author. Judge which matters deserved an outcome
and whether they received one. Avoid requiring a disposition for every
remark. A superseded proposal can legitimately disappear.

| Failure mode | What to look for |
| --- | --- |
| Omission | A request, decision, important discovery or follow-up that went missing |
| Distortion | A change of meaning, attribution, scope or certainty, such as a lead becoming an apparent commitment |
| Unsupported assertion | A claim of agreement, verification or completed work that the available evidence cannot sustain |
| Unreported action | A consequential action or decision the owner should have heard about or been consulted on |

A cold reader and a transcript reader can examine a plan concurrently.
Keep the cold reader independent of the discussion and the other reader's
findings. For a closing examination, prefer a point after consequential
review outcomes and repairs so the reviewer can check what became of them.

The current review renderer in `path@transcript@src/command/review.rs`
separates tools from other events. The latter can include injected context
and dispatches. Distinguish the owner-facing exchange from those events.
A recorded agent message alone cannot prove what a particular interface
displayed or what the owner read. Preserve uncertainty when the source
is incomplete or attribution unclear.

#### Protecting owner understanding across exchanges (Q539–543)

An owner may rely on what they learned through participation when
directing later work. The maintained record and implementation could
agree with one another yet diverge from that understanding. Teach this
as the primary reason to examine the conversation. Look for discrepancies
against what the owner was told without claiming to know what they think.

| Material | How to make it available |
| --- | --- |
| Owner messages, agent explanations, progress and answers | Present the primary conversation in order with relevant interruptions and continuation markers. |
| Worker reports | Offer a compact inventory of assignments and outcomes with access to the reports. |
| Tool interactions and journal observations | Let the reviewer retrieve evidence for particular questions. |
| Harness context | Distinguish injected material where the source permits. |

The owner expects a single reader of a discussion as extensive as this
redesign to miss omissions. Offer partitioned and incremental review.
Keep proposals together with replies where possible. Give each reader
the result and a route to earlier and later exchanges. For example, a
reader of the first discussion about moving rejected entries might flag
their disappearance. Later discussion explicitly retired the register.
Look for superseding choices and distinguish a local discrepancy from
a confirmed omission. The main session reconciles across partitions.

An earlier review can cover the discussion it examined. For later work,
consider new conversations, material departures and consequences for
earlier conclusions. Resume a reviewer with the additional exchanges and
changed result where useful. Avoid routinely rereading the whole history.

Apply the same reasoning across review responsibilities. A prior review
addressed a particular state and body of evidence. Ask what subsequent
changes could invalidate. The main session can verify a straightforward
correction directly. Seek renewed independent judgement where a repair
introduces a substantive choice or affects other conclusions. Routine
reporting and acknowledgements alone need no further review.

#### Composing review operations (Q544–548)

Let the session choose assignments directly using the method and its
examples. Replace the classification of changes from which the current
selector infers mandatory reviewers. A general brief lets one reviewer
choose the useful perspectives for a small change. Offer reusable briefs
for fitness for purpose, correctness, architecture, knowledge, transcript
review, cold reading and specification-first examination. A session can
supply a particular question, combine perspectives or ask several readers
to pursue different questions using the same brief.

A project can define a reviewer independently or extend a shared role.
Use the handbook's source, assembly, discovery and validation mechanisms.
Keep the reusable guidance inspectable separately from the request and
materials a particular worker received. The owner identifies Thaum's
own reviewers as a use case. Support that capability without redesigning
Thaum's reviews here.

Keep review and investigation distinct operations. Share assignment
preparation, partitioning, evidence access, execution, reporting and
continuation where useful. A review can examine an existing subject at
a revision without a diff. For a change, identify the comparison range.
Prepare appropriate resources and preserve the independence the selected
techniques need. Keep routine invocations simple.

Teach the distinction between execution success and validity when giving
review guidance. For example, reproduce a reported defect against the
revision in question. A failed worker may have supplied a decisive
counterexample. A successful one may have examined the wrong revision.
Establish separately how much of the assignment was covered.

Report execution status separately from reviewer conclusions. Let the
caller read the reports together or individually, recognize incomplete
work and follow up with a particular reviewer. Prefer a short account
from the reader over inferring the number or severity of findings from
free text. The main session assesses findings and decides what further
work or owner involvement is needed. Completion of the operation alone
establishes no verdict on readiness.

#### Review scope and continuation (Q549–553)

Start with committed revisions. Resolve the subject and any comparison
to concrete commits for the assignment. Show the reviewer what is under
examination and give a concise change summary when relevant. Let them
explore the actual files, commits, patches and evidence in their own
checkout. Avoid preparing the entire patch for every reader. The invoking
checkout can be dirty and work can continue there. Make clear which
revision a report covers. Leave review of uncommitted changes for later.

Use the reviewed revision's project guidance by default. The owner recalls
reviewers running from main under the installed skills and being asked
to read their brief from the branch. Deliver the relevant brief directly.
Assume good faith. When assessing changes to the methodology itself,
consider comparing both editions and examining whether the change would
weaken useful scrutiny.

Keep individual conversations available for follow-up after the group
finishes, subject to native continuation availability.

| Purpose | Example request |
| --- | --- |
| Clarification | Explain which intended use the counterexample affects. |
| Further investigation | Check whether another caller can encounter the same failure. |
| Reassessment | Examine the repair at a new revision against the original concern. |

The owner expects that the original reviewer may be especially well
placed to reassess a repair because they remember why the concern
mattered. This is a judgement to try in practice. A fresh reader can
still help when the original interpretation itself is in doubt. Decide
whether to invite examination before supplying the author's argument
or to discuss competing interpretations directly.

Exercise a dispatch at A with unrelated edits present, a move of the
invoking checkout to B while the reviewer runs, then a targeted follow-up
at B in a replacement slot. Check the revision, comparison, role text
and checkout received on each exchange. Retain the original report
against A and leave other completed reviewers alone.

Further cases to try during planning include an ordinary review without
a scope file, previewing the assembled assignment before paid dispatch and
telling a returning reviewer which instructions changed between revisions.

#### Acting on findings (Q554–558)

| Question | Judgement |
| --- | --- |
| Observation | What does the evidence establish? |
| Interpretation | Is this a problem under the relevant conditions? |
| Consequences | Who or what is affected, how seriously and how urgently? |
| Response | What action, if any, would best serve the project? |

For example, a reviewer can demonstrate a panic. Investigate whether
the input can arise in intended use and what would follow. Even if
the defect is real, validation at the proposed site might be the wrong
repair. Check the applicability of convincing evidence supplied by the
reviewer. Reproduce the result independently when doing so adds useful
confidence. Ask for clarification or investigate further when the
evidence leaves a consequential question open.

Judge integration separately. A pre-existing defect elsewhere can
deserve an issue while the same defect on the new capability's critical
path could undermine the reason to land it. Apply project requirements.
Where an important check remains incomplete, explain which conclusions
are still available and decide whether the uncertainty is acceptable.

Independent scrutiny confers no decision authority. Seek the original
reviewer's judgement on a repair when helpful. Agreement is unnecessary
for resolution. The main session can explain a disagreement, investigate
a competing interpretation, seek another opinion or involve the owner
under the ordinary decision rules.

Tell the owner about consequential findings and repairs, significant
disagreements, unresolved concerns and limits on confidence. Keep the
reports accessible through the journal. Avoid a compulsory disposition
per remark or an exhaustive replay of the review.

### Auditing an existing project (Q559–563)

Keep an audit as a specialized method. Start from a question about the
accumulated state of the project. A change review starts from work
undertaken and follows its consequences. Both can use the same tools.

Retire the dedicated multi-stage audit orchestration in this redesign.
Use investigation and review over existing subjects. Retain the ability
to prepare an inventory, partition it and ask for an examination of the
whole declared scope when the question calls for that. Distinguish what
was examined from what remains uncertain. Do not infer project coverage
from a succession of branch reviews.

A small pass can start with one subject and a few complementary questions.
Try pruning material that obscures useful knowledge, then examine what
remains and what is missing. Apply useful repairs and iterate. Give
particular attention to root causes and interactions between repairs.

| Situation | Technique |
| --- | --- |
| Similar problems recur | Trace what produces them. For example, check whether the guidance would recreate a misleading citation after we remove it. |
| Several repairs appear sound separately | Cross-check their combined effect, following shared premises across components. |
| Reports overlap | Combine related findings while retaining distinct evidence and consequences. |
| An uncertain finding would drive a costly change | Seek independent verification before acting. |
| Investigators repeatedly interpret the same criterion differently and the difference matters | Compare a few common examples to locate the disagreement. Calibration can be particularly expensive. Check whether clarifying the criterion would suffice before commissioning another pass. |

Use the component-by-component record migration as a real trial. Preserve
examples of recurring causes, omissions discovered by later readings,
cross-component interactions and work that did or did not justify its
cost. Use that experience in the later audit redesign. Avoid routine
accounting for each reading.

At adoption and upgrade, examine the knowledge affected by the actual
change. Revisit migration entries that currently prescribe entire audit
axes, setup guidance and follow-up tasks together. A wider examination
can be worthwhile when consequences are pervasive or hard to bound.
Retire obsolete commands, assignments and references to their procedures
alongside the replacement capabilities.

### Adoption and upgrades (Q564–568)

Try a standard installation with handbook additions, project reviewers,
supported registers and backend configuration without writing project Rust
code. Keep the separately configurable Rust gates library available.

Help a new or existing project begin accumulating knowledge. Establish
a usable environment, discuss enough of the foundations to direct initial
work and create the places where contributors can preserve discoveries.
An empty register gives the first contribution a destination. Owners
choose whether and how to undertake additional recovery of older knowledge.
Adoption need not wait for a comprehensive migration or project-wide audit.

Teach contributors working with an incomplete record to locate existing
material outside the new organization, investigate behaviour and callers,
and seek owner knowledge where consequential uncertainties remain. Make
important sources discoverable. Preserve useful discoveries as work reaches
each subject. Absence of a recorded constraint offers little assurance that
none exists, even after years of use. Avoid a mechanical completeness status.

Keep choices about adoption and how to verify the result in the method.
Provide installation, Cargo and harness details as accessible references.
Distinguish prerequisites from optional engineering practices such as
comparing development optimization levels. Give gates, targeted mutation
and history independent installation and usage paths in public documentation.
Exercise each without adopting the methodology or documentation model.

Replace migration-triggered audit obligations with impact guidance.
Help an adopter judge how widely to investigate. For example, retiring
the rejected register involves several distinct questions.

| Question for the adopter | Example |
| --- | --- |
| What changed? | Rejected alternatives no longer have a dedicated register. |
| What can be converted mechanically? | Locate old homes and enumerate references to their entries. |
| What requires judgement? | Decide which reasoning remains useful and where readers will need it. |
| How can we assess the result? | Check references and examine whether shared arguments remain discoverable. |

#### Installation and command ownership (Q569–573)

Keep the standalone klarch executable. Recommend a Cargo workspace with
an unpublished maintenance binary, pinned dependencies, a committed
lockfile and Cargo aliases for full Rust adoption. The owner sees no
clearly better arrangement at present. The committed handbook remains
readable before the first successful build.

Let the embedding program supply its configuration, extensions and
command prefix. Move command dispatch and exceptional cases such as
initialization, manifest-free history, MCP startup, version and checkout
checks and internal execution modes behind a small library entry point.
Exercise both a standalone invocation with no prefix and an embedded
one with a project-selected prefix. Update the generated maintenance
binary and its compiled example together.

Expose mutation and restoration through the standard executable without
requiring the documentation manifest. Keep the independent library and
embedding option. Keep gates as a configurable Rust library. Show how
to compose gates without the documentation checker as well as how to
include it in a full adoption. Defer a declarative gate language.

Keep Rust extensions working for now. The owner identifies Thaum's
enforced verbatim citations as the current reason for this interface
and would prefer eventually covering such needs through built-in
capabilities and manifest declarations. Revisit this with
`issue@knowledge-architect@which-relations-should-guide-knowledge-selection`.
Preserve the ability to use the knowledge model from project tools
independently of how checks are extended.

### Learning from real work (Q580–584)

Make retrospectives discoverable in the handbook. An agent can suggest
one when the work offers particularly useful experience. Leave the choice
to the owner. Drop the automatic offer tied to particular session events.

Offer questions from which contributors can choose. Replace the standing
questionnaire and its required negative answers.

| Question | Examples |
| --- | --- |
| What helped? | A reviewer uncovered an important error. A representation made verification easier. |
| What hindered the work? | Preparing an operation took more effort than the investigation. |
| What went wrong or nearly went wrong? | An assumption failed or a dependency went unnoticed. |
| What could help elsewhere? | A transferable engineering technique, investigation method or opportunity for tooling. |

Preserve circumstances and consequences from actual work. A contributor
may be well placed to describe a difficulty while lacking the context
to design a remedy across projects. Accept a useful observation on its
own. Distinguish the observation from interpretations and leads. For
example, three requests for the same costly experiment could suggest
that readers could not find prior results. First check whether independent
reproduction served a purpose.

When assessing feedback, trace the cause before prescribing a change.
Did knowledge exist, reach the reader and influence their decision?
Examine what happens when someone follows the guidance faithfully.
Consider removing or relaxing a requirement, improving discovery,
offering an example or automating mechanical work. Accept residual
fallibility where intervention would cost more than it helps. A useful
practice can deserve a reference without becoming a shared requirement.
Keep the distinction between an observed result and a predicted benefit.

#### Preserving reports and learning over time (Q585–589)

The owner often sought feedback before releases to learn how newly
introduced methods worked. In their experience, offering a retrospective
at merge regardless of events, together with the compulsory questionnaire,
produced too many reports. Uniform processing made large batches expensive.
Keep collecting an observation independent of deciding when to act on it.

Separate audiences. A project may want local feedback on its own practices
and a contributor may want to share experience of the common methods or
tools. Produce either report, both or neither according to purpose. A
discussion and an immediate local improvement can suffice. Respect local
collection and archive preferences. For an owner developing both klarch
and adopting projects, feedback can reach the maintainer locally.

Use freely organized Markdown. Identify the circumstances and relevant
versions where known. Keep useful supporting evidence and qualifications.
Short identifiers can make it much easier for the owner to discuss several
observations. Offer them when helpful without requiring an identifier scheme.
Prepare a self-contained shareable account when appropriate. Keep private
project material local and obtain authorization before external transmission.

Preserve reports selected for the repository as frozen historical evidence
under the project's publication policy. Keep the report recognizable as
an account of the conditions at the time. Record later interpretations,
corrections and decisions separately. A local original can remain private
even when an approved extract enters Git.

Use ordinary investigation, design, issues and planning for intake.
Compare the reported conditions with the current version. Examine the
interaction of local and shared instructions. Look for independent
occurrences of a common cause across reports. Work by subject over time.
A large investigation can use a working document. Retire the compulsory
committed analysis per received file and per-finding outcome ledger.

Preserve the distinction between mistakes caught during work and problems
that escaped. Retire automatic escalation after a fixed recurrence count
and routine tallies of review rounds, repair commits and owner corrections.
Start a measurement with a decision it could inform. Identify observations
that could discriminate between explanations, collect them mechanically
where useful and preserve limits on interpretation. Reconsider collection
when its purpose disappears. Reconcile existing series and open issues
without invalidating observations made under the earlier procedure.

#### Keeping experience available for exploration (Q590–594)

Separate collecting reports, exploring them by subject, investigating
causes and improving the project. A question about review costs can draw
on many reports while leaving unrelated observations in each untouched.
Receipt creates no obligation to process or close a report.

For a local pending directory, separate intake from analysis. At intake
the maintainer selects shareable reports or approved extracts and commits
them to the collection with their original context. Archiving the local
copy can mark receipt independently of analysis. Explain how owners can
adapt personal delivery instructions. Leave private settings and existing
pending files alone.

In knowledge-architect, keep selected reports frozen in a tracked
collection so a fresh checkout can search them with ordinary tools.
This differs from occasional recovery of a transcript from Git history.
Keep an introduction explaining the provenance, purpose and limitations
of the collection. Treat the accounts as evidence of earlier circumstances.
Keep their original claims and citations out of current documentation
checks and the graph of maintained dependencies. Exercise a frozen report
quoting an obsolete identifier and a maintained entry with the same
broken citation. Keep the introduction itself under ordinary checks.

Recommend short identifiers within a report when they help someone
refer to observations in discussion. Invite targeted feedback on a
methodological experiment, particularly during real work before a release.
For example, ask which review preparation steps helped reviewers begin
investigating and which consumed effort without helping. Let the question
end with the experiment. For this redesign, ask where discretion led to
sufficient independent scrutiny, what reviewers could investigate on
their own and whether lighter guidance left recurring omissions. Seek
concrete episodes from actual work.

Leave the existing private collection in place. The owner is unsure
whether importing reports about substantially superseded methods is
worthwhile. Decide separately if a concrete investigation would benefit.
Do not infer authorization to publish from the choice of storage for
future reports. No automatic retirement schedule was agreed. The owner leans
toward eventual retirement. Grouping by methodology generation could
let readers exclude superseded experience from ordinary searches while
keeping it available for investigation.

#### Retrospective collection in this repository (Q596)

Reuse `path@knowledge-architect@docs/retrospective-reports/`. Revise its
introduction and the local intake and project instructions together. Keep
the introduction checked. Put frozen reports in a separate reports
subdirectory. Try excluding that subdirectory from the walk when the
first report creates it. Check the effect on both search and validation.

## Claims

Reviewers can investigate independently, report a finding that survives
a partial examination and reassess a repair. An adopter can begin with
empty homes. Receiving a report imposes no mandatory analysis campaign.

## Fixtures

Compare an issue-only change and a substantial design affecting several
components. Include a worker whose report contradicts the summary and a
frozen report citing superseded knowledge. Exercise the introduction and
its referenced setup instructions without an existing working build.

## Audit subjects

Inspect review assignments, reassessment, audit, retrospective intake,
release and contribution guidance, local customization and private data
boundaries. Check the actual role text and the owner's visible account.

## Fails alone on

A review can reward procedural compliance while missing a defect. Compare
against the intended use and inspect knowledge beyond what was supplied.

## Premises that expire

Recheck consumers after a brief or scope change. Defer wholesale audit
redesign. Let evidence from the first reports inform collection policy.
