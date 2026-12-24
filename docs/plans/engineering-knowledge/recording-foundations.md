# Relocating principles and assumptions

Use these trials to recover why a declaration matters and what
someone would lose if it disappeared. Start with the [migration
summary](recording.md) for what still governs. The counts describe the first trial.
The declaration example uses the new heading levels. Q1015–1017 revised the proposed
destinations. The remaining editorial proposals need comparison with
the handbook as delivered today.

## Read the foundations together and maintain them with their reasons

The agreed direction is to author principles and operating assumptions
inside the design subjects that explain them. Provide a way to read
the collected declarations across the project with a route back to
each source. Goals remain independently authored owner commitments.
The historical trials below predate the switch. Read the current
collections with `cargo klarch show principles` and `cargo klarch show assumptions`.

Keep the distinction between what kinds of knowledge
mean, where an author maintains the explanation and what a reader can
retrieve independently. A reader can challenge guidance, investigate
a doubtful premise or ask the owner to reconsider a commitment. Those
differences alone do not decide how many registers to provide.

### What the earlier separation achieved

The scoped record search discussion at 6c4ac13c5 considered a proposal
to exempt frozen plan files from reference checks. Its account of case
K16 identified 13 related explanations across three components. No one
entry explained why the common rule should govern future work. See
the first transcript in that revision's scoped-record-search plan,
especially the correction about frozen files and the later caution
against quietly promoting a recurring rule. The original objection to
tagging existing decisions was that doing so would leave the reasoning
in pieces. A single shared subject devoted to the problem changes that
comparison. Repetition can suggest a principle worth discussing without
establishing its justification.

A separate home also gives a contributor a way to read the foundations
together without first discovering the affected components. The current
investigation method asks for that reading. The component lists are
checked, but the retired search's filtering behaviour should not be
assumed of the current tools. In the first inspection here, 26 of 28
principles and one of eight assumptions named every component. Revisit
what readers use a scope for before deciding whether to carry this
declaration forward. These counts describe the present record only.

### Try the alternatives on actual reading tasks

- Reconsider conversion of a map. Could an editor find both the local
  loss of meaning and the wider reason to question automatic migration?
- Start work on an entirely new activity. How would a newcomer learn
  that contributors can start without prior context? Which existing
  subject would the author choose for that premise?
- Revisit one premise of a subject that also contains guidance. Can a
  reader distinguish dependencies on the premise from dependencies on
  the recommended response? What happens when the solution changes?

An independently readable passage has a different purpose from a
warning tag that leads a reader to the whole subject. Keep enough of
the reason in the passage to give the guidance weight and help the
reader recognise when to investigate. Losing the context for an
exception can be as misleading as omitting the rule. Keep the deeper
argument with the surrounding problem and solution.

### Start from the question a contributor might otherwise miss

Read the principles and assumptions together on entering design
investigation. Follow a useful declaration back to
the subject that established it. Give an independent reviewer the same starting point. A contributor may first ask about migration long
after discussing how to represent an area. At that point the reader
should be able to recover the relevant guidance and decide whether the
full argument is needed. A reviewer can independently ask whether the
change fits the reason for the guidance, including grounds to depart.

Before the switch, `klarch show register@principle` gave an inventory.
`klarch partition principle --bodies` and the corresponding assumption
command gave entry texts, with an inventory and locations but without
the introductory explanations of the registers. Together the two
partition outputs occupied 45,207 bytes in the trial. Reading both
authored files took 38,265 bytes. These sizes describe this material,
not a future budget. Simply concatenating full design subjects would
also deliver application details and potentially repeat a subject.

Test a passage an author writes once inside a subject. Read it first
on its own with the subject title and route back, then in the surrounding
argument. Can someone recognise the occasion, apply the guidance in an
ordinary case and tell when to investigate? Can an assumption tell
someone what depends on it and how to recognise an exception? Preserve
the distinction between the two kinds even when both occur in one
subject.

### One collection for two occasions after the switch

An agent investigating a change needs the declarations as they stand
in the working tree. Direct it to `klarch show`. An edit to a subject
can change the guidance or its declared uses before anyone regenerates
files. Reading a committed copy at that point can mislead both the
author and the reviewer.

An owner reading across the project can use a Markdown preview in an
IDE or browse on GitHub. The individual passages remain available in
their subjects even without a build. What earns the generated documents
their place is the ability to read the whole collection alongside its
declared applications, which are scattered across the tree. Reconsider
the extra generated changes and potential conflicts if that reading
proves of little use.

Keep the current files of the former principle register and the former assumption register as generated views.
Group by originating component and area, keeping authored order within
each area. Include the [incoming reliance information](recording-reliance.md).
Put a short visible notice at the top directing edits to the source
subjects. The notice also distinguishes a previous generation from
a project's old authored register during migration. Keep unmarked
authored material available for the adopter to relocate before replacing
it. This includes any useful knowledge in the introductions.

Give principles and assumptions their own identities within design
subjects. Collecting all declarations of one kind for a reader does
not require a register abstraction or a second home for the knowledge.
The register references above identify the old homes during planning.
Retire both whole-register citation forms. Revisit their uses when
moving the declarations. Preserve the individual citation kinds and
reserve their names against custom registers.

| Planned request after the switch | What to read |
| --- | --- |
| `klarch show principles` | All principles in the current design |
| `klarch show assumptions` | All operating assumptions in the current design |
| `klarch show principle@migration-by-hand` | The principle applied to migration work here |
| `klarch show assumption@<slug>` | One operating assumption |

The plural selectors belong to the command. No new checked reference
is needed for them. Warnings can help someone discover a subject to
read. Preserve that possibility in the heading model and defer how
to present them. An alternative usually needs its surrounding argument.

Use a common Markdown rendering for the full CLI reading and the
generated document, allowing differences such as the generated notice.
Keep discovery distinct from reading. A compact inventory helps readers
choose what to read. A request to show a collection should deliver the
full passages. Limit this change to the readings needed here. Keep the
broader CLI proposal in `issue@cli@discover-and-read-project-knowledge`.

Build both readings from the same declarations and relationships.
Keep generated copies out of the sources of entries, citations and
reliance. Otherwise a single declaration would appear twice and a
generated list of applications could itself manufacture incoming
references. Check currency separately.

### Identify the declaration independently of its source

Use a trailing code span such as `principle:migration-by-hand` or
`assumption:no-prior-context` on a level-three heading immediately
subordinate to a design subject. The passage runs up to the next
heading of levels one through three or the end of the document. Include
subsections at levels four through six. A principle and an assumption
can be siblings. Neither can contain another declaration of these kinds.

Preserve `principle@migration-by-hand` and `assumption@no-prior-context`
as project-wide citation identities. Moving the source subject should
preserve incoming dependencies. These are design directions for the
new reader. The current reader still expects separate registers.

Explain applicability in the passage itself. Retire the mandatory
component list. A principle about consumer upgrades can apply to the
first command in a new component before anyone updates a list. A reader
working in an existing component can also encounter many questions to
which that principle has no relevance. The source tells the reader where
the reasoning was established. The circumstances tell them when to use it.

### Moving declarations without losing their reasons

1. Read embedded declarations and relationships on small fixtures while
   the existing registers still serve this project. A declaration gives
   a heading its own identity. Keep its source extent and nesting so
   the reader can attribute a relationship to the correct authoring unit.
2. Coordinate resolution, checking, generation, querying and project
   creation with the switch of our own records. Follow Q1010–1012 in
   [Investigation](investigation.md) for staging on this branch. Retire the shared root-register
   abstraction for goals, principles and assumptions. Goals keep their
   own home. A declaration's source can be in any component.
3. Compare the resulting guidance with the live registers including
   introductions and additions since the first inventory. Discuss related passages
   with the owner in small groups. Look for an existing account of the
   problem or establish one where the reason for the guidance warrants it.

An adopter can start with a temporary design area preserving the old
organisation as prose or subareas. Keep each declaration's identity and move it into the relevant
account as contributors revisit that subject. Document this route so
adoption need not wait for editorial reconsideration of every principle.
Here we will use the move itself to try the new recording method.

### First relocation trial · revised at Q1015–1017

Write the independently delivered passage with enough reasoning to
apply it. Keep detailed examples, historical experience and deeper
justification in the surrounding subject. Read both ways before
retiring the old source.

The first trial placed three passages in
`design@knowledge@preserving-understanding` and
`design@knowledge@design-subjects`. The old registers supplied
`assumption@no-prior-context`, the former principle *preserve-knowledge-for-future-decisions*
and the former principle *recover-the-problem* until the reader changed.
Preserve the distinction between loss and repeated acquisition in the
first subject, together with the issue tracker example, version context
and separate use of historical evidence. The second already explains
when to split an account. The value of incidental discoveries during
a bounded investigation belongs with
`design@methodology@recognise-valuable-knowledge`.

### Reconsider which guidance earns a local declaration

The second group raised a question about the first trial. We develop
the methods and also use them. A passage addressed to someone applying
a method here could be a missing part of the product. Moving every old
principle into a subject would preserve that confusion. Reconsider the
need for each declaration before switching readers.

For example, how can we help an agent avoid acting on false grounds
without making every agent re-establish what the project already knows?
See `issue@methodology@verification-and-use-of-documented-tools` for
the observed work and uncertainty about its cause. Preserve two
distinctions when designing the response.

| Occasion | What warrants attention |
| --- | --- |
| Ordinary use within a documented capability | Follow the documentation unless something gives reason for doubt. |
| Applying an earlier result to another case | Identify which inputs, versions or conditions could change the answer. |
| A consequential factual premise | Check what the available evidence actually establishes. |
| A suspected defect in the capability | Test its behaviour or examine its implementation independently. |

| Purpose of a check | How to choose the work |
| --- | --- |
| Establish a fact | Seek evidence that distinguishes the possible answers. |
| Check continued applicability | Examine what could have changed since the earlier investigation. |
| Obtain independent scrutiny | Form an independent judgement from the evidence before comparing conclusions. |

The discussion settled these distinctions. Use the shared methods for guidance on verification. Separate the reason for designing a method, the advice someone
using it needs and any guidance specific to future choices in this
project. Revisit citations in release design where an appeal to general
verification guidance may hide what the local check actually establishes.

### Reassess the original 28 principles by purpose

Use `design@knowledge@learning-from-our-own-use` before moving a
declaration. The first relocation trial preserved the reasoning, but
assumed both principles would still need separate local delivery.
Q1015–1017 settled the first trial. The standalone registers stayed active
until the reader switched.

- Keep the assumption about prior context. Understanding a commitment
  must be possible without a private exchange. Recovering how people
  arrived at it can still benefit from that exchange.
- Retire the two local principle declarations about future decisions
  and recovering problems at the switch. Their design explanations
  remain. The shared design and recording methods guide contributors
  through a replacement and the judgement of what to preserve.
- Keep the additional local choice as a principle. We develop the
  methodology we evaluate through our own use. A local fix can conceal
  a defect that we could repair for all adopters.

The groupings below are editorial proposals. Compare the shared passages an adopter
receives, excluding our project additions. A similar phrase in the
handbook does not establish that the same audience learns what to do
at the right moment. Preserve the problem and grounds in design even
where the independent declaration goes away.

#### When a body of knowledge needs its own register

Teach this choice in the recording method when revising the guidance
on choosing a home. Try naming the reader and what they would come
to understand even if they knew nothing about the implementation.

| Possible custom subject register | What makes it independently useful? | What belongs elsewhere? |
| --- | --- | --- |
| Numerical methods | Scientists selecting a method and developers implementing it can read the same equations, assumptions and limits. Maintaining one account can prevent two explanations from drifting. | A solver design explains a practical approximation. Grounding can give the convergence measurements under specified conditions. |
| Game design | The game's identity, interacting systems, intended player experience, visual direction and ideas about what makes play engaging can develop together well ahead of the code. | An engineering design explains how a system runs. Playtest observations can challenge a claim about what players enjoy. |

Independence from any single component is a clue. A shared engineering
problem can also span components and belong in a parent's design area.
Ask what readers would still maintain together if the implementation
were replaced. Keep intended experience distinguishable from observed
play and the described method distinguishable from what a release
actually implements. Choose where to anchor the register separately.

#### Teach through the shared methodology

Q1243–1246 moved the former principle *tools-and-judgement* into this group.
See [the second trial](recording-tools.md) for what Design and
Implement teach and which additional local principle remains.

| Existing principle | What to keep or repair before retiring the local instruction |
| --- | --- |
| the former principle *judge-design-and-timing-separately* | Design already separates merit from timing. Keep prior commitments distinct from the mere fact of earlier approval. |
| the former principle *judge-failures-in-context* | Implementation and correctness review discuss intended use. Give designers and reviewers the distinction between an unusual valid input, an unsupported condition and a guarantee that holds independently of expected use. |
| the former principle *scope-of-a-decision* | Design separates purpose, preference and premise. Make sure a proposed interpretation followed by silence cannot become an owner ruling. |
| the former principle *preserve-knowledge-for-future-decisions* | Recording covers omission and actual grounds. Teach the repeated cost of successful recovery and how an author can reveal different consequences of two plausible reasons. |
| the former principle *recover-the-problem* | Design asks for the purpose and recording mentions history. Follow an actual use through the replacement before concluding that the original concern is covered. |
| the former principle *preserve-uncertainty* | Recording covers original grounds. Carry source, version and limits through investigation reports and summaries too. |
| the former principle *reliable-explanations* | Recording covers changed meanings. Teach when repeating a premise with a reference is useful and who would have reason to revisit it. |
| the former principle *verify-claims-before-reliance* | Investigation needs both distinctions above, including ordinary reliance on documented capabilities. Reconsider release citations on their own grounds. |
| the former principle *distinguish-review-findings* | Review explains validity and the role briefs distinguish findings. Preserve independent exploration beyond supplied context and distinguish a challenge to the governing criterion from a violation of it. |
| the former principle *test-observable-behaviour* | The oracles reference covers an actual consumer path. Bring the choice of test boundary into implementation, including when a public interface cannot reveal an internal distinction. |

#### Keep guidance for designing this product

| Existing principle | Additional choice a contributor faces here |
| --- | --- |
| `principle@start-from-adopter-needs` | Which difficulty belongs to developing the tool itself and which warrants a cost for every adopter? |
| `principle@migration-by-hand` | When does migration machinery for our partly structured records justify its maintenance and the risk of losing meaning? |
| the former principle *consider-portability* | Which capabilities can rely on a narrower environment without excluding users of the others? |
| `principle@structure-for-judgement` | Which distinctions should our model or checker carry so that reviewers can spend their attention elsewhere? |
| `principle@conventions-for-modelled-knowledge` | How much freedom of spelling should the model accept while reliably recognising knowledge? |
| the former principle *responsibilities-and-techniques* | Which outcomes and actions should the product require across different projects? |
| the former principle *actionable-guidance* | How can we tell whether an unfamiliar reader could apply the method we ship? |
| `principle@lifetime-cost-of-work` | Where does our design repeatedly spend owners' time and paid inference across tasks? |
| the former principle *economy-of-delivery* | What should the product preserve, select and express more economically, in what order? |
| `principle@trace-knowledge-loss` | Where between recording, discovery, delivery and use should we intervene when a contributor misses something? |
| `principle@protect-project-work` | What can our tools replace or discard given the ownership and recoverability of a particular resource? |
| `principle@declared-project-inputs` | Which assumptions about our checkout would make an answer wrong for another project? |
| `principle@one-computation-per-answer` | Which queries, generated documents, checks and interfaces must agree about the same knowledge? |

#### Separate the two audiences within a passage

| Existing principle | Product choice to preserve locally | Guidance to deliver to adopters |
| --- | --- | --- |
| the former principle *purpose-of-structure-and-citations* | Which uses justify a field or link and what can a check establish about it? | Recording should teach authors how to judge the benefit of a particular citation from both ends. |
| `principle@incomplete-verification` | How can callers distinguish a partial answer from a complete one and still use independent findings? | Teach the execution, coverage and validity distinction wherever a reader acts on results. Review already uses it. |
| the former principle *permissions-and-authority* | Which resources must we supervise while leaving isolation policy to adopters? | Entry and design instructions already separate permission to execute from authority to decide. |

Keep examples and tables where they help readers make these choices.
The groupings do not prescribe a count of replacement declarations.
Check for shared problems before retaining two local principles about
closely related choices.

## Reading the first trial from a fresh project after Q1242

Generated a new project with `cargo klarch init --docs-only` using
the branch build. Read the resulting entry instructions and followed
the relevant methods without our local additions. This tests where an
instruction reaches a reader. Whether agents act on it needs separate
evidence. The live inventory now has 30 principles and eight assumptions.
Include `principle@test-scratch-lifetime` and
`principle@preserve-opportunities-for-judgement` alongside the original
28 when checking destinations.

### Does the first disposition still work?

| Try starting here | What carries the reasoning |
| --- | --- |
| A contributor could reconstruct the reason for a test. Should we explain it? | Record asks what the test leaves obscure and what work the next reader could avoid. It reaches contributors before a change. |
| A procedure disappears. Who still needs the precaution it taught? | Investigate follows the old use. Design traces a case through the replacement. Author separately tests responsibilities, ways of reasoning and discovery of capabilities, including changes to permissions. |
| Someone needs a private exchange to understand a commitment. | The draft assumption in `design@knowledge@preserving-understanding` needs to preserve the distinction between understanding the commitment and investigating its origins. |

Keep the disposition from Q1015–1017. The draft already makes the last
distinction. The additional choice in `design@knowledge@learning-from-our-own-use`
still matters here. A local reminder could conceal a gap for every adopter.

Preserve the introductions when switching. A justified departure and
a reason to reconsider a principle are different. A recurring exception
can expose a bad scope. One counterexample can undermine the argument.
For assumptions distinguish a necessary condition from a common case
that influenced a design. Preserve these distinctions when reading a
collection without opening the whole handbook.

### Evidence and verification · Q1251–1254

Investigate distinguishes ordinary documented use, checking a
consequential claim, reusing an earlier result and independent scrutiny.
Record distinguishes testimony from inference and present reasons from
original ones. Review asks the caller to distinguish execution, coverage and
validity. At the switch retire the local declarations on preserving
uncertainty and verifying claims before reliance. Keep the reasons in
`design@methodology@testing-an-answer` and
`design@methodology@reuse-investigations`.

One incoming use illustrates why the distinction matters. In
`design@knowledge-architect@new-crate-placeholder`,
the account describes a public field indicating whether a crate requires
trusted publishing. It cannot confirm which publisher was configured.
Preserve the two questions, the evidence available for each and the
remaining dependence on owner confirmation. The neighbouring remote tag
lookup can directly answer whether the tag is listed. Simply replacing
both appeals to the former principle *verify-claims-before-reliance* with a pointer
to Investigate would hide the difference. This reads the recorded
argument. Recheck external behaviour when revisiting release practice.

Keep `principle@incomplete-verification` with its existing identity.
The draft in `design@knowledge-architect@limits-of-an-answer` applies
to exploration as well as verification. The register carries the same
wording until the switch. Try an interrupted review, a failed query
and an unread input when comparing the generated reading with the draft.

We revisited the incoming uses outside the plans. In particular,
`design@check@meaning-of-a-pass` specifies what this checker promises.
The root principle guides how to design and communicate such promises.
A change of verdict when a Git setting changes raises a question about
which inputs should govern the verdict. The difference alone does
not establish that a run was incomplete.

### Authoring methodology and operating costs · Q1255–1258

At the register switch retire the former principle *responsibilities-and-techniques*,
the former principle *actionable-guidance* and the former principle *economy-of-delivery*.
Author now teaches these choices to extension authors too. Preserve
their reasons in `design@knowledge@experience-into-guidance` and
`design@knowledge@value-of-guidance`. Separating the cost of following
a direction from the value of keeping the knowledge gives four questions
in Author. A shorter instruction can make the task much more expensive.

Keep `principle@lifetime-cost-of-work` in
`design@knowledge-architect@recurring-work`. Decisions about reusing
worker context or paying for an independent reading arise even when
the instructions remain unchanged.

We removed a declared reliance on actionable guidance in
`design@cli@the-commands-are-a-library-module`. A fresh documentation
project received `klarch show register@goal`. Setting the project command
to `cargo my-project` and regenerating gave
`cargo my-project show register@goal`. This checks how shared instructions
use the prefix. It does not test the behaviour of an extension binary.

### Learning from experience · Q1259–1261

Keep `principle@trace-knowledge-loss` in
`design@knowledge@where-knowledge-was-lost`. Locate the shared
explanation beside the question of what survives a change of contributor
and point to it from methodological knowledge too. A reviewer given
the same incomplete selection as an author may reproduce the omission.

Retire the former principle *evidence-for-methods* at the switch. Keep the table in
`design@methodology@evidence-scope`. Author teaches extension authors
to compare what arrived, what the agent did and the quality of the work.

When designing Retrospective, take a recurring observation from
real work. Compare possible explanations, identify which evidence
could distinguish them and ask what would count as improvement after
an intervention. Look for changes in the work and who reported it
before inferring a trend from report counts.

### Exercising design judgement · Q1262–1265

Retire the three declarations about design merit and timing, the scope
of a decision and judging failures in context at the switch. Keep the
owner's observation about resistance to reversing a recorded choice
in `design@methodology@fork-choice-in-weak-form`. Design now separates
adopting an unanswered proposal under delegation from attributing it
to the owner.

Implement and the correctness role distinguish rare supported inputs,
unsupported conditions and guarantees that hold across both. See
`design@methodology@adverse-conditions`. Preserve the product choice
in a root subject, now part of `design@knowledge-architect@ask-by-reliance`. A single
assumption about concurrent edits could exclude situations a tool
specifically exists to handle. The three former uses of the general
principle in the root design now stand on the actual tool conditions.

### Designing for adopters · Q1266–1269

Keep all three principles with the product choices they guide.

| Question | Destination |
| --- | --- |
| Who else would encounter a difficulty we see in developing klarch? | `design@knowledge-architect@shared-product-scope` |
| Which uses depend on a released behaviour, should we keep it and would a break justify a converter? | `design@knowledge-architect@capability-cost-before-migration` |
| Which capabilities need support in a given environment? | `design@knowledge-architect@platforms-served` |

The compatibility comparison includes actual deployments and commitments
before release. The ranking of migration cost during 0.x still leaves
the decision at stability open. Implement already teaches the release
comparison to adopters.

Two Model passages attributed their choice of path convention to
`principle@start-from-adopter-needs`. The same concern for adopters
can lead to opposite choices. A fixed plans path gives every contributor
a known starting point. A register citation lets readers follow one
instruction across different physical layouts. Preserve those reasons
at the uses.

### Consistency across tools · Q1270–1273

Keep the two declarations in `design@knowledge-architect@agreement-across-tools`.
Distinguish choosing the right project inputs from interpreting them
consistently. Keep ownership of generated destinations with
`principle@protect-project-work`. Design now tries a second caller
when separating responsibilities.

We followed the existing uses in Create, Model, Check and Query.
The set of required homes, the inventory of declarations and the
comparison for generated file currency are shared facts. A second
interface to a comparison need not introduce a second computation.
Choosing which command should expose it needs a separate reason.

Trials in a fresh project distinguished a lost reverse lookup from
two commands agreeing about an absent home with different exit codes.
See `issue@query@show-answers-otherwise-than-the-check-on-some-references`
for the observations and the separate issue with dates. These are
investigation results. No query behaviour changed.

### Ownership and protection · Q1274–1277

- Keep `principle@protect-project-work` with
  `design@knowledge-architect@a-tool-s-writes-lose-nothing-the-project-wrote`.
  Check what the operation may replace and what could actually be
  recovered. Release relinquishes the checkout contents. Scratch for
  the attempt can still hold the only copy of a report.
- Retire the former principle *permissions-and-authority* at the switch. The shared
  introduction and Design already distinguish execution permission
  from authority. The new draft on handing a resource over, since retired
  in favour of `design@methodology@worker-lifetime-delivery`, concerns the lifetime
  of resources our tools control, including after an interruption.
  Adopters choose isolation policy.
- Keep `principle@test-scratch-lifetime` in
  `design@knowledge-architect@scratch-removed-by-a-guard`. The lint
  on the system temporary directory cannot establish how long a
  fixture keeps its guard or whether handles close before cleanup.

### The last three principle dispositions · Q1278–1281

Retire all three at the reader switch.

| What readers need | Where it reaches them |
| --- | --- |
| Keeping independent explanations accurate | Record and its organisation reference ask what changes with a premise and what changes with one solution. See `design@knowledge@shared-premises`. |
| Distinguishing a defect, a disputed criterion and an opportunity | Review and the shared findings guidance reach the coordinator and the independent reviewer respectively. See `design@methodology@review-axes`. |
| Choosing where a test could detect a mistake | Implement asks which consumer could see it and whether an internal invariant needs a direct test. See `design@methodology@testing-sensitivity`. |

For Model and Check the decision about visibility stands on
`design@knowledge-architect@this-repository-s-consumer-interface`.
An extension can call a method through a re-export even if we can
find no calls in this checkout. Other projects may choose different
boundaries for test access.

### Principle inventory before switching readers

Of the 30 active identities, 13 have a draft under the same name.
Retire 17, including the combined permission and authority declaration.
Two new drafts address the additional local choice when using our
own methods and the lifetime of managed resources. Expect 15 distinct
principles from these drafts. These counts describe the trial only.

The inventory caught a missing draft in
`design@knowledge-architect@attention-after-automation` and an incoming
use in the local guide's issue register. Include hidden directories
when looking for uses. Recheck the plans themselves at the switch.
Historical descriptions of retiring identities still have to be
understandable when those identities no longer resolve.

## Relocating the operating assumptions

### Judgement, access and participation · Q1282–1285

Keep the five identities below. Read each passage with its surrounding
problem as well as by itself.

| Assumption | Subject | What would warrant another look? |
| --- | --- | --- |
| `assumption@independent-engineering-judgement` | `design@knowledge@precision-and-discretion` | Agents repeatedly accept unsupported claims even when the evidence and criteria reach them. |
| `assumption@no-prior-context` | `design@knowledge@preserving-understanding` | A standing commitment can only be understood through a private exchange. |
| `assumption@routine-agent-access` | `design@knowledge-architect@development-scope` | Ordinary delegated investigations regularly stop for intervention. Check what access they actually need. |
| `assumption@identifiable-authority` | `design@methodology@fork-choice-in-weak-form` | Willing participants cannot tell who can settle a reserved choice. |
| `assumption@cooperative-participants` | `design@methodology@fork-choice-in-weak-form` | Work repeatedly stalls despite willing participants. Examine what the method asks them to decide. |

Keep `issue@methodology@the-workflow-assumes-one-unnamed-owner` open
for the owner's proposal. Who may decide now, who made an earlier
decision and how to refer to a contributor in prose are distinct
questions. The operating assumption alone settles none of them for
a particular project.

### Coordination and development history (Q1286–1289)

| Assumption | Subject | What would warrant another look? |
| --- | --- | --- |
| `assumption@main-session-coordination` | `design@knowledge-architect@work-coordination` | Several sessions routinely direct one change together, or successors struggle to recover the discussion. |
| `assumption@git-development` | `design@knowledge-architect@development-scope` | An adopter needs revision identity, comparisons, recovery or isolated work without Git. |
| `assumption@linear-development-history` | `design@knowledge-architect@development-scope` | Ordinary integration uses merges. Check separately what each operation needs from a specific range. |

One conversation can coordinate a long undertaking through many
compactions. A single branch can also outlive several conversations.
Keep both cases in view when selecting evidence for review.

All eight assumptions and fifteen principles now have proposed homes.
Review the explanations, their authority and what reaches an adopter
before switching readers. The existing registers governed that review.

## Independent review before switching readers · Q1289

Three Claude Opus 5.5 reviewers used the committed briefs on the
coordination and Git checkpoint. The reports describe that revision,
before the following repairs.

- [Foundations](material/foundations-review/foundations.md) examined
  authority, reasons and application across the proposed collection.
- [Knowledge](material/foundations-review/knowledge.md) traced retired
  guidance and checked what other passages attribute to changed subjects.
- [Instructions](material/foundations-review/instructions.md) followed
  the paths available to adopters. A fresh docs-only project delivered
  the same Author, Design and Implement text after accounting for the
  command name. The correctness role also varied in project context.

### What the comparison recovered

Two readers independently caught a weaker 0.x ruling. The earlier
owner-approved change ranked migration last even against costs other
than lost capabilities. Restore that ordering and the decision about
hypothetical future breaks. Stable releases remain an open question.

Distinguish authority to dispose of released slot contents from a
decision to abandon project work. Correct the explanations in History
and the pool. Git ignoring a file gives no authority to overwrite it.
A credential gives no authority to act on a project's behalf.

The agent's cooperation matters for release approval and for trusting
the review brief on a branch. Preserve the experience behind the
assumption. Add direct reliance there and for the model's Git walk.
At the switch use the old component lists as leads for checking real
dependencies. A shared scope alone cannot establish reliance.

Check what another contributor could infer from a principle alone.
Keep independent test oracles possible. Justify compulsory operations
as carefully as compulsory instructions. Preserve the distinction
between challenging a criterion and finding a defect when combining
reviews. Teach readers to investigate an unstated boundary, including
guarantees that apply under unexpected use.

Correct the design map, the audit pointer and the alleged prohibitions
on sharing checks. The issue about uncited premises reports an earlier
audit. Keep its quotations as historical evidence. Reassess the live
examples when revisiting that issue.

### Where must someone encounter the lesson?

A documentation migration may require a script even when the contributor
has no reason to consult Implementation. The next contributor might
recreate the same script and repeat the same mistakes. This is one
instance of a wider question about noticing opportunities during any
activity.

### Identify opportunities for improvement · Q1290

Make this an active responsibility in the shared introduction.
A contributor who waits to notice a problem can miss an opportunity
even after repeated effort. See `design@methodology@improvement-opportunities`.
Keep the choice of whether to maintain a tool in Implementation. When
revisiting retrospective, distinguish recognising something worth
improving during work from examining a pattern across experiences.
Remember useful practices as well as difficulties. Avoid requiring a
separate report for every task.

### Test resources · Q1291

Teach the reasoning in Implementation. See `design@methodology@test-resources`.
Keep `principle@test-scratch-lifetime` for the workspace's concrete
conventions and the limits of its lint. Reassess the need for a
separate principle after trying the shared guidance.

### Unanswered proposals and integration · Q1292

Clarified the local integration procedure under
`design@knowledge-architect@owner-reservations`. Asking for advice
preserves delegated discretion. Wait for a reserved decision or a
requested examination of the result.

### Still open

Revisit chapter boundaries in Author and Design
if direct reads prove unreliable. A shell preview already truncates
both. Keep the guidance to check that the full chapter arrived.
