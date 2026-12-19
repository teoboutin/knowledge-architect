# Preserve useful knowledge as it emerges `##knowledge-recording`

Phase 5. Write the record method, issue guidance and optional preservation
examples. Use the five kinds in the milestone and the typed readings from
the structural work. Apply the result during the phase 7 migration.

Throughout this slice distinguish retiring a form for new writing from
ending support for reading it. Follow the window in
`item@project-foundations@register-transition`. Keep legacy rejected and
tripwire homes, location declarations and their references readable
under the flag, with the necessary query support. Accept both issue
forms there. Disabling the flag here in phase 7 leaves that support
available to adopters. Removing it is a separate later change.

## Builds

### Recording knowledge (foundations Q55, Q73–83)

Capture useful knowledge as it arises. A discussion can establish a
principle or uncover a mistaken premise even when no implementation
follows. Preserve a reason while participants can still distinguish what
they observed, inferred, preferred and left uncertain. At completion,
reconcile what was proposed with what was learned and built.

| Situation | What can enter the shared record now? |
| --- | --- |
| A principle or operating assumption already guides work | Explain its grounds, scope and limits as soon as it is settled. |
| An existing claim conflicts with what we find | Expose the discrepancy in an issue while investigating whether to change the record, the implementation or both. |
| A proposed change awaits implementation | Keep the intended behaviour in the plan. A branch can prepare the record alongside the code. Check what is true before integrating it. |

#### Recognizing knowledge during work (Q471–472)

Encourage generous discovery and selective preservation. Notice what
changed your understanding while you can still remember how the subject
looked before the investigation. The working document and journal can
hold more than belongs in maintained records. A lead can help today's
investigation and have served its purpose by the time the work ends.

Choose a useful angle when looking for overlooked knowledge. These are
examples. There is no need to answer them all or log each discovery.

| Starting point | Question |
| --- | --- |
| Initial understanding | What surprised me or corrected my first reading? |
| An informed newcomer | What would general expertise lead someone to assume incorrectly here? |
| An appealing alternative | What local circumstance makes it unsuitable? |
| Dependencies | What has to remain true for this to work? |
| Architecture | What would someone need to understand before changing this safely? |
| Investigation | What took effort to establish and might be needed again? |
| Owner participation | What did the owner bring that we could not have found independently? |
| Future change | Under what circumstances would this choice cease to serve its purpose? |

#### Judging what to preserve (Q473–475)

Use three distinct judgements when preserving something.

1. **Classification.** What does this tell us? Distinguish the kind of
   knowledge from its subject. A compatibility concern might express an
   owner goal, an observation about a consumer or a decision about migration.
2. **Retention.** What might a future contributor miss, misunderstand or
   need to rediscover? What unwarranted constraint could this account
   suggest? Preserve consequential reasoning even when another argument
   for the same choice seems easy to reconstruct.
3. **Placement.** Where would someone facing that question find the
   answer? Keep explanations together when readers need them together.
   Separate material that people use or revise independently.

Architecture can be worth explaining even when nobody disputed a choice.
Distinguish descriptions from commitments where confusing them would
affect future work. Preserve the actual basis for a choice, including a
tie, preference or remaining doubt. Avoid inventing rivals to justify a
decision or demanding an account of every detail left out.

Weigh three considerations for retention. Their relative importance
depends on the situation. Use them again when pruning existing records.

| Consideration | Question |
| --- | --- |
| Consequence of omission | What mistake, lost understanding or repeated work could result? |
| Difficulty of recovery | Would the next reader suspect the fact matters, know where to look and be able to establish it reliably? |
| Cost of preservation | Could the account drift, obscure something more important or turn an incidental choice into an apparent obligation? |

A Git behaviour may take seconds to reproduce once suspected and hours
to identify as the cause of a failure. Once a decision merits keeping,
preserve its actual reasoning with it. Applying another retention test
to the reasoning can leave future contributors with a rule they can
explain plausibly in several incompatible ways.

Teach omission through contrasting examples. The detail's role in later
work changes the judgement even when the kind of detail stays the same.

| Detail | Why one might leave it out | Why one might keep it |
| --- | --- | --- |
| A sequence of re-exports | A reader can follow the path from a known public type. | A supported import path can be a compatibility commitment even if the defining crate changes. |
| An investigation command | A routine search served only to locate a definition. | Unusual flags may be essential to reproducing the conditions behind a measurement. |
| An implementation detail | A translation of a loop into prose adds little. | The order of operations may avoid a failure that a plausible simplification would reintroduce. |

These examples grant no general exemption for such details. Avoid
requiring an explanation for every omission.

#### Organizing design entries by subject (Q476–480)

A **subject** is a coherent question a reader brings to the design.
Make the entry the unit that answers it. Choose a heading that helps
readers find the answer and anticipate what they will learn. A question,
a topic or a statement of behaviour can all work. Keep an addressable
slug. Several choices with different grounds can contribute to one answer.

| Kind of explanation | Reader's question |
| --- | --- |
| Architecture | How do these parts fit together? |
| Behaviour | What happens in these circumstances? |
| Commitment | What should future changes preserve? |
| Reasoning | Why does this design serve the project's purposes? |
| Constraint | What limits the viable alternatives? |
| Deliberate absence | Why leave this apparently useful capability out? |

These explanations can coexist. Where a description might appear binding,
explain which properties matter to preserve and why. A reader can use
the description of today's mechanism to understand what replacing it
would affect. Describing it creates no commitment to retain it.

| Consideration | Keep together when… | Separate when… |
| --- | --- | --- |
| Understanding | The pieces explain each other. | Readers usually bring distinct questions. |
| Evolution | Changes call the whole explanation into question. | The parts change independently. |
| Reference | Readers rely on the combined explanation. | A part needs a precise, independent address. |

Give understanding priority when the signals disagree. Try reading the
proposed entries in isolation. What would each reader have to reconstruct?
What unrelated material would they have to work through?

For example, “How do redaction terms match text?” brings together
`design@transcript@term-matched-literally` and
`design@transcript@terms-matched-whatever-their-case`. Explain why
punctuation is literal and why capitalization can vary. The term
`a.b` matches `A.B` and leaves `axb` alone. The example exercises both
choices. The mutation command can stay in history. By contrast,
`design@worktree-pool@a-failed-feature-run-leaves-nothing-of-its-own`
answers a distinct recovery question for someone investigating a
checkout left behind after creation failed.

The old guidance assigned much of this organizing role to level-two
headings above individual decisions. Distinguish the new meaning of
subject from that historical grouping when revising the foundations
plan and migrating entries. For example, “The redaction” in the transcript
design covers matching, configuration, failure behaviour and more.
Combining that entire section would bury several independent answers.

#### Navigation and responsibility for knowledge (Q481–485)

| Structure | Reader's use |
| --- | --- |
| Component | Identify the domain of responsibility. |
| Design document | Navigate a large domain in manageable parts. |
| Level-two section | Browse related subjects and see their context. |
| Level-three entry | Find an addressable explanation of one coherent subject. |
| Structure within an entry | Follow the explanation in a form suited to it. |

Keep sections available for exploration and partitioning. Sharing a
section alone implies no particular dependency or obligation to read
every sibling. After migrating the record, revisit whether grouping helps
retrieval. Compare what readers would miss and how much they would read.
The former query register's subject expansion comparison covered searches
from 2026-11-10 to 2026-12-02. It reported selecting 32.6% of the entries
instead of 9.9% and reaching roughly six more independent direction
changes. It measured the old organization. Consolidation changes the meaning of an entry count.

Ask where a reader would look, who determines whether the account stays
true, which changes should prompt reconsideration and who else needs it.
Keep the authoritative explanation with the component responsible for
the subject. Use a common enclosing component when the responsibility
itself is shared. Multiple consumers alone do not establish that.

For instance, explain the compatibility commitment where the project
defines its consumer interface. Where an internal crate defines an
exposed type, help maintainers discover the commitment and understand
its local consequence. Avoid maintaining the same promise in both places.

Would someone need this knowledge before encountering the code? An
inline comment can explain a surprising expression. API documentation
can tell a caller how to use an operation. Someone selecting an algorithm
may need the reasons behind the existing choice before opening its only
implementation. Conversely, repetition across many sites alone gives
little reason to create a design entry.

#### Maintaining existing knowledge (Q486–490)

Choose a slug for the enduring subject where possible. A heading helps
readers recognize the current explanation. The content can change as
understanding and commitments evolve. Keep the slug while it identifies
the subject accurately, even through a reversal. Reconsider it when the
scope changes, entries split or merge, or its wording suggests a false
answer. For instance, a name such as `feature-creation-recovery` allows
the circumstances in which a failed command preserves a checkout to evolve.

Identify what changed in meaning. A few words can reverse a commitment
while a substantial rewrite can leave every commitment intact. These
situations can overlap.

| Change | Useful response |
| --- | --- |
| Clarification | Improve the explanation and check that its meaning survives. |
| Correction | Establish what should be true and repair the discrepancy. |
| Extension | Check that the existing reasons and limits cover the new case. |
| Reconsideration | Reassess the choice and the consequences of changing it. |
| Reorganization | Preserve useful knowledge and redirect references by what each reader needs. |
| Retirement | Remove obsolete material and examine surviving dependencies. |

Follow incoming citations directly. For instance, `klarch show` on the
literal matching entry identifies both the configuration explanation
and the comment at the matching implementation. A changed matching rule
could affect them differently. Keeping a slug lets readers follow the
same links throughout the investigation. A checker can resolve every
link even when a caller's inference is now false.

When a premise or commitment changes, examine the conclusions and
implementations that could depend on it. Look beyond citations for
uncited uses, including tests and callers. Repair affected knowledge
and expose unresolved discrepancies. Scale the investigation to the
consequences. An editorial change need only preserve the relevant meaning.

Apply the same retention considerations to existing material. Before
removing a surprising constraint, look for knowledge the earlier writer
had that we might lack. Try history, earlier discussions or asking the
owner when the stakes warrant it. Uncertainty can warrant investigation
without protecting an entry indefinitely. Apply ordinary decision
authority to removals. Attribution alone reserves no decision to the owner.

#### Writing useful citations (Q491–495)

Try completing “The cited knowledge matters here because …”. Check that
the source actually supports the inference. An owner's authority to
choose does not establish which option they preferred. The same goal
could explain why the methodology reserves a decision to the owner.

| Illustrative purpose | What does the link let someone do? |
| --- | --- |
| Justification | Identify a premise behind the reasoning. |
| Explanation | Understand the subject in greater depth. |
| Verification | Check a particular factual claim. |
| Navigation | Reach related knowledge likely to be needed next. |
| Impact discovery | Find something to reconsider if the target changes. |

These uses overlap. A citation in code can help a reader starting from
the design find the affected implementation even when the code is
self-explanatory. During migration look for missing useful connections
as well as misleading and redundant ones. Judge the resulting record
by what people can establish and discover. Set no citation count target.

Explain the local consequence. Refer to the maintained premise. For
example, tell reviewers to copy a reproducer they want to share out of
a disposable slot before release. Point to the release contract for why
that matters. Reproducing the cleanup algorithm there invites drift.

Keep the optional reliance declaration. Ask whether losing a premise
would require reconsidering the entry's reasoning or applicability.
A declaration identifies that dependence. An absent declaration leaves
the question open. A pointer or comparison alone implies no reliance.

#### Declaring direct reliance (Q496–499)

A relationship can communicate useful knowledge on its own. If A relies
on B and B relies on C, the path through B already exposes the indirect
dependency. Declare A's reliance on C when C also independently affects
the reasoning in A. Notice useful dependencies while reasoning is fresh,
especially ones a future reader could miss. Avoid an exhaustive inventory.

Allow the list to supply the only citation
to a premise. Explain the connection in prose when a reader could
reasonably misunderstand what depends on what or why. A repeated
identifier alone cannot establish that the dependency was argued.

Revise `design@model@relies-on-list`. The current model
reports an uncited premise and the checker surfaces it. Exercise a
list-only reference through typed reading, checking, incoming references
and graph traversal. Check that adding a useful inline citation preserves
both source locations and one graph edge. Keep the existing checks on
the list's form and targets. Revisit guidance, diagnostics and the query
assumption that every declared premise already appears in the prose.

#### Rejected alternatives (investigation and Q500–504)

Revisit `issue@knowledge-architect@a-rejected-entry-could-sit-under-the-head-it-lost-to`.
It proposed moving alternatives under the corresponding design entry
while keeping each separately addressable. Shared alternatives were the
main remaining objection. The issue predates subject-oriented entries.
Today `klarch show` on a design entry prints its section and incoming
reference locations. It does not expand all the alternatives it cites.

At the commit “Teach citation by its use to a reader in either direction”,
a text survey of the 22 component homes found 218
level-three entries in rejected.md, all labelled live. Exclude test
projects. Count distinct level-three entries (file and slug) in design,
principles and assumptions containing each exact backticked reference.

| Citing entries | Alternatives |
| --- | ---: |
| One | 206 |
| Two | 11 |
| Three | 1 |

One alternative is cited solely by a principle,
`rejected@knowledge-architect@exclusion-put-to-the-owner`. The remaining
217 have design callers. Three entries cite
`rejected@worktree-pool@worktree-made-and-removed-per-review`, which
itself refers back to the slot persistence reasoning. These counts
describe explicit links from those registers. They cannot establish
independent usefulness or account for all callers during migration.

A 2026-12-10 inventory of 29 design searches and seven audits found 3 action verdicts among 985 neighbouring alternatives in design
searches and 4 among 525 in audits, at about 5% of the words graded in
each setting. This measures the old search's separate grading. It cannot
tell us how often reading an argument prevented a mistaken proposal.

Retire the separate rejected register in this undertaking. This reopens
the earlier foundations plan's deferral of that work. Preserve what
examining an alternative established. The fact that it lost a discussion
rarely tells us where that knowledge belongs. Give particular attention
to attractive alternatives that another contributor is likely to propose
and whose drawbacks would be difficult to rediscover.

| What remains useful? | Where might a reader need it? |
| --- | --- |
| A trade-off explaining the current choice | Alongside the choice and its reasons |
| A surprising constraint | Where the constraint is established, with its local consequences in the design |
| An investigation with independent value or an explanation of a deliberate absence | An ordinary design entry answering that question |
| A lesson guiding future choices across subjects | A principle, if it meets the usual criteria |
| An opportunity worth pursuing under changed conditions | An issue or the conditions for reconsidering the current choice |
| How participants arrived at the decision | Deliberation and history |

Use headings and prose that make the alternative's status clear even
when a reader arrives through search. Preserve qualifications, including
where an alternative would work better. For instance, explain the cost
of recreating worktrees with the reasons for slot persistence. Other
subjects can point there. A shared alternative needs a discoverable home
for its reasoning, which the same placement method can provide.
Defer new mechanical relationships to the semantic relations work.

During migration, inventory existing entries and callers before removing
support for the old kind. Work by subject, checking shared arguments
and references from principles, issues, code, plans and tripwires too.
Redirect each useful reference by its purpose. A past rejection may now
be the adopted choice. Reassess the grounds before carrying them forward.
Keep historical evidence intelligible without treating it as current advice.

Coordinate the final removal with the model's built-in register set,
scaffolding, reference checks including orphan detection, search grouping
and grading, audit selection, fixtures, instructions and project homes.
Check that a new project needs no rejected home and that an old citation
left behind during migration is discoverable. Verify a shared alternative,
one previously cited only by a principle and an explanation of a deliberate
absence. Replace the old search's automatic attachment and separate grading
with ordinary discovery of the relevant subjects. Reconcile both open
issues above and their closure criteria with the new design.

#### Premortems, failure indicators and monitoring (Q505–509)

The owner recalls early premortems revealing gaps in apparently settled
designs. They have not seen one reopen a design for a long time and
suspect that more thorough discussions explain the change. They still
find other outcomes valuable. The owner attributes much of the pressure to preserve
every result to the earlier goal wording. Check the revised goals for
the same incentive when retiring tripwires. Narrowing admission, especially to silent failures, appears
to have curbed accumulation. The owner has seen no tripwire fire since
that refinement. These observations establish no frequency or guarantee
that a particular design would withstand a premortem.

Keep the premortem as a design technique. Use what it reveals to improve
the design, investigate a premise, choose a test or guard, clarify intended
conditions or identify an observation that would warrant reconsideration.
It can inform work even when the design stands. Revisit
`issue@methodology@whether-a-premortem-cause-still-reopens-a-decided-thread`
during migration. Removing the fixed convergence step changes the reason
to investigate its timing. Distinguish retiring that question from having
measured the historical results it asks about.

Separate knowing how a decision could fail from undertaking to monitor
it. Ask what future observation would undermine an important premise.
When an event's significance could easily be missed, explain the connection
where readers learn about the assumption or design. For example, two
successful checks on different machines can still report different file
counts for the same commit. Preserve why this warrants comparing what Git
supplied to each walk. A count discrepancy alone cannot identify its cause.
If a reliable check is worthwhile, build or plan it. Open an issue when
there is actual follow-up worth pursuing. Preserve whatever evidence
would help someone resume it.

Retire the separate tripwire register, counting and expiration procedures,
and blanket inspection at merge. Avoid recreating them as deferred issues
for every imagined failure. Of 30 level-two entries in this project's
tripwire homes outside tests, 25 are in methodology, three in model and
two at root. Reconsider them with the subjects they guard. For example,
the watch on which design entry cites a rejected alternative loses its
original purpose when that register retires.

Coordinate removal with the model and scaffolding, query and CLI including
`tripwires --guarding`, worklist attachments, audit and review guidance,
tests and existing citations. Exercise migration of a continuing silent
risk, actionable follow-up and a watch made obsolete by this redesign.
Check that a new project needs neither retired home.

### Tracking issues (Q510–514)

Keep issues in the repository so unresolved questions, problems and
opportunities travel with the project. Maintained knowledge explains
what contributors need to understand. An issue preserves what remains
unresolved or worth pursuing. A plan describes how to undertake work,
the roadmap explains priorities and ordering, and the journal and
history help recover what happened.

Choose the kind by the reason to keep the issue. Projects can customize the kinds. The default set follows.

| Kind | Purpose | Useful information to include |
| --- | --- | --- |
| Defect | Preserve a known problem requiring correction. | Expected and observed behaviour, reproduction conditions and what would demonstrate a repair |
| Observation | Preserve a potentially significant finding of uncertain interpretation. | Circumstances, evidence, uncertainty and what might distinguish explanations |
| Question | Identify something worth establishing through investigation or discussion. | What answer would change a decision and how to obtain it |
| Opportunity | Preserve a possible improvement without committing to it. | Intended benefit, applications, alternatives and limitations |
| Task | Preserve work the project intends to undertake. | Intended result, constraints and what remains to do |

Use task when intent is established, for example by an owner decision
or an agreed plan. An agent discovering a worthwhile improvement can
file an opportunity without committing the project to pursue it.

Help a new reader understand what was found or proposed, why it matters
and how to pursue it. Preserve costly leads and uncertainty. Tailor the
depth to the evidence and consequences. An incidental observation should
be inexpensive to file without undertaking a new investigation to do so.

Any kind can require design. Reconsider old design issues as questions
or opportunities according to purpose. Check whether each old todo
expresses actual intent or only a possibility. Avoid inferring commitment
from having recorded an idea.

The owner reports that deferred issues have been difficult to schedule
and have added procedural work. Retire that separate kind. Describe
timing in ordinary prose where useful for any kind. Distinguish a
prerequisite, a convenient occasion, a deadline and a reason for priority.
Preserve genuine commitments where contributors planning the affected
work will find them. Revisit
`issue@methodology@an-issue-s-re-entry-point-is-read-by-no-review`
when reconciling review with this change.

For example, `issue@transcript@redact-on-list-and-search` depends on
whether those outputs enter project history. Check whether there is
independent work to pursue or whether the useful knowledge is the
condition under which the redaction design needs reconsideration.
Relabelling every deferred issue as a task would lose that distinction.

#### Issue documents and resolution (Q515–519)

Keep the file's location and identifier, the required kind in frontmatter
and a level-one title useful in listings. Require introductory prose
between the title and the first subsequent heading or end of the entry.
Help a reader judge relevance there. For a short issue this can be the
whole explanation. Organize further sections freely. Replace the mandatory
Summary, Details and kind-specific subsections with this shape. When
migrating, preserve the information that matters without repeating the
introduction or rewriting useful sections solely for uniformity.

Keep an optional final level-two Supplement for detailed reproductions,
measurements and other material that readers can skip when assessing
relevance. Keep essential qualifications in the main explanation.
Preserve full reading and selective omission. Exercise an introduction
alone, an empty introduction followed by details, freely named sections,
a fenced heading example and a supplement followed by another section.
Check custom issue kinds and unrelated file registers independently.
Leave the presentation of summaries in exploration tools for later.

Explain what would resolve the concern when that helps a future reader.
Check whether the problem remains, including whether new circumstances
have overtaken the original question. A proposed investigation can lose
its purpose without having answered the question. Say which happened.
A different repair can satisfy the same need.

#### Leads across activities (Q520–523)

A **lead** is a promising direction that still needs examination.
The owner reports that agents sometimes treat the former closure section
as authority for the exact fix. Teach this distinction when writing and
reading issues. Several of these can occur in a single paragraph.

| Concept | Question | How to use it |
| --- | --- | --- |
| Observation | What did someone encounter? | Check the evidence and its scope. |
| Interpretation | What might explain it? | Examine competing explanations. |
| Desired outcome | What would improve the situation? | Establish whether it remains desirable and sufficient. |
| Lead | What investigation or solution might help? | Evaluate it alongside other possibilities. |

Preserve promising ideas whenever they arise, including after filing.
Recommend an optional Leads section for substantial proposals. Mention
a short lead naturally in prose. Give the heading no mechanical role.
Explain what makes a direction promising and what remains uncertain
when that will help someone evaluate it.

For example, `issue@git@history-rs-is-past-one-read` reports a reviewer
hitting a tool's reading limit. Moving tests to another file might help
with that limit. Whether the module's responsibilities are difficult to
understand and whether moving tests would help with that question still
need investigation.

Keep a lead's status apparent through summaries and handoffs. An idea
in an issue, a plan's illustrative example or a reviewer's proposed fix
gains no authority by appearing there. Examine the reasons and evidence.
Distinguish a proposal from a choice actually settled in design. In
review, judge whether the finding holds separately from whether the
suggested repair serves the intended purpose.

## Claims

A future maintainer can recover the grounds for a choice and decide
whether they still hold. A reader can recognize a lead without treating it
as an approved fix. Separate subject boundaries follow future use.
A list-only premise remains discoverable.

## Fixtures

Try an attractive rejected design shared by several subjects, a silent
failure indicator at a custom location, an owner preference, a technical
tie and an observation with uncertain causes. Include a short issue with
a long reproduction supplement.

## Audit subjects

Revisit record admission, grouping, rejection, premortems, citation
direction, unresolved work and the reviewer instructions that might
recreate superseded practices.

## Fails alone on

Check that the result would not invent a justification, lose a difficult
reason or require a citation that explains nothing to a later reader.

## Premises that expire

Revisit subject boundaries after migration. Keep broader semantic
relationships for a later investigation.
