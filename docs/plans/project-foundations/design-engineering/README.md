# Investigate and design with the owner `##design-engineering`

Phase 5. Author distinct investigation and design methods and an optional
architecture reference. Coordinate investigator briefs and examples with
`item@agent-operations@workflow-integration`. Keep useful advice in the
method itself, including when a discussion should expose implementation
choices to the owner.

## Builds

### Investigation (Q376–379)

Investigate relevant project knowledge sufficiently before relying on a
decision. Choose techniques according to the question. No particular form
of record search applies to every investigation. A defect report may
first need reproduction. An explanation for a prospective user may be
complete without any proposed change.

These purposes can overlap and change as the investigator learns.

| Purpose | Question | Example |
| --- | --- | --- |
| Understanding | How does this work? | Trace citation resolution. |
| Diagnosis | Why did this happen? | Explain why an apparently valid citation fails. |
| Grounding | What knowledge should inform a decision? | Find commitments constraining a change to the checker. |
| Impact analysis | What else could this affect? | Locate consumers of a representation. |
| Verification | Is a particular claim justified? | Check whether a documented limitation still exists. |
| Exploration | What possibilities have we overlooked? | Examine alternative representations. |

Organize guidance around four recurring questions. Use them to help a
reader pursue the investigation without requiring a written response.

- **What would we like to establish?** Identify the uncertainty and how
  resolving it could affect the work. Refine an imprecise question as
  evidence emerges.
- **Where could the relevant knowledge reside?** Consult goals and
  assumptions for intended uses and conditions, principles for criteria,
  decisions and rejected alternatives for reasoning. Check actual behaviour
  in code and experiments, and expectations in tests. Follow issues for
  limitations and history for earlier circumstances. External sources and
  contributors may hold facts the tree cannot supply.
- **What could change our understanding?** Look for contrary evidence,
  explanations with different consequences and effects beyond the initial
  scope. Seek an observation that distinguishes plausible explanations.
- **Have we established enough?** Identify what remains uncertain and
  which conclusions depend on it. Keep those limits visible in the answer.

| Reason to extend an investigation | How to judge the next step |
| --- | --- |
| Uncertainty | Would resolving a remaining doubt change the answer or repair? |
| Consequences | Could a plausible mistake silently invalidate many records or break a distant caller? |
| Opportunity | Would a modest additional check during costly exploration establish something valuable for future work? |

Stop when further work is unlikely to change the decision, support a
needed claim or produce knowledge worth its cost. Bound the investigation
itself. Preserve useful findings already obtained even if they reach
beyond its initial purpose.

The current record search selects from seeds, neighbours, attached entries
and scope rules, then partitions the selection and checks reports. A report
for every selected entry establishes neither that every relevant entry
was selected nor that its implications were understood. Preserve the
ability to distribute examination of a whole declared corpus. Distinguish
the scope requested, the material assigned and what was reported.

#### Exploring and examining the record (Q380–384)

| | Exploratory search | Systematic examination |
| --- | --- | --- |
| Purpose | Discover relevant knowledge | Examine a specified body of knowledge |
| Selection | Follow promising leads and contrary evidence | Establish the corpus explicitly |
| Possible division | Questions, perspectives or promising areas of a corpus | Groups of entries or questions to check across the corpus |
| Return | Findings and remaining uncertainty | Findings and an account of coverage |
| Risk to manage | Missing a consequential connection | Spending attention on irrelevant material |

Either approach can be used by a contributor working alone. When delegating
an ordinary investigation, prefer exploratory search. For example, ask
one investigator how a generated handbook would interact with document
checking and another what could go wrong during upgrades. Let them choose
where to read, including code, history and records outside the initial
leads. No mandatory independent review of a seed list precedes this work.

Use systematic examination when the question calls for coverage. Revisiting
every goal during the foundations redesign is one example. Keep selection
and partitioning useful independently of dispatch. Support an entire
register, a component or subject and the complete design record. Make
the scope clear when a project has custom registers.

Separate findings from accounting for coverage. A worker can report three
findings from forty entries without writing thirty-seven negative verdicts.
Show which assignments returned, what was incomplete and any gaps the
workers identified. A returned report alone cannot establish that every
entry was understood. Where the requested product is an individual
classification for each entry, a purpose-specific operation can check
a structured artifact against the selected entries.

Retire the current seeded expansion policy and mandatory verdicts.
Keep useful operations such as finding both incoming and outgoing citations,
listing candidate entries and grouping related material for reading. A
citation can lead to relevant knowledge in either direction. A fixed hop
count cannot establish where relevance ends. Separate corpus membership
from helpful reading context. Revisit retrieval algorithms with the later
work on semantic relationships.

#### Delegating an investigation (Q385–389)

Offer one or several investigator briefs for ordinary exploration. The
main session can ask about a suspected regression, a project decision
or external tooling. Supply the question and useful initial leads.
Return the individual reports to the main session for synthesis. Avoid
requiring another paid worker to aggregate them.

Keep listing, showing, textual search, citation navigation, selection and
partitioning available independently of worker launches. A partition
gives an investigator a focus. The question determines the coverage
needed. Keep three decisions separate.

| Decision | Example |
| --- | --- |
| Where to concentrate attention | Divide a large design register by component and then by subject. |
| What must be established | Find likely instances of an obsolete assumption, or assess every entry for a migration. |
| Where to seek evidence | Follow relevant leads into code, other components, history and related records. |

An investigator looking for likely instances can sample a partition,
skip unpromising entries and follow a citation into a neighbouring
partition. An investigator asked to assess every entry must address
that scope or report gaps and can still follow the same citation.
Overlapping investigations can be useful. Neither assigning a partition
nor collecting its report establishes exhaustive reading.

Prepare a proposed distribution mechanically before paid dispatch.
Expose scope, assignment sizes and worker count for inspection. Allow
callers to bound the number of workers without a mandatory confirmation
round. The total requested and the number running concurrently answer
different questions. Keep related material together where practical.
Supply enough identifying information for workers to retrieve context
as needed. Preserve broad access to foundations. Avoid automatically
copying every neighbour into every assignment.

Retire the custom register rule `search-whole-for` with the old selection
policy. Move the reason to examine a particular register and the conditions
that call for it into project guidance. Account for existing declarations
during migration so the project can preserve the intent. Add named
collections only if actual use warrants them.

#### Preparing assignments for one investigation operation (Q390–393)

Use one orchestration for exploratory search and systematic examination.
Express the difference in the briefs. Accept ordinary text, references to
existing documents such as a working design and supplementary material
prepared by the main session. A question with no selected corpus should
reach an investigator without requiring a worklist.

| Preparation | Example |
| --- | --- |
| Independent briefs | Examine competing explanations for a regression. |
| Shared question with different perspectives | Consider usability, architecture and migration. |
| Shared question with partitions | Look for obsolete assumptions across components. |
| Explicit coverage request | Reconsider every goal against the proposed classification. |

For a partition, provide navigable scratch files. An assignment can point
to an inventory of subjects, titles, identifiers and locations and a
searchable collection of selected entries. Let the investigator decide
how to read them and where else to look. Keep the question and the route
to these materials clear in the initial prompt. Avoid filling context
with the entire partition before the investigator can make that choice.

Use ordinary reports by default. Defer a general mechanism for declaring
classification schemes and report validators. A concrete operation that
uses structured results can supply its own format and validator. Earlier
examples of checked classification files illustrate that capability.
They impose no file contract on ordinary investigations.

### Design discussion and owner participation (Q394–398)

Help participants understand the problem, discover solutions, choose a
direction for reasons they can examine, understand the implementation
and acquire knowledge useful beyond this decision. What the owner learns
through participation matters even when the technically preferable choice
is clear. The depth depends on the application, as illustrated in Q101–102.

Judge involvement for the decision at hand throughout the undertaking.
An extensive refactor can follow an understood design. A small repair can
expose a consequential choice. Use these distinctions to decide how to
respond without asking for a classification of every implementation detail.

| Situation | Response |
| --- | --- |
| The choice belongs to the owner | Obtain a decision or explicit delegation where appropriate. |
| Participation could materially improve understanding or direction | Discuss while the owner can still shape the alternatives. |
| The agent has discretion and the choice matters to the owner's understanding | Decide and explain the reasons and consequences. |
| Routine implementation detail | Exercise discretion. |

Ask what changes for users and future contributors. Look for lasting
commitments, new concepts or representations, redistribution of component
responsibilities and material effects on performance, reliability,
correctness or verification. Would the owner expect to understand this
part of the project? What opportunity to influence it would be lost by
waiting until implementation was complete? Learn those expectations from
the owner and the project record.

When reconsidering an earlier choice, recover what the owner wanted,
which decisions they reserved and which commitments others now depend on.
Preserve those constraints. Prior approval alone neither reserves future
decisions nor counts against a better alternative. Compare the designs
under the same conditions, then assess the risks, costs and timing of a
transition. Reconsider the involvement needed in light of the consequences
today. A change can warrant discussion even where the agent has authority
to make it.

#### Techniques for advancing a discussion (Q399–403)

Give a short account of how to conduct and maintain a discussion, then
offer techniques participants can draw on as useful. Teach concept
discovery and the generation of alternatives in the method itself. Give
the reader a way to try each and a small example before offering a
reference with further worked cases.

**Understand the proposal.** Separate the intention (what someone wants
to achieve), a preference (what they independently value) and a premise
(what they expect to be true). Ask what would still matter if the suggested
implementation were unnecessary. Check technical premises. A preference
can settle a choice without establishing a technical fact.

**Elicit knowledge participants take for granted.** Walk through an
ordinary use or failure concretely enough that the owner can correct it.
Ask who notices, what they lose, what they tried before and what makes
this project different. For example, asking what happens on the next
lease of a slot exposes the need to keep its build cache across workers.

**Find distinctions that help participants understand each other.** When
a word needs repeated qualifications, compare two cases where the same
argument leads to different conclusions. Name what varies, define it in
terms both participants can apply and try a case where the distinction
changes a decision. A worker can give up its lease while the slot persists.
The distinction tells us which lifetime should govern cleanup.
Other clues include accumulating exceptions, a claim that holds in only
one of two cases, responsibilities that change independently but travel
together, and agreement on examples alongside disagreement on the rule.

The owner found named discussion subjects useful for following a long
exchange. Confusion arose when unlike things were named and listed as
peers. A heading can help someone return to a subject. A question number
can identify which proposal an answer addresses. A concept earns a name
when it helps people reason about this case or another. Use each where
helpful. Avoid requiring a slug, status or new concept for every proposal.
Compare like things in a table and explain connections between unlike
things in prose or a diagram.

**Generate alternatives.** Try separating responsibilities that change
independently, changing who performs an operation, moving it to another
time or removing a requirement to see what would break. For example,
once methods vary mainly with the project revision, assembling them at
generation time makes them available even if the build fails. Compare
plausible alternatives under the same conditions. Explain what favours
the strongest rival and what could change the recommendation. Avoid
quotas and invented competitors. Try reversing an assumption, changing the
representation or reusing an existing capability if the choices seem
artificially narrow.

**Notice candidate principles while the reasoning is available.** Try
the argument behind a choice in another situation. Seek a case where
following it would lead astray. If it generalizes, explain when it helps,
how to apply it and where its limits lie. Otherwise keep a useful local
premise with the decision or leave an unresolved observation tentative.

#### Exploring implementation architecture (Q404–408)

Before settling the implementation scope, walk a representative change
through the existing boundaries. Where will unrelated concerns have to
change together? Decide whether to split or reorganize them now and
schedule worthwhile preparation in the plan. Leaving this decision to
implementation invites dismissing the work as out of scope. Use the
structural preparation examples in `item@project-foundations@implementation-practice`
when writing this part of the design method.

Move between intended behaviour and implementation architecture as the
discussion develops. A constraint discovered while designing an interface
can suggest a better capability for the user. For example, generating the
handbook before consultation lets a contributor read it while repairing a
broken build.

**Walk through a representative operation.** Follow a concrete request
from its origin. At each step ask what information is available, who
decides, what happens outside the program and what the caller learns.
Vary the example where the answer could change. If a coordinator stops
after launching a worker, how can its replacement tell whether another
launch would duplicate work? Apply the same technique to a methodology
or document format. Follow a new contributor from the root instructions
to a specific project method and try again with no executable.

**Design the representations.** Identify distinctions the operation needs
and combinations that make no sense. Prevent inconsistent states through
types where practical. Decide what to validate at runtime and how to
represent uncertainty. An unknown command outcome must remain expressible
even when the conversation resumes successfully.

**Locate responsibilities and interfaces.** Ask what each component
must know, what it offers and what should change independently. Consider
whether a contributor can investigate the knowledge about one subject
without reconstructing several unrelated subjects.

**Separate decisions from interactions with the environment.** Introduce
the following concepts in the method itself. Give fuller examples,
composition techniques, tradeoffs and difficult cases in an implementation
architecture reference. These are design perspectives independent of crate
boundaries.

| Concept | Question |
| --- | --- |
| Model | What data do we operate on and what keeps it consistent? |
| Input | What operation or intention is expressed, independently of how it arrived? |
| Logic | How can small pure operations compose to determine the outcome? |
| Render | How do we communicate or materialize that outcome? |

For external effects, consider representing the current state and the
requested action as data. A backend performs the action and returns an
event. Exercise the transition with constructed events before testing
the backend against its environment.

**Design how to establish correctness.** Ask which mistakes a test must
distinguish and what infrastructure would let it do so reliably. If
testing recovery requires paid workers and a precisely timed interruption,
try separating the decision to launch from the launch itself. Test the
real interruption separately where process behaviour matters.

Imagine two competent implementers following the design independently.
Where could their results differ in a way that matters to this project
or its owners? Examine those choices before delegation. Leave ordinary
implementation freedom where the difference has no material consequence.
A diagnostic can be incidental in one tool and a consequential user
interface in another.

#### Keeping a discussion coherent and recognizing convergence (Q409–413)

Maintain a shared explanation of the current proposal, reasons, alternatives,
dependencies, open questions and consequential uncertainties. A short
conversation may suffice. For substantial discussions, revise the working
document as understanding changes. Incorporate corrections where readers
will use them. The transcript preserves the course of the exchange.

Occasionally reconsider the emerging design as a whole. Ask which earlier
choices have lost their justification, which responsibilities now overlap
and whether the combination has become harder to explain than the problem
warrants. For example, once contributors could judge the applicability
of complete methods, the case for assembling guidance at every consultation
weakened. This reopened how the entire methodology should be delivered.

A premortem can help with consequential choices, costly transitions and
failures that might remain hidden. Imagine faithful implementation followed
by disappointing results. What could explain them?

| Concern | Useful response |
| --- | --- |
| The implementation could depart from the design | Choose a check that detects the mistake. |
| A technical premise could be false | Seek a discriminating observation or experiment. |
| The design could serve the wrong need | Revisit the intended use with the owner. |
| The method could disappoint in practice | Identify what experience would justify reconsideration. |
| A failure arises outside intended conditions | Examine whether accommodating that case is worthwhile. |

Use the technique where it helps. Preserve material findings without
requiring an inventory of imagined failures. For example, a perfectly
implemented obligation system can still impose excessive paperwork.

Judge convergence against the next meaningful undertaking. Can a
contributor responsibly proceed, knowing which questions remain open
and what depends on them? A settled architecture can support a first
implementation step while later design questions await an experiment.
A discussion can also end with a decision to retain current behaviour,
a knowledge correction, a parked idea or a question awaiting the owner.

When a material premise or reason changes, revisit the affected choices
and their consequences. Later decisions can make an earlier one redundant
even if all original facts remain true. Keep independent work moving.

## Claims

An investigation can stop at an explanation. On a substantial design,
a reader can recover both the intended behaviour and the architecture,
how to test it and which choices remain. An architectural finding can
reopen the intended interface. The owner participates in consequential
choices and can challenge the operational premises behind them.

## Fixtures

Walk through an algorithm with a practical approximation and a change to
a public interface. Include a small mechanical change with a large diff.
Check whether the examples distinguish cost of reversal from the merits
of a proposal, and technical discretion from a change of purpose.

## Audit subjects

Inspect the former design, bounded work and search routes, instructions
for briefing investigators and the project's additions. Compare delivery
with the owner participation and engineering commitments.

## Fails alone on

An excellent explanation after the fact cannot replace participation.
Look for routes that reach implementation before exposing the real choice.

## Premises that expire

A new experiment, scope change or owner correction can reopen earlier
choices. Refresh affected investigations without repeating unrelated ones.
