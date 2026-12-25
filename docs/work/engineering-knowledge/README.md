# Preserve engineering knowledge through changes of design

We replaced installed skills with executable guidance and then a committed
handbook. In doing so we lost some of the very knowledge that would have
helped us design the replacement. For instance, an earlier design explained
why readers need to interpret checked references on their first encounter.
The migration inventory accounted for the decision by name and distributed
the topic among activities. A newcomer could still reach a reference before
any of those activities explained how to read it.

We want a future contributor changing a solution to recognise the problem
it addresses, challenge the reasoning and carry forward what still matters.
Use this undertaking to try that approach on the methodology itself.

## Where we are

The plan is open. [PR 175](https://github.com/teoboutin/knowledge-architect/pull/175)
integrated the [Knowledge migration](migration-report.md). The eight
local gates and all 52 commit checks passed. All 52 trees matched after
integration and both archive retrievals below returned the original text.
The macOS job was cancelled after it failed to acquire a runner.

The owner brought [Foundations and Audit](foundations.md) forward to
recover how we worked through the earlier redesign together. Both
methods of inquiry have now had independent readings. See the
[Assessment discussion](audit.md) for repairs and remaining questions. The [smoke study](smoke-test.md), Setup
and smaller methods can wait. Earlier sequences below describe how the
work developed.

### What comes next?

[PR 176](https://github.com/teoboutin/knowledge-architect/pull/176)
integrated Foundations and Assessment. On 22 December 2026 we compared
this plan with the project and proposed the following order. The owner
took up the first item. The rest awaits discussion.

1. **Orchestration.** Done. Agents are launched by the harnesses, per
   `goal@independent-review`. Then the owner put the recovery of the
   rest of our own record before the items below, in `work@record-migration`.
2. **How knowledge reaches readers.** Record queries through MCP. Goal context is
   built, see `design@knowledge@goal-titles-on-arrival`.
3. **Formats adopters migrate to.** Custom subject registers are
   built, and working documents have moved. See `design@model@plans-dir-fixed`.
4. **Contribute.** Preparing branches, editing history and which Git
   precautions to remove. The owner favours substantial removal.
5. **Setup** as a method. It has to teach what the earlier items settle.
6. **Comment cleanup.** Done on 25 December 2026. The rest of the smoke study is
   independent of the others.
7. **Retrospective**, then the closing pass before this plan retires.

The generic path lookup and an obsolete step in the release instructions
can be repaired without discussion. Of the single validity check before
exploration, the part for unreadable and ambiguous records is built since
25 December 2026. Citations and paths that lead nowhere remain. See
`issue@knowledge@validate-record-for-exploration`.

Four subjects had no issue of their own and have one since 24 December 2026.

- Comments that record old checks. Done on 25 December 2026 for all our code.
- `issue@methodology@redesign-the-retrospective`
- Whether Implement and Plan need essential responsibilities. Closed. They say that their techniques are guidance and that the responsibilities elsewhere still apply.
- `issue@knowledge@shape-of-the-goal-register`

Most Git precautions the owner wanted gone went with the first parts of
`work@record-migration`. The obsolete step of the release
instructions is gone too.

Two reports on this plan, the [first part](material/open-items-a.md) and the
[second](material/open-items-b.md),
list the remaining items and the passages here that describe finished
work as pending.

### What changed on knowledge-migration?

- **Design ahead of implementation.** The [gap discussion](implementation-gaps.md)
  led to a single meaning per marked heading, an inventory by tag and
  delivery of limitations on direct premises. Model, Check, Query, the
  CLI and the handbook changed together. A gap identifies deliberately
  pending behaviour. A defect still calls for investigation. Neither
  mark schedules a repair.
- **Recovery of design reasoning.** The five homes went from 318 to
  287 subjects. Knowledge now carries shared arguments about project
  knowledge and methodological knowledge. Model explains representation,
  Check explains judgements and repair, Query explains what a reader
  actually receives and Methodology explains how guidance works.
  The [report](migration-report.md#where-to-resume) gives the inventory
  and the [independent readings](migration-report.md#what-the-independent-readings-changed)
  describe corrections and limits. Connections into root guidance,
  issues, source comments and generated collections were examined too.
- **Current limitations.** The Model verdict before exploration passes over
  citations and paths that lead nowhere, so a lookup can still omit a caller
  that cites an old name. See `issue@knowledge@validate-record-for-exploration`.
  Custom register improvements remain due before release. The archive
  below preserves the discussion of both.
- **Checks.** The independent gap review did not finish its extra
  mutation trials. The two archive additions and their removals
  survived as four separate commits.

### What the owner and agent examined before integration

The [migration report](migration-report.md) records the conclusions
of Q1375–1394. We traced validity from the model to readers and
generated answers, compared the purpose of transcript review with the
instructions delivered to each participant, and separated choosing
verification from test sensitivity and preserving test rationale.
The common verdict remains implementation work for another branch.
Keep this plan active through integration and return to the smoke study
afterwards.

### Where to recover the discussion

The archive through the owner's integration request covers 15–22 December
2026. Earlier retired plans held parts of the exchange with gaps between
them. This selection keeps a continuous sequence of owner and agent text,
including progress updates. It excludes tool events. Use the original
reports and tests for claims about what a command established.

```sh
archive=$(git log -1 --format=%H --fixed-strings --grep='Archive the engineering knowledge discussion through the migration checkpoint')
git show "$archive:.knowledge-architect/history/engineering-knowledge/README.md"
```

Read numbered replies with their proposals and later qualifications.
The follow-up discussion through Q1394 starts after L103269 and ends
with the owner's reply at L103726. Retrieve it in the same way.

```sh
review=$(git log -1 --format=%H --fixed-strings --grep='Archive the owner examination of the three migration cases')
git show "$review:.knowledge-architect/history/migration-examination/README.md"
```

After PR 175, the owner requested the recovery of Foundations and
Assessment. The next selection covers the request at L104129 through
the owner’s approval of the complete goals and Foundations reference
at L106253. It includes Q1395–1441 and progress updates.

```sh
discussion=$(git log -1 --format=%H --fixed-strings --grep='Archive the Foundations and Assessment discussion after PR 175')
git show "$discussion:.knowledge-architect/history/foundations-and-assessment/README.md"
```

The continuation at L106256–106566 covers Q1442–1447 on independent
judgement, recording and transcript review.

```sh
judgement=$(git log -1 --format=%H --fixed-strings --grep='Archive the discussion of approval and independent judgement')
git show "$judgement:.knowledge-architect/history/independent-judgement/README.md"
```

Each selection is deliberately absent from the next tree.

### After integration · what belongs beside a test?

The owner considers [sanitising code comments](implementation.md#sanitising-code-comments)
important. Discuss its scope and timing with the smoke study. The value of keeping verification evidence beside
code remains open. Do not infer a duty to verify every claim from
examples of old verification work.

### Integration checkpoint while this plan remains active

[PR 172](https://github.com/teoboutin/knowledge-architect/pull/172)
landed the handbook and record model. The plan remains active.
The migration covers the five design homes under Knowledge.

The integration review traced a new contributor’s route from the
introduction through a bounded history issue. Recheck rewritten messages
before pushing. The other reviews traced creation and lookup and examined
CI and preservation of evidence. Follow up on declaration context,
marker order and migration diagnostics in the model issues.

The contribution grouped 250 working commits into 99 for GitHub’s
rebase limit. All 96 study trees and titles in the
[revision list](material/revisions.txt) were checked against main after
the merge. The original working branch remains available
for comparison.

### Recover the shared design · Q1294–1331

The [structural migration](recording.md) is complete. Principles and
operating assumptions live in design subjects. The two generated
collections give readers a way to consult them together.

Start with the [initial areas and first historical case](recording.md#which-questions-bring-readers-to-knowledge).
Foundations now covers authority and discovery.
Preserving understanding and Kinds of account now cover what survives a
change and how readers can use it. See [the reliance trial](recording.md#which-question-does-each-explanation-answer).
The migration examined where declaring reliance helps reveal the limits of a premise. Finding an explanation
now covers discovery before any application cites a register. [Connections](recording.md#connections)
now covers the consequences of correcting a shared premise and
the lookup of declared applications. The [checker promise](recording.md#what-a-passing-check-establishes)
and the [trial on agreed design](recording.md#can-an-agreed-design-precede-implementation-settled-after-q1331)
have led to [the implementation gap assignment](implementation-gaps.md).
The [recovery method](migration-method.md) explains how the investigations
and independent readings informed the migration.

The owner’s proposal for Audit led to Assessment at Q1420–1438.
For Retrospective, revisit [evaluating methods in real work](recording-foundations.md)
at Q1261.

### Investigation and the organisation of explanations

We have worked through investigation and the investigator brief.
[Review](review.md) through Q1111 now covers role delivery, specialist
investigations and judging scrutiny throughout the work.
[Design](design.md) through Q1138 covers owner participation, reasoning
together, iteration or handoff, vocabulary and connecting intended
behaviour to architecture, including separating responsibilities.
We have also covered coherence, convergence, premortems and readiness.
[Planning](planning.md) through Q1142 covers the purposes of a plan,
trials and handoffs. Q1143–1146 covered trust in a living plan.
We tried consolidation on the [record migration](recording.md).
Q1147–1150 separate the reasons for dividing work from the choice
of commits and branches. Q1151–1154 cover temporary
behaviour in Planning and Implementation. Q1155–1158 cover handoff
and resuming planned work. Q1159–1162 cover retirement. Q1163–1166 cover
repairs in [Implementation](implementation.md). Q1167–1171 cover method selection.
Q1172–1178 cover [managed review of committed work](managed-review.md).
Q1179–1182 cover verification. Q1183–1186 cover adverse conditions. Q1187–1190 cover interfaces and caller documentation. Q1191–1195 cover module boundaries. Q1196–1200 cover functions and shared rules.

Q956–1009 establish the
direction for grounding, recursive areas, shared Markdown structure
and migration. Custom subject registers and grounding now use the
recursive reader. We migrated our grounding and checked delivery of
direct applicability conditions.

Use this migration to try [recovering reasoning from history](investigation.md).
The activity documents link their first independent challenges.
The first pass through Implementation includes the relocation of
local Rust guidance following Q1200. See the [declaration trials](recording-foundations.md)
and [choices about automation](recording-tools.md).

The investigation and review questions below
are earlier examples to revisit if a change affects those chapters.

| Start here | Try this question first | Later discussion |
| --- | --- | --- |
| [Investigation and searchers](investigation.md) G1 | How did resolving one finding make a previously irrelevant constraint decisive? | Independent selection, worker context and how far to check a documented tool |
| [Review and reviewer briefs](review.md) R1 | Can a cold reader and a transcript reader share a standard and still start with different evidence? | Specialist techniques, instruction review and reassessing repairs |
| [Implementation](implementation.md) I2 | Which mistakes would tests expose? | Preparation and migration |

G1, the repair example in Implementation and R3 share a case worth testing across chapters. A reviewer
finds a misplaced command. The repair adds an export. Who recognises
that this introduces a new interface decision? What does the old
investigation still tell us? Which judgement would we take back to
the original reader? Try following that one change before asking for
three separate reminders. The order here is for discussion. It leaves
the sequence of handbook edits open.

### How to reopen the evidence

The **study revision** is the commit titled “Let projects replace
checkout and integration procedures independently”. From this branch
locate it with the following command.

    study=$(git log -1 --format=%H --fixed-strings --grep='Let projects replace checkout and integration procedures independently')

Compare the installed skills and roles at v0.12.0, executable guidance
at 0f0fe26db, the retired foundations plan just before 3cf8078f3 and
the assembled handbook at the study revision. For example, try
`git show v0.12.0:crates/agent-skills/content/skills/design/SKILL.md`.
Follow individual changes where an obligation survived one transition
and disappeared later. These snapshots alone cannot establish cause.

Six Claude sessions investigated history, separating review practice
from the actual reviewer roles. A managed search examined worker delivery.
Five fresh sessions challenged the drafts, one per activity. They were
asked to try cases before comparing history and the original exchanges.
Their corrections are incorporated in the drafts. These were targeted
readings, with different access to evidence from a blind trial. They
are neither final review of this branch nor measurements of method quality.

The numbered exchanges refer to the working conversation. Read a reply
with the preceding proposal and later qualifications. The local text
extraction used for this study leaves out progress reports and tool
events. The drafts carry the reasoning needed for discussion without
requiring access to that extraction.

### How to read the saved reports

Each working document links related investigations and critiques under
“Reports from this work”. Read these as accounts from the time. A
review may describe an uncommitted draft that changed before the next
commit. Earlier instructions, claims and proposed fixes in the reports
carry no current authority. Read the surrounding working document for
later qualifications. Some local evidence, including scratch paths
and message numbers, may only be available to the original investigator.

In the early comparisons linked from first contact and recording,
the local snapshot names meant the following. We matched the saved
files by path and contents against these revisions. The investigators
had selections from each tree.

| Name in the report | Revision with matching files |
| --- | --- |
| old/ | v0.12.0 |
| middle/ | “Link the integrated trial and test context across the goal transition” |
| now/ | “Compare the refused worker output with its native destination path” |

The reports retain original revision names. If a branch hash stops
resolving after integration, look up its prefix in the
[revision list](material/revisions.txt) and search Git history for
the commit subject. A matching subject alone cannot establish that
a rewritten tree has identical contents.

In the early model comparisons, HEAD/ refers to the selection at
“Recover how a repair leads back to its design”. Drafts reviewed
between commits may no longer be recoverable in their exact form.
The resulting commits below are landmarks for checking what changed.

In Q1068–1071 the owner agreed to normally save substantive investigations,
critiques and reviews with the plan, preserving them substantially as
received. Retaining an existing account is cheap while the evidence is
at hand. Making knowledge reliable and accessible for routine use is
a separate investment. The owner asked us to try this on our own work.
The selection of individual files and the revision list are our trial.

We recovered written reports from the build directory, local worker
storage and saved replies. These include critiques and reassessments.
The collection is selective. A missing file tells us little about
which investigations took place. Keep reports available in Git when
retiring the plan. Consult the current record for maintained conclusions.

### Earlier investigation assignment

The following assignment applied to the investigation before the
owner returned. We now revise the handbook as choices settle.

The owner asked us to prepare an extensive investigation and design
proposals for discussion on return. Continue independently through
investigation, independent challenge and revision. Keep the results
on the current feature branch. Leave the handbook and shipped
behaviour alone during this round. The owner wants to examine findings,
alternatives and their rationale in small groups before choosing changes.

Maintain one working document here for each activity. Cover investigation
with the searcher briefs, design, implementation, planning, and review
with all reviewer briefs. Use agents to investigate history and agents
to examine the proposals. Prefer Claude. Iterate on their findings.
Recover leads from both the discussion transcript and working documents,
including earlier plans in Git. Trace the problems old skills solved,
what changed in executable guidance and what survives in the handbook.
Judge whether each problem remains and how to address it under our
current conception of methodology. Losing an instruction alone gives
little reason to restore it.

The owner favours a freely maintained live design document with notes,
numbered questions and small batches over threads, a ledger and many
simultaneous questions. Explore when naming a concept helps reasoning,
including where this transfers from methodology to technical design
and where it would get in the way. Recover earlier planning ideas too.

Use this investigation to try ways of investigating. Keep observations,
including limits, with the investigation proposals. Preserve reasoning
and concrete examples for later discussion. Branch preparation and
history editing in Contribute remain a later subject.

### Earlier work

At the first Stage I checkpoint we had applied the first pass of
[authoring methods](authoring.md) to discovery and preservation in
investigation and design. Recording now teaches how to explain a
design through worked examples. It also shows how to try subject
boundaries against readers’ questions and distinguish common ground
from reliance on another solution. The first citation pass now follows
connections through code, tests and instructions. The first contact work proceeded
alongside the technical reference. See [the entry point and local
guide discussion](first-contact.md) through Q941–944 for introductory
guidance and the initial shared checkout and integration procedures
under `goal@common-development-workflow`. Recheck the combined result
after changes to the other methods. See [the principle assessment](recording-foundations.md)
and [the model changes](recording.md).
The provisional introduction and catalogue in AGENTS.md now explain
when to consult each method. Use the published methods as they stand
while we revise them. Read the first two worked subjects in
`design@methodology@recognise-valuable-knowledge` and
`design@methodology@grounds-for-a-choice` against the revised preservation goal.
The methodology register now uses one file per design area. Keep its
grouping provisional while migrating the reasoning behind each method.
See `design@methodology@instruction-rationale` for what an editor can
recover from instructions and what to leave beside the wording. See
[what the old conventions enabled](model-recovery.md) for the historical
investigation. The new design format requires freely named internal
headings for reading and selection. Reviewers can use outlines from
both revisions at a common pin, with manual investigation across
upgrades. Navigation within plans and the handbook stays relative.
Steps 1 and 2 of the [intermediate implementation sequence](recording-conversion.md) supply
on-demand inventories and retire committed listings. Independent review
identified a location that can disappear with its last entry. The fix
covers that case too. Steps 3 and 4 now read and convert the hierarchy.
Independent review confirmed the move here. The reader and checker now
distinguish map entries from incidental citations and report misplaced
markers. See [the review notes](recording-conversion.md) for the conversion limits.

### Recover the architecture of project knowledge in Stage I

Start at `register@knowledge@design` for the two knowledge areas.
The first subjects cover the explanatory unit and navigation. Recover
the reasons behind register distinctions, citation semantics and the
limits of enforcement from Model, Check, Query and Methodology as we
revise recording. Compare historical problems with current uses.
Keep each shared explanation together and follow its consequences
into the methods and tools. Reconcile the older accounts as we go.
Before moving to reviewer guidance, check whether someone replacing
one of those solutions could recognise the problem from the new record.

| Stage | What we need to understand | What the next stage can use |
| --- | --- | --- |
| I. Recording | Which engineering knowledge should survive a change of solution? How does investigating an issue reveal it? | Guidance on preserving knowledge in design and investigation, with a recording method and specialist references, tried on its own rationale and on actual project subjects. |
| II. Independent review | How can reviewers investigate thoroughly and share the author's criteria while retaining independent judgement? | Standing briefs a contributor can read and reviewers can act on. |
| III. Investigation and design | How does an agent recognise a problem, develop alternatives with an owner and design the implementation? | Methods that help both participants understand the result and notice knowledge worth preserving. |
| IV. First contact | What would an experienced contributor know before starting here? | A generated project map, project vocabulary, reading conventions and ways to recognise applicable methods. |

## Migrate the methodology design alongside the methods

The directory conversion preserved 42 subjects. That comparison checked
the move only. The later recovery pass covered `register@methodology@design`,
including subjects beyond the four stages. Its 75 current subjects include
18 whose text survived that pass unchanged. The following approach remains
useful as Setup and other methods change.

An instruction tells readers what to do. It rarely tells a maintainer
which earlier attempts failed, what a project owner observed or why
teaching that particular technique seemed worth the attention it costs.
An omission is harder still to interpret. It can reflect a deliberate
limit on the method, a problem that disappeared or a loss in delivery.

As each aspect comes up, recover the difficulties behind it and revise
the maintained explanation alongside the actual method. Compare the
v0.12.0 agent-skills design, rejected alternatives and delivered texts,
the executable guidance and methodology record at 0f0fe26db, and the
current handbook. Follow relevant incidents, owner accounts and evidence
into history when the summaries leave the reasoning unclear. Look for
problems missing from the current register as well as ones still named.
Distinguish observations from predictions and later interpretations.
Keep reasons that still help a maintainer choose, including why a tempting
response would reintroduce a problem. Retire obsolete machinery when the
underlying concern is gone or better addressed elsewhere.

During review compare what a contributor actually receives with what the
design says they need. Before retiring this plan revisit the remaining areas,
including subjects outside the four main stages such as dynamic answers,
implementation guidance and retrospectives. Check that the account as a
whole supports the next redesign, including where the method stays as it
is. Keep useful unresolved leads visible.

Revisit methods whenever moving local guidance would change what
contributors receive. The stage in which we examine a method in depth
can come later. Keep the existing instruction until its replacement
reaches the intended reader with the intended authority.

Include the design of guidance for projects authoring their own methods
and extensions. Use that design in revising our own handbook. See the
discussion of authoring in [the recording notes](recording-tools.md).

Defer substantive migration of unrelated components and further mechanical
relationship kinds. The design directory migration elsewhere can preserve
existing text.

## How we will work together

Keep related iterations together on a branch until an integration
checkpoint. Resume the next stage from the integrated tree.
Maintain this document during the
discussion. Apply settled prose while the reasons are fresh and read the
result in its delivered surroundings. Reopen choices when the text exposes
a difficulty. Decide implementation details of code changes before building.
A detailed plan for every later stage now would obscure what we learn by
using earlier changes. Keep a short account of current progress here.

At meaningful checkpoints run the applicable checks and obtain independent
review of what is ready. Until Stage II, give the reviewer an explicit
brief with the project introduction, relevant standards, scope, evidence
locations and freedom to investigate. Ask them to test credible failure
scenarios, follow dependencies and counterexamples, and report findings
with consequences, grounds and important uncertainties. A reviewer can
challenge the strongest argument for the change. A routine rerun of gates
adds little to that judgement.

Use a cold reader to test what someone can do from the delivered material
alone. Separately compare consequential conclusions with the relevant
owner exchanges while the scope is manageable. Keep later choices open.
At each integration checkpoint examine the combined experience, including whether a
newcomer can find and use the methods. Transfer durable knowledge and
unresolved leads before retiring this document.

## Earlier problems that shaped the stages

- A plausible explanation can discourage a reviewer from looking for
  defects. Give each role a complete standing brief with shared duties and
  concrete techniques. Supply assignment details at runtime. Reviewers
  need project context even where harness settings exclude root instructions.
- Inconsistent criteria can produce repeated repairs. Distinguish shared
  criteria and interpretation from independent judgements about tradeoffs.
  Precision may matter even where contributors can choose their techniques.
- A menu of approvals can crowd out design discussion. Develop owner
  proposals and alternatives on equal terms, expose the arguments and
  discuss while participation can change the design and build understanding.
- A trigger that requires knowledge taught inside the method can fail
  before the first read. Use circumstances visible to the reader. A change
  warrants investigation and design even when discussion proves unnecessary.
- A fresh session lacks the familiarity contributors accumulate over time.
  Supply enough to recognise where to look and when a method might help.
  Generate component and register locations from declared inputs, with a
  way for authors to explain component purposes. Examine large projects
  and independent workers separately when deciding how much to deliver.

### Stage II. Who needs each part of the review instructions?

A dispatcher can read the entire review method while the worker gets
only a role and an assignment. The normal operation start path selects
the role from the subject commit. It also supplies a short reporting
instruction. Before the split, neither step delivered the investigative techniques
then in the review method. Asking the dispatcher to remember to forward them
on every assignment makes their availability depend on that handoff.

Separate the following concerns when recovering review.

| Who needs help and when | What to provide | Where to look |
| --- | --- | --- |
| Main session arranging review | Choose perspectives, match the scope to the risks and dispatch the work. | Review method with pointers to the roles and what each can uncover |
| Main session preparing this assignment | Identify the change, applicable criteria, scope, materials and routes to evidence. Keep the author's separate defence for later. | Review method teaches preparation. The assignment supplies the particulars. |
| Reviewer investigating and reporting | Explain how to challenge the result, test interpretations, weigh evidence and communicate findings and limits. | Complete standing role, including shared guidance and techniques for that perspective |
| Main session receiving reports | Verify findings, weigh consequences, decide what to do and when to seek reassessment or an owner decision. | Review method |

We tried this split on the section about reviewing agent instructions.
Preparing the materials belongs with the dispatcher. Constructing another
reading and distinguishing a missing decision from a legitimate choice
are techniques for the reviewer. During the transition keep them available
through the existing pointer. When roles are ready, follow the route in
both directions. Can the dispatcher find the relevant role? Can the
recipient investigate from the actual brief without guessing which
sections addressed to the dispatcher also apply to them?

### Making managed investigations discoverable

Revisit the entry point in AGENTS.md and the investigation method
during stages III and IV. In this discussion the main agent reused a
direct Claude helper on selected snapshots. The helper suppressed
session persistence, omitted shell and writing tools and requested
short replies. It obtained useful leads but left no native conversations
to inspect or resume when the owner questioned coverage. Those limits
came from the caller. The managed Claude adapter already offered these
capabilities.

The introduction mentions paid launches and points to general help.
The investigation method explains previewing a distribution. A reader
deciding how to investigate history also needs to recognise when a
managed operation helps, what the worker can examine, how to get a
written report out of a disposable checkout and how to inspect or
continue the same conversation. Try a worked example with Git history,
a detailed file in the scratch supplements directory and a short reply.
Distinguish report depth from reply length. Check discovery from the
point of view of a new contributor who has never heard of the operation
command. The lapse illustrates a risk. It does not establish that
changing the instructions alone would have prevented it.

### Diagnosing a gap

When diagnosing a gap, ask whether the reader lacked basic knowledge,
missed the occasion to act, misunderstood the text, lacked a technique or
omitted an understood action. These can coexist. Consider changing the
tool or representation before adding a behavioural instruction.

## Which checker should judge a historical commit?

Q1332–1334 settle the local exception in
`design@xtask@checking-contribution-history`. Keep the consumer default.
Check each commit as written and the final contribution through the gates.
We are leaving per-revision builds out of CI. During preparation for this
checkpoint the tip checker rejected 220 of the first 246 trees. The last
26, starting at the nested-area transition, passed. That run does not
establish which checks earlier trees passed when written.
