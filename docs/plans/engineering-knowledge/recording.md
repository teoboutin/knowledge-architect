# What should survive a change of solution?

The owner remembers two recurring outcomes when asking agents to record
important information. Some sessions omitted consequential knowledge.
Others kept choices as minor as the name of a helper. Asking for every
decision, then excluding cases, left a rich history but made it difficult
to tell what a future reader would actually need. It could also invite
a plausible justification for a choice nobody had examined.

## Agreed direction

Keep the design register. Call the unit of explanation a **design subject**.
An engineering problem may be a need, opportunity, difficulty or tension.
A subject can explain several interdependent problems and choices. Give
the reader a way to recognise the problem from the title and opening,
including when they have never heard of the solution.

| Aspect | Question that helps recover the reasoning |
| --- | --- |
| Problem | What would become difficult, unsafe or impossible if we removed the solution? |
| Context | Whose work is affected, under what conditions? |
| Resolution | How do the parts of the present design address it? |
| Reasoning | What matters when comparing solutions here? What made an attractive alternative unsuitable? |
| Limits | What remains uncertain, which compromises did we accept, and what could change the answer? |

Use these questions to investigate and explain. They impose no fields,
order or quota. Sometimes several options were adequate and an owner
preferred one. Say so. A convincing explanation invented afterwards can
misdirect a later designer. Distinguish a present justification from an
unknown original motivation.

For example, independent reviewers need isolation without paying for
cold builds on every review. Persistent slots address that difficulty.
If a future build cache serves disposable checkouts equally well, the
difficulty still matters even if retaining a slot ceases to be useful.
See `design@worktree-pool@slot-persistence`.

A principle needs enough explanation to recognise the problem and apply
the reasoning independently. Deeper experience can live in a design
subject where useful. An assumption can rule out a difficulty or state
a premise of the solution. Explain what degrades when it fails.

## Discover useful knowledge before classifying it

Begin with the problem and what we learned. What might a competent
contributor reasonably fail to anticipate? What consequence would that
have for their next change? This is a strong signal. Even a familiar
problem may have a hard-won resolution whose parts are difficult to
understand together. Decide what understanding should survive before
choosing its kind, home and form.

Resolving a problem and discovering knowledge about it are separate.
Investigate the symptom, how it arose, why that mechanism could cause
harm, where else the same reasoning might fail and whether a different
approach removes the difficulty. Follow productive questions as far as
they matter. Judge separately how far to investigate, what to repair now
and what to preserve. A narrow repair can leave a wider discovery.

The person who established a fact may now find it obvious. Independent
review should be particularly thorough about what another contributor
could miss. Include omissions that leave no edited design entry to inspect.

### Who recognises knowledge and who maintains the record?

Fold the judgement about what to preserve into design. Investigation
can establish and preserve a finding directly, even when the owner
only wanted an explanation. Consult design when a discovery exposes a
new engineering problem or changes our understanding of the resolution.
A repair during review can be such an occasion.

Replace the separate recording activity with a shared reference on
maintaining records. A reference can be essential to an activity.
Before switching the catalogue, make sure readers can recognise when
to consult it, including on an edit to the record alone. These changes
are agreed but still to be implemented.

### What should a future contributor have to reconstruct?

A successful reconstruction shows what one reviewer could establish
with the leads, time and attention available on this occasion. Even
reliably repeatable work can be worth saving every later contributor.
For example, we recovered the reason to explain citations before their
first use by comparing obsolete instructions and migration inventories.
A maintainer changing the introduction should be able to start with
that reasoning and examine whether it still holds.

Where practical, approach the resulting project before reading the
author's account. Notice which connections you had to make, where you
had to search and which clues made you suspect a constraint. Then look
for important discoveries in the work evidence that you never thought
to seek. A reader who already knows the answer can still identify which
steps another contributor would have to repeat.

Ground a request for documentation in a plausible future task. Explain
what someone could miss, misinterpret, struggle to piece together or
needlessly investigate again. Ask what would let them build on the
established result while checking that it still applies. A successful
cold reading alone cannot settle whether the record is adequate.

## Investigate before retiring

Find the difficulty the earlier choice addressed. Does it still arise?
Some difficulties came from procedures since removed. Others remain but
are minor, or another mechanism now handles them. Where a problem still
matters, compare the old response, alternatives and the consequences of
accepting the difficulty. Reconsider the premises and costs, including
what the old response itself made harder. Follow the reader or operation
through the replacement to check what actually survives.

For the primer example, compare the checker-model-in-primer subject in
crates/agent-skills/docs/design/project-configuration.md at v0.12.0 with
the session and setup inventories under crates/methodology/tests/baseline
in the parent of 25ec38900. The inventory test in tests/port.rs checked
that each decision identifier appeared. The reason for delivery before
first use was lost. Repeating that inventory alone would miss this failure.

An issue identifies something unresolved. A design subject can explain a
difficulty long after the issue closes. Investigate how the symptom arose,
including mismatched abstractions, conflicting priorities or an impractical
requirement. Separate how far to investigate, what to fix now and what
knowledge or outstanding work to preserve. A specific repair can be
appropriate while a broader explanation remains tentative.

## Evidence and questions for the first application

- A historical exercise with four readers and 178 entries gave widely
  different interpretations of a test about future work. See the writing
  decisions in `path@methodology@docs/grounding/workflow-experience.md`.
  Can we help readers notice valuable knowledge without a new eligibility test?
- Two thaum retrospectives reported repeated passes to uncover choices
  bundled together (one-decision-per-head in design-skill-and-heads.md
  at v0.12.0). Four audits found that independent reversal could split a
  rule from its own exception (head-split-by-independent-reversal in
  crates/agent-skills/docs/rejected.md). Could someone seeking either
  concern discover it and still recover the complete tradeoff?
- A comparison of old and new issues must distinguish planning a task
  from actually fixing a defect. Examine real closures. Where should a
  reader learn why a fix worked, and when is its commit enough?
- Test the method on its own rationale in the methodology component.
  Compare a problem that recurs under different solutions, one caused
  by a retired process and an ordinary local choice. Check what a reader
  could rediscover without us. The earlier observations identify risks,
  not a measured improvement from the proposed method.

Keep the general questions in `principle@preserve-knowledge-for-future-decisions`
and `design@methodology@partition-by-argument` in view. Revisit the
recording method, principles, maintained rationale and issue guidance
together. Apply to touched subjects as we go.

## Compare two real closures

Both concern a failed attempt to add a worker checkout.

- In the parent of 1a88eac7c the defect report describes a failing
  post-checkout hook. Git could fail after registering a worktree. A
  retry could obscure the diagnostic, and a later take could treat a
  partial checkout as usable. That fix removed the worktree in the
  observed case. Today `design@worktree-pool@take-resets-slot` explains
  when to preserve and report it instead. A failed operation may have
  made changes, and a hook may have left work outside our disposal
  authority. Preserve the distinction even as cleanup changes.
- The task closed by 7361a1fa7 concerned a refusal before Git wrote into
  the reserved directory. Cleanup existed but a reviewer could remove
  it without failing the suite. A test and its commit can explain why
  we exercise the refusal. Does a separate subject add anything a reader
  changing slot reservation would otherwise miss?

These are candidate examples for discussion. The difference to examine
is what a later contributor needs to recognise about the next change.
Either issue could have exposed a wider design problem.

## Recognise areas independently of the current components

What must remain intelligible together if we replace the current solution?
Try that question during design. Then choose a home from the problem
a future contributor will bring. Our own shared design now starts at
`design-area@knowledge@project-knowledge`. For how to
teach this distinction see `design@methodology@recognising-design-areas`.

Apply the test in both directions. Design and the architecture reference
now compare a shared change and a local one. See
`design@methodology@component-cut-grounds`. The shared design includes
what a reader can recover through mechanical exploration. Query owns
how the answer is built. Keep the requirement and reason visible to
any future implementation.

Leave physical reorganisation open. Reconsidering the boundary between
Model and Check would need to account for Query's current ability to
depend on Model without also depending on Check and its handbook
dependency. Preserve the distinction between trusting a representation
and judging the content even if the code moves. See
`design@knowledge-architect@model-crate`.

### Recover shared reasons across the implementation

Read existing subjects from the perspectives of semantics, organisation,
exploration and integrity in `design-area@knowledge@project-knowledge`.
Keep these as questions to ask of the material. One explanation can
cover all four. Keep an algorithm's selection meaning and the reasons
for mechanical enforcement with the shared problem. Keep representations,
diagnostics and optimisations local when they preserve that meaning.

The first application, `design@knowledge@explicit-knowledge`,
distinguishes finding every subject from finding every declared warning.
The latter operation still needs implementation in Step 5. Check what
the existing reader can silently omit before building on it.

## Read the foundations together and maintain them with their reasons

The agreed direction is to author principles and operating assumptions
inside the design subjects that explain them. Provide a way to read
the collected declarations across the project with a route back to
each source. Goals remain independently authored owner commitments.
The existing registers still serve readers while we design the change.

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

In this checkout, `klarch show register@principle` gives an inventory.
`klarch partition principle --bodies` and the corresponding assumption
command give entry texts, with an inventory and locations but without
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

### One collection for two occasions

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

Keep the current files of `register@principle` and `register@assumption` as generated views.
Group by originating component and area, keeping authored order within
each area. Include the incoming reliance information described below.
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

| Request | What to read |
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
`assumption:no-prior-context` on a level-four heading immediately
subordinate to a design subject. The passage runs up to the next
heading of levels one through four or the end of the document. Include
level-five and level-six subsections. A principle and an assumption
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
2. Switch resolution, checking, generation, querying and project creation
   together with our own records. Retire the shared root-register
   abstraction for goals, principles and assumptions. Goals keep their
   own home. A declaration's source can be in any component.
3. Compare the resulting guidance with all 28 principles and eight
   assumptions, including the introductions. Discuss related passages
   with the owner in small groups. Look for an existing account of the
   problem or establish one where the reason for the guidance warrants it.

An adopter can start with a temporary design area preserving the old
groups. Keep each declaration's identity and move it into the relevant
account as contributors revisit that subject. Document this route so
adoption need not wait for editorial reconsideration of every principle.
Here we will use the move itself to try the new recording method.

### First relocation trial

Write the independently delivered passage with enough reasoning to
apply it. Keep detailed examples, historical experience and deeper
justification in the surrounding subject. Read both ways before
retiring the old source.

The first three passages are staged in
`design@knowledge@preserving-understanding` and
`design@knowledge@design-subjects`. The current registers still supply
`assumption@no-prior-context`, `principle@preserve-knowledge-for-future-decisions`
and `principle@recover-the-problem` until the reader changes.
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
Q1015–1017 settled the first trial. Keep the standalone registers active
until the reader switches.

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

These are editorial proposals. Compare the shared passages an adopter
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

| Existing principle | What to keep or repair before retiring the local instruction |
| --- | --- |
| `principle@judge-design-and-timing-separately` | Design already separates merit from timing. Keep prior commitments distinct from the mere fact of earlier approval. |
| `principle@judge-failures-in-context` | Implementation and correctness review discuss intended use. Give designers and reviewers the distinction between an unusual valid input, an unsupported condition and a guarantee that holds independently of expected use. |
| `principle@scope-of-a-decision` | Design separates purpose, preference and premise. Make sure a proposed interpretation followed by silence cannot become an owner ruling. |
| `principle@preserve-knowledge-for-future-decisions` | Recording covers omission and actual grounds. Teach the repeated cost of successful recovery and how an author can reveal different consequences of two plausible reasons. |
| `principle@recover-the-problem` | Design asks for the purpose and recording mentions history. Follow an actual use through the replacement before concluding that the original concern is covered. |
| `principle@preserve-uncertainty` | Recording covers original grounds. Carry source, version and limits through investigation reports and summaries too. |
| `principle@reliable-explanations` | Recording covers changed meanings. Teach when repeating a premise with a reference is useful and who would have reason to revisit it. |
| `principle@verify-claims-before-reliance` | Investigation needs both distinctions above, including ordinary reliance on documented capabilities. Reconsider release citations on their own grounds. |
| `principle@distinguish-review-findings` | Review explains validity and the role briefs distinguish findings. Preserve independent exploration beyond supplied context and distinguish a challenge to the governing criterion from a violation of it. |
| `principle@test-observable-behaviour` | The oracles reference covers an actual consumer path. Bring the choice of test boundary into implementation, including when a public interface cannot reveal an internal distinction. |

#### Keep guidance for designing this product

| Existing principle | Additional choice a contributor faces here |
| --- | --- |
| `principle@start-from-adopter-needs` | Which difficulty belongs to developing the tool itself and which warrants a cost for every adopter? |
| `principle@migration-by-hand` | When does migration machinery for our partly structured records justify its maintenance and the risk of losing meaning? |
| `principle@consider-portability` | Which capabilities can rely on a narrower environment without excluding users of the others? |
| `principle@structure-for-judgement` | Which distinctions should our model or checker carry so that reviewers can spend their attention elsewhere? |
| `principle@conventions-for-modelled-knowledge` | How much freedom of spelling should the model accept while reliably recognising knowledge? |
| `principle@tools-and-judgement` | Which parts of the work should our tools perform and which questions should reach an agent? |
| `principle@responsibilities-and-techniques` | Which outcomes and actions should the product require across different projects? |
| `principle@actionable-guidance` | How can we tell whether an unfamiliar reader could apply the method we ship? |
| `principle@lifetime-cost-of-work` | Where does our design repeatedly spend owners' time and paid inference across tasks? |
| `principle@economy-of-delivery` | What should the product preserve, select and express more economically, in what order? |
| `principle@trace-knowledge-loss` | Where between recording, discovery, delivery and use should we intervene when a contributor misses something? |
| `principle@evidence-for-methods` | Which claims about our product can a controlled probe establish and which need experience in real work? |
| `principle@protect-project-work` | What can our tools replace or discard given the ownership and recoverability of a particular resource? |
| `principle@declared-project-inputs` | Which assumptions about our checkout would make an answer wrong for another project? |
| `principle@one-computation-per-answer` | Which queries, generated documents, checks and interfaces must agree about the same knowledge? |

#### Separate the two audiences within a passage

| Existing principle | Product choice to preserve locally | Guidance to deliver to adopters |
| --- | --- | --- |
| `principle@purpose-of-structure-and-citations` | Which uses justify a field or link and what can a check establish about it? | Recording should teach authors how to judge the benefit of a particular citation from both ends. |
| `principle@incomplete-verification` | How can callers distinguish a partial answer from a complete one and still use independent findings? | Teach the execution, coverage and validity distinction wherever a reader acts on results. Review already uses it. |
| `principle@permissions-and-authority` | Which resources must we supervise while leaving isolation policy to adopters? | Entry and design instructions already separate permission to execute from authority to decide. |

Keep examples and tables where they help readers make these choices.
The groupings do not prescribe a count of replacement declarations.
Check for shared problems before retaining two local principles about
closely related choices.

### Second trial · What does a mechanical operation buy us?

Editorial proposal for discussion. Try the questions on one case.
An author knows that a count of missed readings depends on a particular
instrument convention. Which parts should we ask the author to supply?
What can we then do reliably for the next investigator?

| Choice | How to decide | Example |
| --- | --- | --- |
| What should a tool do? | Separate a judgement from the predictable work around it. Compare the cost and consequences of repeating that work with providing a reusable operation. | The author identifies the dependency. A reader can then receive the conditions on the evidence without tracing the same link manually each time. |
| Which meaning should the model carry? | Try using the information later. Compare what each participant must notice and decide both with and without the proposed structure. | A list of premises lets us retrieve relevant findings. A declaration that the author considered the evidence gives us no such route. |
| How tightly should we constrain its expression? | Try a plausible alternative spelling. Would it convey a useful distinction? Could a reader believe a declaration worked when tools silently missed it? | Give a reliance one recognisable spelling. Leave authors free to explain how the measurement depends on the convention. |
| How should readers reach it? | Start from each end. Which identity and qualifications must survive on the way? What does success actually establish? | Look up the comparison and see which export was tested. Start at the finding and find the comparison. Neither lookup establishes whether the comparison is sound. |

The first choice spans all tools. Consider a root principle near
`design@knowledge-architect@shared-product-scope`. For the second,
try combining `principle@structure-for-judgement` with the question
about requiring a field from `principle@purpose-of-structure-and-citations`
in `design@knowledge@explicit-knowledge`. Preserve the effect of an
empty home on what contributors think to record and the cumulative
cost of small judgement calls. Keep the third choice independently
discoverable for anyone designing a syntax. For the last, compare
`design@knowledge@citation-purpose` with the shared recording method.
The latter already asks authors to try both directions. The former
explains what lookup tools must preserve.

#### Who would otherwise have to reconstruct this operation?

Q1021–1023. A maintained operation preserves engineering knowledge.
Successive sessions can each write a script that works for their own
examples. Unless they share it, a defect found and fixed by one session
can recur in the next. Keep the tests and make the operation discoverable
where the next contributor would recognise the need.

This applies to adopting projects too. Automate routine project work
locally. The Rust scaffold provides xtask for that purpose. Also look
outward when designing a product. Which operations would its users
routinely have to devise independently? Consider supplying the common
part. Knowledge-architect has a particular audience for development,
knowledge preservation and working with our own tools. Our owner decides
which capabilities we undertake to ship. Recurrence alone creates no
publication commitment.

Q1024–1028. Teach two choices separately. What warrants preserving
as a reusable operation? Which decisions still belong to the caller?
During product design ask what consumers will routinely need to build
around a feature. During implementation notice repeated work, even
when an issue is the appropriate extent of the response. The setup reference
explains adopting xtask, but a contributor discovering repeated work
after setup has little reason to consult it.

#### When automation changes what a contributor notices

The owner identified two plausible effects of a rename tool. Reducing
the work of editing links can free attention for the consequences of
the change. It can also cause a contributor to treat a successful rename
as completion of the whole task. These are possibilities to design for.
We have no observation of agents using this proposed command.

Q1029–1030. Keep `principle@preserve-opportunities-for-judgement`
for both agent-facing tools and changes to methods. Ask what
question an agent might reasonably think a successful result settled.
Compare that with what the operation establishes. If the difference
matters, decide where to make the remaining judgement apparent and
what information would help the agent exercise it. A rename preview
could group affected passages by the claims that cite the entry.
The method can teach how to check those claims. A routine confirmation
would provide little evidence that any claim was examined.

The recording method now opens with the responsibility. On an edit,
preserve the soundness of the knowledge that uses what changed. A
pure spelling correction may leave no inference in doubt. A change
from a commitment to advice may undermine claims even with no change
of identifier. Read the affected arguments across component boundaries.
The current section on changes of meaning already teaches how to do it.
Revisit the remaining local declaration when shared guidance is ready.

#### Where to examine consequences

Q1032–1034. Teach investigation of consequences as a general engineering
technique. Follow the implications of changing an interface or a component
boundary as well as a recorded claim. Design weighs the consequences,
implementation can reveal more, and recording keeps the resulting account
sound. Independent reviewers reconstruct the effects themselves. The
author’s inventory can supplement their search. These are responsibilities
across activities. For a retrospective investigation, entry
may be through an apparently sound passage that contradicts a much
older decision. A reader needs a way to follow the same question
independently of a current proposal.

Q1031. Recommending a gate is an ordinary design choice. Keep the
specific decisions in `design@gates@recommended-gate-list`.

#### How much of recording needs to travel with every design?

Q1035–1040. Agreed direction. Try the split
from the perspective of a contributor who reads investigation, design
and recording together before any change, then discovers the need for
a more specialised account.

| Situation | What the method itself should enable | What a reader could seek out |
| --- | --- | --- |
| Discovering knowledge during a discussion | Recognise a useful problem, premise, observation or uncertainty. Choose a home and know which details to capture while available. | How to organise a survey or measurement for reuse and cite its supporting material. |
| Writing an ordinary design subject | Recognise a complete explanation. Use the questions about the engineering problem and one complete example such as aligning measurements on a load event. | Compare several ways of explaining a failure, a tradeoff or a set of related choices. |
| Growing the record | Recognise an independently useful explanation, shared premise or emerging area. Choose who owns it and connect it to its uses. | Work through a split, shared context, reading maps and the effects of moving an explanation. |
| Revising an account | Check what its readers can still conclude and what to repair. | Follow an older claim through reorganisations and changed identities when today's links are insufficient. |

Test the ordinary route without consulting a reference. A contributor
should know how to record a straightforward change and recognise when
the examples no longer suffice. Keep the distinctions that let someone
notice that they face one of the more difficult cases.

Judge each chapter by focus, usability and whether a normal read
delivers it in full. Readers can open more files as different questions
arise. Preserve the conceptual tables and the complete load example.
The current recording method reached Claude Read, Codex and Pi in
full but Claude Bash returned a preview. See
`grounding@methodology@handbook-file-reads`. Leave margin for project
additions where practical. The earlier size estimate is no target.

Q1041–1043. Use 30 KB as a prompt to examine the published chapter.
The introduction advises direct reads and recovery of missing ranges.
The first split keeps the tables and the load comparison example in
recording. Follow knowledge/grounding to give findings an address,
knowledge/design-examples to compare the two Git explanations and
knowledge/organisation for competing ways of dividing an account,
shared premises and introductions. Keep the concrete steps for an
ordinary citation and incidental issue in the method. Check whether
readers recognise these occasions as we use the new arrangement.

#### A citation can keep its destination and lose its authority

In “Adopt the revised foundations and reconnect dependent decisions”,
look at the diff of the root issue about renaming an entry or component.
The citation changed from an owner goal to `principle@tools-and-judgement`.
The surrounding words still said that the project owes a command once
the owner accepts the generic task. Read the parent revision's
docs/goals/built-on-the-model.md. Its goal made a conditional promise
about recurring tasks. Today's principle helps separate predictable work
from judgement. The difference matters even if the operation is useful.

The issue describes scripts that changed quotations and unrelated code.
That is evidence for improving how contributors identify and edit uses.
It cannot establish that the project promised a command. The issue
flagged its historical setting. The xtask design in general.md also
attributed the earlier promise to the principle, without that warning.
The repair reached beyond knowledge. Searching for the old promise
also exposed passages attributing it to the root product scope subject.
For example, the recommended Rust gates and the optional cross-system
gate both represent owner choices, but inclusion in a recommended set
and availability for adoption are different commitments. Retain the
specific choice where the passage supplies it. Do not deduce one from
the general policy or assume a product commitment never existed just
because its citation was wrong.

An independent reader caught a third destination in the issue about
plan label numbers. The old citation had been replaced by a principle
on incomplete verification. Searching the two known replacements missed
it. Start at the earlier revision too. Inspect its incoming references
and follow the changes forward. For the gates example, also read the
goal generic-tools-and-procedures-are-shipped in docs/goals/together.md
in the parent of the foundations change. It governed sharing a generic
part, separately from deciding when a task deserved a tool.

For historical review, recover the proposition a passage used to rely
on. Inspect a revision where the citation and target still coexisted,
then compare what a reader would conclude under each version. A
substitution can preserve the topic while changing who is bound, the
conditions or the force of the claim. Try this even when every current
citation resolves.

### Authoring methods is itself an activity we support

Adopters can extend the handbook. The current handbook reference
explains where to put sources, how to declare additions and how to
generate them. An author deciding whether a new instruction will help
needs guidance before writing the source. Our own handbook revisions
present the same problem. Revisit the local candidates above against
the handbook we intend to ship, including this activity.

The v0.12.0 agent-configuration skill reached authors when deciding
what to teach, and gave people reviewing the result the same criteria.
It asked what an agent would do differently, who needed the text and
when, how a change interacted with its surroundings and what extra
work it would cause on every other occasion. Revisit those questions
without reinstating a compulsory test of each clause or requiring
observations of agent behaviour to justify every useful technique.

Start with responsibilities and techniques, actionable guidance,
lifetime cost and the three forms of economy. Examine the relevance of
tracing knowledge loss, evidence for methods and the division between
tools and agents. Keep design reasoning explaining why we teach each
distinction. Test for additional local choices after accounting for
what an extension author following the new method would already know.
See `design@knowledge@learning-from-our-own-use` for the five dimensions
of a transfer and the limitations of assessing our product here.

Make the force of each instruction intelligible where the reader acts.
Within the workflow an applicable essential responsibility takes
precedence over competing advice, including local principles. An author
can offer ways to fulfil it while leaving the means open. The handbook
reference currently allows projects to replace advice. Clarify what
happens when a local addition appears to waive a responsibility, and
how to surface a conflict with an owner commitment. Keep these questions
distinct from how prominently to label a passage.

### Reading from a principle or assumption in both directions

Give the reader the declaration's title, citation and complete authored
body. Name the component, area and enclosing subject with its title and
citation. Follow that route for the deeper justification. Also list the
titles and citations of entries declaring direct reliance. When the source
is an embedded principle or assumption, show that exact declaration
and a route to its enclosing subject. Attributing the dependency to the
entire subject would change its meaning. Include any explanation given
with the reliance so a reader can see which premise mattered.
These give concrete applications to investigate. Make clear once in
the collection that reliance is optional and ordinary citations serve
many purposes. A missing declaration says nothing about applicability.

In a text inventory at the commit “Give project and methodological
knowledge a common component”, read level-three design subjects from
the declared components. Count backticked targets in the final reliance
lists. The 625 subjects yielded 440 design targets and 12 principle
targets across five principles, with no assumption targets. Printing
each of the latter twelve applications as a bullet with source title,
em dash and backticked citation took 1,814 UTF-8 bytes. The sample
predates the migration of the record. It cannot predict later volume.
For instance, the assumption about linear history has several incoming
citations but no declared reliance in that inventory.

### Give each direct reliance one source

Keep the meaning in `design@knowledge@direct-reliance`. Replace the
mandatory final position of the optional list. It can leave the same
line looking like part of both the last embedded declaration and its
surrounding subject. Use one bullet per relationship, with a marker
followed by an ordinary typed reference. Allow an explanation when
the reason for the relationship would be hard to recognise.

```markdown
### Handling upgrades `##upgrade-policy`

- `relies-on` `principle@<migration-support>`

#### Offer mechanical help where it preserves meaning `principle:<migration-support>`

Compare the cost of manual repair with the risk of losing a distinction.

##### When a hand repair is feasible

- `relies-on` `assumption@<adopter-repairs>`
  A contributor must be able to recover the intended destination.

#### Testing the result

- `relies-on` `design@<reader>@<map-order>`
```

Start the bullet at the left margin with a dash. Keep the marker and
one checked target alone on the first line. An optional explanation
continues on immediately following lines indented by two spaces, ending
at a blank or unindented line. This gives a reader following the
relationship backwards the relevant explanation without taking in
the rest of the argument. Use Markdown list items to distinguish
declarations from examples in code blocks. Diagnose recognisable
misuse of the marker without guessing the intentions behind ordinary
bullets. Leave the wider question of Markdown structure to
`issue@model@markdown-structure-in-the-model`.

The first and last declarations belong to the subject. The middle one
belongs to the principle, even inside a deeper subsection. At each
site take the nearest enclosing entry with its own identity. Ordinary
headings divide the argument without becoming sources. Allow a subject
and a declaration inside it to refer to each other. Containment alone
establishes no reliance. An entry referring to itself is a separate case.

Represent containment, citations and semantic relationships distinctly
in Rust. A reliance contributes a citation to its target. Further
citations in its explanation remain ordinary citations. Accept design
subjects, grounding subjects, principles and assumptions on either
end. See [investigation](investigation.md) for the shared subject
layout and delivery of grounding qualifications. Diagnose malformed
declarations, unresolved targets, direct self-reliance and duplicate
declarations of the same relationship from the same source to the same
target. Bring multiple reasons together. Two declarations in one
subject can independently rely on the same premise. Leave other
relationship kinds for later.

### Use cycles to test the division into subjects

A text inventory of the same revision as the delivery trial found 452
reliance items in 292 subjects. All 17 subjects on cycles participated
in reciprocal pairs. Use these as leads when revisiting a subject.
Allow cycles without a checker finding. The judgement is explained in
`design@knowledge@direct-reliance`.

For example, read `design@knowledge-architect@checker-asks-git-through-the-crate`
and `design@knowledge-architect@git-crate` together. The old division
asks us to justify both the existence of a crate and the direction to
use it. The owner proposed starting with the problem shared by several
tools. Try this outline when we revisit the subject.

```markdown
### How can several Rust tools drive Git safely and consistently? `##shared-git-access`

#### What can go wrong across tools

A checker can judge a different repository from the one a contributor
intended if Git inherits repository settings from the caller. Dropping
every setting can also give the wrong answer. A commit hook needs the
index selected for that commit. Every new operation faces these choices.

#### Sharing the implementation

Give callers operations on repositories and keep process setup and
its tests together. A separate library lets history and worktree tools
use those operations without bringing in the checker's dependencies.

#### Adding a Git operation to a tool `principle:shared-git-access`

When a tool needs to query or change a repository, look for the
operation in the shared Git library. Extend it there if necessary.
A private invocation can silently bypass the rules that keep callers
in agreement about which repository and index they are operating on.
```

This is an illustration. Preserve the open question of scope for test
fixtures and maintenance tools in
`issue@git@whom-the-git-library-serves-and-why-no-tool-wraps-git-have-no-argued-head`.
A second reciprocal pair connects the crate choice to
`design@git@the-library-brings-no-parse-of-the-model-into-a-tool-s-build`.
Check whether that local constraint follows from the same argument.
The details of how an invocation selects the right index still answer
a separate question. The similar split between
`design@knowledge-architect@cargo-reader-crate` and
`design@knowledge-architect@tools-read-cargo-through-the-crate` gives
another case to try. Keep the specific reason for sharing each service.

### What the knowledge concerns and how a contributor uses it

See `design@knowledge@experience-into-guidance` for the progression
from project experience to a potential shared method. The owner also
suggested direct use of a local principle as a fragment in a handbook
extension. Revisit `issue@knowledge@handbook-principle-fragments`
after we can read declarations independently.

The shared component now has two areas under `register@knowledge@design`.
See `design@knowledge-architect@knowledge-component` for the current
relationship to the four implementations. Plan to nest Model, Methodology,
Check and Query under Knowledge later. Nesting follows directory paths,
so that move will need workspace and dependency changes. Keep the
parent free of Rust code. Whether to merge any crates is independent.

At v0.12.0 the agent-skills design on components already distinguished
a code-free intermediate component from a crate and warned that readers
starting in a child might overlook the parent. Recover that route while
retaining selection by the engineering question. The parent's map can
help a reader decide what to open. Reading every sibling's design would
defeat the purpose of grouping shared knowledge.

## Growth, discovery and composition

The central purpose is to let future contributors build on understanding
already established. Distinguish establishing an explanation from checking
that it still applies. A reviewer can contribute such an explanation even
when the implementation is sound. Keep the main session responsible for
integrating it without requiring a justification for every successful check.

When valuable knowledge grows, improve organisation, discovery and
delivery. Use a component or level-two heading to group related design
subjects into a broader design area for now. Each subject should answer
its own question intelligibly, including the local consequences of shared
premises. Leave the exact mechanics of assembling a wider explanation
to `issue@knowledge-architect@which-relations-should-guide-knowledge-selection`.

How much must a reader load to answer
one question? Which wider accounts can we assemble and what connects the
parts? A small total word count answers neither question.

For a concrete probe, use the tree at the commit “Separate what a repair
resolves from what it teaches”. Start at the slot persistence entry above.
Take design entry bodies from the design partition with bodies, intersect
backticked design references with the entry identifiers and follow outgoing
links, counting each entry once. Compare the model's span observations.
The first hop gives four entries including the starting point. Two hops
give thirteen. Following every such link to exhaustion reaches 364 of 614.
Restricting this example to the explicit Relies on lists reaches only two.
These are reachability counts. They establish neither relevance nor what
a future selection method could achieve. A declaration of dependency
answers a different question from which explanations belong together.

A handwritten restatement can support local completeness when a change to
the premise would already require reconsidering the local account. Cite
the maintained claim so an editor can find that use. The chief danger is
a missed update that leaves plausible but false advice. Investigate checked
verbatim quotations later alongside
`issue@check@citation-regime-over-any-pinned-text`. Matching words alone
cannot establish that surrounding qualifications or local inferences
still hold.

## Reading at several scales

A method teaches a contributor how to do the work. Its design explains
to a maintainer what difficulty it addresses and why we chose this
approach. Both readers need a coherent account. When changing one,
compare what the other promises with what a reader actually receives.
A limit on repeated sentences would defeat that purpose.

Require at least one internal heading in each design subject in the
new format. The writer chooses the names, purposes and order. The
opening can explain the problem directly, with a level-four heading
introducing the part a contributor might otherwise miss. A short
subject can use that division too. Avoid manufacturing an alternative
or a warning just to fill a prescribed section.

Expose the internal headings in the outline. Someone selecting subjects
needs to recognise a relevant application or premise even when the
subject title names another. Someone inside the subject needs to tell
where the explanation changes purpose. A heading such as “How the
fixture exclusion also hides real comments” serves both readers.
The checker can establish the presence of the landmark. Judge its
usefulness by reading the outline and then the account. During migration
keep mechanical moves separate from authoring these landmarks. Decide
how to phase enforcement before changing the checker.

The first two worked subjects use this approach. Both
`show` and `partition --bodies` retained their complete text. The short
introduction under Project knowledge is visible in the document but
was absent from both the individual lookup and the area partition
during that trial. This gap prompted the later work on delivering
shared premises.

### Design directories and the methodology trial

The default heading-register scaffold produces a file unless a directory
already exists. Converting later requires reorganising existing text and
adding navigation. The owner observes that agents extending the file
rarely undertake this. See the conversion of the earlier skills register
at 439acbf63 and the core register at 246d7966c. A directory can still
grow a single large file. It makes adding a new area an ordinary edit
with its own place in the navigation. An author no longer has to move
the whole register before making room for the area.

We intend to require a directory for the design register alone. Leave
other heading registers alone, including the single-file goals home.
Revisit the shape of assumptions separately if useful. Try the layout
in `register@methodology@design` before changing the general rules.
The scaffold and checker still support both shapes.

The trial uses a README as a map and one document per area. Each area
has a title and an introduction. Level-two headings can group related
subjects. The group names are lookup text, so a change can affect a
saved selection even when every entry identifier survives. For example,
the former Project knowledge group now spans three groups in one file.
Try `cargo klarch partition design --anchor methodology --heading "Discovering valuable knowledge" --bodies`.

The owner found this much easier to navigate. Keep the six areas
provisional. Recovering a problem behind an old instruction may change
which subjects belong together.

### Give exploration tools the structure readers see

Today partition selects by register, anchor and level-two heading. It
derives that last heading separately for each entry, sorts by path and
line, omits introductory prose and supplies the same bodies to workers.
A tool cannot reliably explain how subjects fit together from this
flat result. Preserve the distinctions in the Rust model while we still
have the document structure and source locations.

| Part | Meaning for a reader | What to represent |
| --- | --- | --- |
| Register | How to navigate this component's design | README introduction and areas |
| Area | How related problems fit together | One document, its title, introduction and groups |
| Group | A closer relationship within the area | Each explicit level-two group has a slug, title, introductory text if present and ordered subjects. Subjects can also precede the first group |
| Subject | One independently useful explanation | Existing identity, title and full body including author-chosen subsections |
| Internal heading | A landmark in the author's explanation | Free title, level, optional controlled tags and source extent within its subject |

Use the entity table for subject identity. Retain source locations
throughout. Read areas in README navigation order and the contents of
an area in document order. Select an area by its path relative to the
register, independent of the displayed title. Retain selection by group
heading. All 40 areas in the four existing project design directories
already appear in simple inline links in their README lists.

Keep subject lookup self-contained. In a collection, deliver the relevant
introductions once for each reader, even if a worker starts partway
through a group. Let a reader request one whole area. Leave the purpose of
individual subsections to the author.

Give every explicit level-two group in a design area a citation identity.
Creating the identity only at first use asks a contributor to edit
another document, possibly outside the scope of the task. Taking a
shortcut can then look preferable. A reviewer would have to notice the
lost relationship. Keep grouping itself optional. Internal headings
within a subject remain landmarks chosen by the author.

Make migration cover existing directories too. Across the 24 components
we counted 89 level-two headings in 60 design documents excluding
navigation pages. Of these documents, 45 have a single group. Preserve
existing heading selection by keeping the slug separate from the title.

### What a heading can tell a tool

Keep the title free. Let an author identify a warning within a design
subject so a reader can retrieve warnings without guessing from the
wording of headings or reading every subject. The title still needs to
help a person recognise the occasion. The subject supplies the premise
and the grounds for taking it seriously.

For example, a reader looking at a migration could recognise “When a
passing migration has lost citations”. A tool listing warnings also
needs to distinguish that section from a history of a past migration
under the same title. Conversely, “How a plausible reason can mislead”
in `design@methodology@grounds-for-a-choice` explains a risk. That
alone need not put the section on a list for future observation.

Use optional tags on internal headings. Start with a controlled
vocabulary so the handbook can teach what each tag tells the reader
and tools can diagnose an unknown name. Free keywords would give a
reader little more than searching the titles. Consider additions when
someone can explain which operation they would enable.

| Tag | What a reader hopes to find | Example title |
| --- | --- | --- |
| Warning | An observation that could overturn a premise even when the work looks successful | When a passing migration has lost citations |
| Alternative | An option worth reconsidering and the grounds for choosing differently | Why we stopped reading every neighbouring alternative |

The second lets a contributor reopening a choice recover alternatives
without maintaining a separate register. The low yield of routinely
grading neighbouring alternatives, recorded in
`design@methodology@rejected-citation-direction`, concerns a different
task. A reader explicitly looking for earlier alternatives can benefit
even if most investigations have no reason to ask.

**Select by heading, read and cite by subject.** The outline can show
which headings matched and where. Someone opening a match needs the
problem, premises and other choices in the same account. Keep the
subject as the unit of explanation, citation and distribution to
investigators. Multiple matches in one subject should yield that
subject once. A writer can rename or regroup sections without repairing
incoming references. A search for a tag finds explicit declarations.
An empty result cannot establish that nobody considered an alternative
or that a design carries no risk.

Today the partition command selects entries and balances their full
bodies by byte length. Its heading filter selects level-two groups.
Keep this distinct from matching a tag within a subject. The show
command already takes the reference of the complete subject.

Write each tag in a separate trailing code span after the free title.
The explicit prefix distinguishes a classification from a slug and
from the older hash notation discussed in
`design@check@hash-slug-span-read-by-no-lint`. Leave the spelling of
identifiers elsewhere unchanged.

```markdown
#### When a passing migration loses citations `tag:warning`
#### The cost of accepting every span containing an at sign `tag:alternative`
##### When a broader grammar would deserve another trial `tag:alternative` `tag:warning`
```

Accept tags at levels four through six within a design subject.
Diagnose unknown and repeated tags on a heading. A nested heading
carries only its own declarations. A parent title can supply context
in an outline without transferring its tags to the child. In the
example, selecting alternatives should show two matching headings
inside one subject and count its body only once. An untagged child
would still be read with that body.

### A warning outline for review

Use the outline to offer reviewers the warning headings of relevant
components with their containing subject references. Keep project-wide
listing available. Let a reviewer choose which accounts to investigate.
A list of headings gives the reviewer a chance to notice an unexpected
failure mode without paying for a full read of every subject. Requiring
a verdict on each line would turn it back into the old sweep. See
[how warnings reached readers](model-recovery.md).

Offer the outline separately where hearing even the title could
give a cold reader the answer they are meant to discover. For a change
with a readable comparison at the same pin, include warnings from both revisions. A
refactor can delete the only warning that would help someone recognise
a regression. Make warnings found only at the base visible and identify
the revision of each match. A heading can disappear because someone
renamed it, integrated it elsewhere or solved the underlying problem.
Group matches by subject identity and compare exact heading titles.
Show unchanged titles once and distinguish base-only and new titles.
A rename appears as one of each. Avoid inferring correspondence.
An unchanged title says nothing about changes to the body. Let the
reviewer judge what happened.

### Explore the record at a commit

Support exploration of the working tree and of a chosen commit.
A contributor investigating an older choice should be able to follow
its references in the project as it stood. Resolve a requested revision
once and use its own manifest, ownership and documents throughout.
The assigned commit already supplies the handbook role. The optional
register partition comes from the caller's working tree, which can
differ from both commits. See `path@cli@src/cli/operation.rs`. Keep that
distinction visible.

Git can give changed paths, including both sides of a rename, and the
manifest can identify the deepest component containing each path.
See `path@git@src/history.rs` and `path@model@src/manifest.rs`.
Use each revision's ownership when finding directly touched components.
A warning about a method used during review may live elsewhere.

Before building a comparison outline, compare the checker versions pinned
in the two manifests. If they differ, warn the reviewer and skip building
the base model. The owner expects this mainly during infrequent consumer
upgrades. Maintaining historical readers for those occasions would have
little payoff. Keep review available with the subject outline and direct
the reader to inspect the earlier files and history manually. Give the
base revision and a starting point such as paths removed by the diff.

Use the same fallback if the pins cannot be compared or the base model
cannot be read. An equal pin permits an attempt. In this repository both
manifests can say “self” across a format change. There is no need for a
special version inference here. An assignment without a comparison
naturally has only one outline.

For instance, the warning about a misspelt reference kind at v0.12.0
was in the model component's tripwires document. It survived in prose
in `design@model@at-span-candidate-rule`. Neither form had a tagged
heading. This illustrates what someone inspecting an upgrade manually
can find. Avoid promising that a tag search covers earlier conventions.

Examine the snapshot reader in `path@check@src/commands/history/tree.rs`
when implementing single-revision exploration. It reads Git objects and
configures the tree's own declaration. The pin comparison above concerns
automatic review outlines only. Leave existing history checks alone.

### How precise should a pointer be?

Distinguish following a file in an editor from finding every use of a
particular argument. The former benefits from ordinary Markdown. For
the latter a link to the containing file can still resolve after the
argument disappeared. Apply `principle@conventions-for-modelled-knowledge`
to navigation and citations. In a design README identify every area by
typed area reference in reading order. Preserve the author's directions
about what a reader will learn there. Converting the 40 existing area
links must preserve both order and coverage.

Keep resolution checks for simple local Markdown links in public
documentation. A visitor following the project README may have no
project tools installed. Check relative destinations of ordinary inline
links and images. Allow climbing to parent directories within the
repository. Leave external URLs, HTML, reference-style definitions
and validation of fragments outside this check. Explain that scope
when revising `design@check@links-are-navigation-rows`.
Within the record keep `design@model@every-path-names-its-anchor`.

Account for what a reader learns before following a reference. A named
anchor identifies whose implementation or record the writer is using.
The same relative path in two documents can resolve correctly in both
and still hide that difference from someone reading an extract.
Keep anchored path citations in knowledge records even for an ordinary
file in the same component. Name the owner on every checked citation
of component knowledge. At 569559de8 subjects moved between the
paths-and-links design documents of check and model. Both components
had a library root at the same relative path. A relative link to it
could pass a same-owner rule at both sites while silently changing
target. The move is historical, the example link hypothetical. See
[the investigation of moves](model-recovery.md). This also preserves
the ability to search the text for references naming an owner.

Give design areas a typed reference using the component and the relative
area name. In knowledge records require typed citations to identified
knowledge, including whole design areas. A group serves a meaningful
subdivision. Avoid a group that simply repeats the area title when
writing new material. Preserve existing subdivisions during mechanical
conversion.

### Which listings need to be written down?

The owner rarely follows Markdown links within the record. Adjacent
files are easy to find in an editor. Separate three jobs.

| Reader's question | Present source | What would have to survive |
| --- | --- | --- |
| Where should I start and why? | An authored map such as the methodology design README | Reading order and the reasons for opening each area |
| Which entries exist and what are they about? | Generated issue and plan indexes | Inventory from the model, with useful titles, groups and metadata |
| How can I reach a tool or guide from the project's public page? | The root README | An entry point usable before adopting the tools |

At “Limit automatic warning comparison to revisions with matching pins”
the repository tracked 25 issue indexes and one plans index outside
tests and archived material. In the 100 commits ending there, 18
differed from their parent at an open-issues index or the plans index
(count each commit once with git diff-tree, excluding tests and plan
material). This measures edits, not conflicts. The replay example in
`design@history@generated-files-regenerated-through-a-hook` does exercise a conflict at both steps
of reordering two commits writing the same issue index.

Retire mandatory generated register indexes for issues, plans and
custom registers. Offer the inventory on demand from the model.
The issues command and a partition of the plan register already show
titles. Preserve declared grouping and metadata for custom listings,
per `design@model@a-file-register-index-is-rows`. Keep generated
changelogs and extension outputs separate. An archived index in
a plan's material illustrates why a migration cannot treat every
file with that name as disposable.

Retire the required issue README and stop scaffolding a restatement of
the method in every component. At “Preserve file ownership across moves
and examine the cost of committed indexes”, 20 of the 25 issue READMEs
outside tests were three lines long. Look for actual routing knowledge
before removing one. The checker distinguishes checks from model parsing
and extension issues. Agent configuration distinguishes local guidance
from the shared methodology. Both distinctions help someone choosing
where to put a new issue, before opening any individual register.

### How will someone find an empty register?

Four issue registers held only their README and generated index at
that revision. Git will keep no directory in a fresh checkout after
both disappear. The owner previously observed that a missing destination
discourages recording the first item. Preserve a discoverable destination
even where the directory has yet to be created.

Derive an issue, plan or custom file or directory register from its
declaration and carrier. Its directory can be absent until the first
entry. Creating that directory alongside the first file moves nothing.
Splitting a single design document later would require reorganising
existing material, which is why the design register starts as a
directory. Keep the existing requirements on authored heading homes.

Show the expected destination and zero entries in exploration and
include the convention in the project map. A reference can already
resolve through the anchor table independently of the directory, per
`design@model@register-home-reference`. Distinguish an empty register
from a failed walk or a path occupied by a file. Closing the last
entry must leave the register discoverable in a fresh checkout.

| Role of the README | What happens when it is absent |
| --- | --- |
| Introduction to a file or plan register | The register works with or without an authored introduction. No placeholder is needed. |
| Introduction to one plan | A plan directory with material but no entry document still needs repair. |
| Reading map for a design register | The map carries authored reading order and remains required. |

An optional introduction does not cancel another role of the same
file. Preserve authored introductions through migration. Check both
register discovery and the later navigation checks in
`path@check@src/check/registers.rs` when removing the old requirements.

### Navigation within a delivered collection

Keep simple relative Markdown links between documents of one plan,
including its supplementary material. The plan moves and retires as
one undertaking. Readers of the history commands plan, for example,
can reach archived rationale without giving every archived document
a record identity. Keep the plan boundary and use typed references
to other plans and their identified items, per
`design@model@plan-document-path-citation-refused`.

Keep relative navigation in the handbook too. A reader following
a method to a reference or a role can open the indicated file directly.
The former skill and instruction identifiers required a reader to know
how to translate them into a location. The handbook generator controls
the delivered layout, including the placement of project additions.
Judge a link from the file in which a contributor receives it. An
additional component qualifier would tell that reader little. Keep
the distinction from an authored record that can be moved independently
of the implementation it describes.

### Recover uses hidden in old rules

Look for what someone could do because authors followed a convention,
including what an implementation, diagnostic, method or reviewer
assumed somebody else had done. Test the route end to end. Separate
the useful result from the old cost and from guarantees the convention
never actually gave.

The v0.12.0 primer on reading code's record, the agent-skills design
on project configuration and its account of how documents point at
each other describe complementary uses. See
`design@methodology@code-change-reads-its-record`. The current
investigation method mentions lookup but leaves the file-based routes
implicit. Restore them when revising investigation and consider what
reviewers should look for when examining a missing connection.

The incoming reference table in `path@model@src/records.rs` currently
reads reference spans. Markdown links are separate observations.
This is another reason to keep knowledge citations typed. Test that
a reader starting at either end can recover the relationship, including
after a move. Keep navigation out of claims about design dependencies.

For methodology sources, follow the example in
`design@methodology@instruction-rationale`. Recover historical comments
as well as register entries when examining what a passage was solving.

### Moving a project

Provide a dedicated migration operation with preview and application.
It must work before the upgraded project can pass the checker. Preserve
each existing single file as the first area and generate a README naming it by typed area reference.
Owners can reorganise subjects later without coupling that judgement to
the upgrade. Keep existing directory layouts and add missing group identities.
Check the move against actual lookups and links. Moving text unchanged
can still change the meaning of a relative path.


### Implementation order

Use the current repository as a migration trial. Keep changes on this
branch and review at the boundaries where a reader could lose knowledge.
Discuss the implementation of each step before writing its code.
Review steps 1 and 2 together, then 3 and 4 together. Review step 5
with its first substantial use in Stage II.

| Step | What to build together | What to compare |
| --- | --- | --- |
| 1. Register listings | Derive typed inventory rows from entries, including groups and metadata. Offer them on demand while committed indexes still exist. | Compare entries, titles, grouping and metadata with the old listings, including empty and custom registers. |
| 2. Register homes | Retire register index production and checks together. Allow absent empty homes and optional introductions. Update creation, lookup, staged checks and replay. | Close the last issue and reopen one in a fresh checkout. Check remaining generated files and preserve authored introductions. |
| 3. Design structure | Build the typed area, group, subject and heading representation over the current corpus. Add identities, tag diagnostics and lookup. | Compare subject identities, bodies, incoming citations and order before enforcing the new layout. |
| 4. Design migration | Preview and apply directory conversion, typed area maps and group identifiers. Run it here, then exercise the new scaffold and checker together. | Check old and new lookups in both directions. Surface missing landmarks for editorial work without inventing arguments. |
| 5. Exploration | Share model construction across working and committed sources. Select subjects by tag and show their outlines. | Compare a clean checkout with its commit, then exercise divergent trees and a missing comparison. Use the result for reviewer delivery in Stage II. |

The old listing loop in `path@model@src/index.rs` skips absent
directories. Derive the new inventory from declared instances first.
The same module excludes generated files from the walk. Retiring
generation without accounting for old files can expose a former index
to entry discovery. Test the transition on a tree that still contains
the old indexes, including a locally edited one. A generated changelog
and extension outputs still have consumers. See
`path@check@src/check/generated.rs` and
`path@check@src/commands/history/tree.rs`.

### Transition rules

- Preserve the read-only migration inventory. Extend the existing
  legacy-records window to admit subjects without internal headings
  and list those still needing editorial attention. Apply the strict
  rule when the window closes. The mechanical conversion cannot supply
  the judgement needed to name a useful landmark.
- Use Git to distinguish recoverable listings from local changes.
  The original trial compared each listing with the former renderer.
  A stale committed listing is equally recoverable. Keeping the old
  renderer solely to delete its output would couple migration to every
  change in how entries and metadata are read. Retire that renderer.
- Rename the regeneration command from index to generate. It still
  serves derived files such as the assembled changelog. Account for
  staged generation, guidance and repairs, including the project guide.
  Git's own index keeps its name.

### Step 1 — Register inventories

Try the show command with `register@plans@plan` and
`register@cargo-reader@issue`. Both used to resolve to a home and
list incoming references without showing the contents.
Compare the plan partition and the issues command. The first divides
an inventory for investigation. The second filters by kind, group and
text and adds dates across components. Neither is a general listing of
all metadata in an arbitrary declared file register.

Keep the inventory faithful to what a contributor can find on disk.
See `design@model@index-rows-from-walked-entries`. An entry in an
undeclared group still belongs in a listing. Two conflicting entries
can need two source paths even if their identities coincide. A missing
title should leave the entry identifiable. Avoid using the single
metadata value of the current record view as a substitute for all
declared columns. Compare `path@model@src/records.rs` with
`path@model@src/index.rs`.

Use one typed inventory per declared instance for the committed
renderer and the query. The show command lists the source and title
of each observed entry of a specific home, including heading entries.
Keep wildcard summaries short by counting entries per component.
See `design@query@inventory-before-validation`.

During the trial, regeneration preserved all 26 live indexes byte
for byte. A separate comparison checked the counts and the sources
and titles of 225 entries against their files, including the issue
kinds. The custom register test exercises two metadata keys, duplicate
identifiers and absent fields independently of the renderer. Step 3
still needs to expose the area map even where a document holds no
entries. See `issue@query@show-lists-no-subdocument-of-a-directory-home`.

### Step 2 — Retiring register indexes

Keep two operations distinct.

- `cargo klarch migration` lists remaining uses of legacy layouts.
  With `--staged` it reads the tree Git would commit. The selected
  manifest controls compatibility. Neither form changes files.
- `cargo klarch migration registers` previews a working tree conversion.
  Add `--apply` to perform the verified changes. A project can use this
  directly without opening a compatibility window. Reserve index.md at
  the root of each file, directory or plan register. Remove clean
  committed files there. Keep staged changes, local edits, untracked
  files and paths hidden from Git status for inspection. An archived listing inside a plan and an
  authored introduction remain the project's own files.

Keep compatibility at the checker and inventory boundary. Retire the
old command outright when generate takes over. No older writer is
needed. If enforcing the new layout across this branch's earlier
commits becomes expensive, consider reordering or squashing them near
integration. That temporary difficulty gives no reason for a permanent
exception in the checker.

#### Trial and review

All 26 live listings retired. A second preview found none. The checker
still counted 225 file entries across 55 instances. Tests exercise
a project with no issue or plan directory, closure and reopening of
its only plan, and a replay conflict in the assembled changelog.

An independent reviewer tried a declared location with a directory
register at its own path. Removing the last entry also removed the
location. The old anchor check demanded a directory Git could never
retain. Permit an absent location carrying only file or directory
registers. Keep the check for an obstructing file or missing authored
home. See `design@model@anchors-are-components-and-locations`.

The first 31 commits on this branch each fail the new history check
only on the 26 retired paths and the command in the assembled
changelog banner. Revisit their order and grouping before merge.

### Step 3 — Trial of design identities

Before adding the new kinds, the wildcard design inventory counted 618
subjects. A separate Markdown scan counted the same number of level-three
subject headings. Only seven subjects contained a level-four to level-six
heading outside fenced examples. This makes the migration window important
even for this project.

Try deriving a group identifier by lowercasing each level-two title,
replacing runs outside ASCII letters and digits with a single hyphen
and trimming hyphens at both ends. In this corpus the 89 results are
unique within each component. Seven coincide with the relative area
name without the Markdown suffix. In orchestration the group Independent
investigations yields the existing subject identifier
`design@orchestration@independent-investigations`.

Six group titles yield single words. Nine of the 40 existing area files
also have single-word stems. Consider how a tool distinguishes ordinary
words from incomplete citations before including these names in the
identifier checks in `path@check@src/check/references/ids.rs`.

#### Identity and discovery

Use separate citation kinds. An area uses `design-area@<component>@<relative-name>`
and a group uses `design-group@<component>@<slug>`. Keep subject citations
unchanged. A group belongs to the component for lookup. Moving it to
another area in that component should preserve incoming citations.

A short name can be enough to orient someone in a collection. A subject
identifier should convey the particular problem. Check explicit references
to all three kinds. Keep areas and groups out of the bare identifier
lint. Words like Dependencies and Execution occur in ordinary prose
without referring to a particular part of the design.

#### Shared names for navigation

All seven collisions in the trial are between an area and a group
inside it. Five groups are the area's only subdivision. Two are the
first of three groups in methodology. In the latter pair the name
suggests wider coverage than the group provides. For example, the
first group in investigation-and-review covers finding and keeping
knowledge from investigations. Independent scrutiny comes later.

Give areas and groups one namespace within each component. Both
orient a reader in a collection. A contributor referring to a landmark
by name in discussion should not have to specify its level to tell
two destinations apart. Subjects identify individual explanations and
keep a separate namespace. The reference kind still tells a tool which
level the author meant.

Preserve subdivisions and displayed titles during mechanical migration.
Reserve area names before assigning missing group identifiers. Give a
group a distinct identifier even when its title repeats the area's.
Changing titles can break saved heading selections. Revisit the titles
and dissolve redundant subdivisions when revising the content, when
someone can judge what a reader gains from the grouping.

#### Existing readers to reconcile

The inventory in `path@model@src/inventory.rs` keeps incomplete and
duplicate entries visible. It sorts by path and line. The record view
in `path@model@src/records.rs` takes the first definition per identity.
It can supply a subject's complete body but cannot enumerate documents
without subjects. The partition command in `path@query@src/partition.rs`
finds the containing group again from heading text. Adding an identifier
to that text without separating the title would break saved selections.

Preserve these useful distinctions when trying the new representation.
Compare a listing of everything observed with a lookup by identity on
the same incomplete register. Check reading order against the authored
map, including an area that has only an introduction.

#### Reading a register in transition

Build one typed design register following the outline above. Observation
preserves the locations and text even while someone edits the register.
For example, two subjects with the same slug are both visible. Resolution
can report an ambiguity by pointing to both without building another
copy of the hierarchy. Keep the generic register reader for other kinds.

An area takes its identity solely from its relative path without the
Markdown extension. A nested path such as `storage/transactions` names
one area. Each segment and each group identifier uses lowercase ASCII
letters and digits separated into words by hyphens. One word suffices.

Give groups a free title followed by a distinct marker, for example

```markdown
## Establishing project knowledge `group:investigation`
```

This keeps the group title useful for readers and existing selections,
while keeping subject definitions distinguishable at a glance and by
the existing scanner. Preserve subject spelling. Compare both readings
on the current tree before requiring any of the new markers.

#### Trial against the existing register

The first parallel reading matched all 618 subjects on component, slug,
site, title and complete body. Those keys reached 3,455 incoming sites
through the existing citation index in the trial. The index itself was
unchanged. The four maps gave the expected order for all 40 listed
documents. Within each document the subjects followed source order.
Only seven subjects already had internal headings. Adding meaningful
landmarks to the rest requires editorial judgement.

The model tests also cover an introduction without subjects, an unlisted
area, two definitions sharing a slug, a missing slug and nested tags.
The first-definition listing alone would have hidden two of the three
subjects in the incomplete example.

#### Readers of the new names

The existing entity table now resolves the two collection kinds.
On this tree its count grew from 904 to 944, exactly the 40 named
areas. Its bare-name lint still leaves short collection names alone.
Opening a specific design register shows the map location, every area
and the groups and subjects in order. A wildcard still gives counts.

The audit inventory independently read Markdown links, including
links to a heading within a file. Converting a map to typed references
would silently have sorted the assignments by path. Use the same
area order here and in the outline. The audit fixture now exercises
both spellings against the same assignments. Accepting a historical
link for ordering leaves the decision about permitted links to the
checker.

#### Context for a reader starting inside a group

The fourth portion of a trial dividing “Working with owners and agents”
among four readers held only the 637-byte verification subject. The area
introduction explained who retained responsibility for judging a worker's
conclusions. The register introduction qualified how much to infer from
earlier experience. A reader starting at the subject alone missed both.

Include all three levels of introductory context once per reader where
applicable. See `design@query@register-partitions` and
`design@methodology@partition-by-argument`. A dispatcher can repair a
missing identifier directly. Refuse an incomplete selection before
dispatch, even when the expected report is ordinary prose. Leave the
outline available for locating the repairs.

A separate question for later is how well the main session understands
what the investigator received. See
`issue@orchestration@visibility-of-investigator-context`.

#### Following a citation

Use the reader's entry point to choose context. See the table in
`design@knowledge@design-navigation`. A subject lookup includes
the local premises even when they are lengthy. The map stays one step
away. The trial measured a record about to undergo substantial revision,
including many groups with no introductory text. Those sizes cannot
predict the cost after migration or justify a cutoff. Revisit delivery
with examples from the rewritten register if readers have difficulty
finding the requested explanation among its premises.

### Step 4 — Converting the layout

Use `cargo klarch migration design` to preview authored changes
independently of retiring indexes. Repeat with `--apply` after inspecting
the proposed names and links. Stage the resulting directory moves
together. See `design@check@design-layout-migration` for the tradeoffs.

Treat the single file as one area named general. Reserve area names
and existing group names before giving missing identifiers to groups
in reading order. Give a conflicting name the first available numeric
suffix starting at 2. This keeps the displayed title available to
existing heading selections. The first preview found seven such
collisions and an incoming link from the journal README.

Compare subject bodies and inbound citations before and after the
mechanical conversion. Keep the subsequent editorial work separate.

#### Trial and compatibility

The trial moved 20 single files, updated 40 map rows and gave names to
89 groups. Comparing the 619 subjects before and after the move preserved
their order, titles, bodies and incoming citation sites after translating
the moved paths. The journal's public README now follows the relocated
area. A second preview proposed no edits.

The compatibility window is open here for authors to give existing
subjects meaningful internal headings as they revisit them. The first
inventory after the conversion reported 608 such subjects. Keep
mechanical conversion distinct from editorial completion. The migration
inventory and strict checker share the test for what remains.

#### Independent review of the reader and conversion

The reviewer compared the conversion diff and exercised new project
fixtures. The move here preserved subject text. The checker now
reports misplaced heading markers and interruptions to the area
hierarchy. Partitioning refuses an interrupted hierarchy because a
worker could otherwise receive another group's premises.

Apply `principle@migration-by-hand` to target projects. The converter
points out a map link with a fragment for manual repair. The upgrade
notes ask adopters to repair invalid area names and revisit links to
headings when group identifiers change. A rendered anchor can change
even within one file. We have no general check of such fragments.

Revisit the breadth of the compatibility window while old subjects
gain headings. It also tolerates discontinued records. Inspect mechanical
group names before relying on them in new citations, especially those
derived from numbered headings.

#### An area mentioned before navigation

In a strict two-area fixture, put a bullet asking readers to consult
Network between two premises in the register opening. List Storage
then Network after a level-two heading. The register lookup omitted
the bullet and the following premise and returned Network first.
Removing Network's navigation row still passed the checker. The
partition with bodies also dropped the premise and returned Network
first. The trial used the same typed references on both lines.

After applying `design@knowledge@design-navigation`, the
strict checker reported the missing row despite the earlier mention.
Restoring the row cleared the finding. Lookup and partition both
preserved all three bullets and listed Storage first.

## What must survive when work proceeds by iteration?

Q860. Identifying what a future contributor should understand belongs
in design. Investigation can uncover costly knowledge even when nobody
asks for a change. Keep an independently readable account of how to
write and maintain records. Decide where shared passages help once we
know what each reader needs. See [authoring](authoring.md).

### Two ways a plan can support the work

| Situation | How to use the plan | What makes scrutiny timely |
| --- | --- | --- |
| The next choice depends on what we learn by trying the present one | Keep a working document in the plans home. Take notes freely during discussion. Distinguish open questions, trials and settled conclusions. Update durable knowledge as it emerges. | Review the result and record frequently. Occasionally compare the discussion with both the plan and work in progress while omissions can still influence the next choice. |
| The design can be settled before implementation and agents will carry it out without the owner present | Finish a plan that another contributor can act on independently. Explain the choices, reasons and what to do when a premise fails. | Review the plan thoroughly before handing it over. Implementation and its record still need scrutiny. |

Neither arrangement is compulsory. This branch is an example of the
first. Trying a game mechanic can change the owner's view of the
desired behaviour. Exploring project foundations can reopen a goal.
Repairing one design subject can expose a problem in the classification
of several others. Insisting on individually mergeable steps decided in
advance can force a commitment before the decisive observation exists.

Try investigation and design with the foundations reference for work
on project foundations. Consider iteration for audits and repairs too.
When recovering planning, distinguish how work proceeds from what a
reader can trust in the document at any given time.

### Before retirement

A working document can be incomplete or mistaken along the way.
Correct it before retirement so a later reader can recover what was
settled by the end, including what was abandoned or left open. It
need not mirror the implementation. Check the maintained account
against what actually holds. Preserve useful supplementary material,
including selected discussion transcripts. Tool calls can be omitted
when the purpose is to archive the discussion. A reviewer checking
what happened may still need the underlying evidence.

Remember work with no plan. The present recording chapter places
comparison with the built result amid advice on maintaining links.
Find an occasion to prompt that comparison during the work that
actually concludes the change.

## From noticing a discovery to maintaining the account

Q864 through Q868. We tried separate teaching with a shared case
of a failed import. Investigation asks how to tell whether this run
left partial results. Design asks what a contributor changing cleanup
needs to understand. The explanation is different at each point.
For now, readers use the two chapters together without a shared
fragment. Keep the example coherent when revisiting either chapter.

The six contributions help a writer find what a future reader could
gain. We have no useful mechanical selection by those contributions.
See `design@knowledge@preserving-understanding` for the different uses of
working documents, maintained accounts and historical material. Read
the investigation and recording tables together. One helps a reader
choose where to search, the other helps a writer choose where to leave
what they learned.

### Still to decide for record maintenance

- How should a writer organise a subject around the problem, including
  where in the subject a reader can find the rationale and qualifications?
- How much help should someone writing an issue, a source comment or a
  plan need from the same reference? Which examples of syntax will let
  them write a correct record without inspecting the implementation?
- Who takes responsibility for reconciling proposals with results and
  preserving a useful history when a piece of work ends without a plan?

Keep the current delivery until those responsibilities have a home.
The chapter is still a method read before changes. Revisit the links
and catalogue together when the maintenance reference replaces it.

## Exposition trials for discussion

Q869 through Q871 agreed to examine three real cases before settling
how to teach exposition. These are working examples. The maintained
accounts in the components remain in place.

### When a failed checkout leaves work behind

A request for a slot can fail because the checkout hook failed.
A second attempt may then report that the directory already exists.
A maintainer who only sees the second message might repair the retry
and still let an incomplete checkout reach a worker.

The distinction that changes the response is what the failed operation
left behind. Git can register the worktree before running the hook.
Once that happens the pool must account for the checkout and preserve
the first diagnostic. A newly created checkout has never been released
by a lease holder. The permission to reclaim a released slot cannot
settle whether it is safe to remove a checkout the hook may have changed.

Compare 1a88eac7c (removal after creation) with 1e0271968 (protect
unexpected changes), `design@worktree-pool@take-resets-slot` and
the rollback in `path@worktree-pool@src/unrecorded.rs`. The current
procedure checks for hidden entries and unexpected HEAD before asking
Git for ordinary removal. The explanation above leaves the exact checks
to the implementation account. What should the next designer recognise
if the slot mechanism itself changes?

### When the report no longer has a relation field

The issue opened at 2295bd4d1 reports that 13 of 45 searchers across
three searches supplied at least one inadmissible relation. A report
could require another exchange or interpretation of the searcher's
intention. The permitted vocabulary differed by entry kind. The report
form gave no local cue. This is a plausible contributor to the errors.
The count alone cannot identify what each searcher misunderstood.

The subject named skeleton-names-the-admitted-verdicts in Query at
the parent of 5f883f650 explains the response. Print the choices on
each line. That commit retired the worksheet. The investigator role
now asks for an explanation with evidence and scope. No relation field
remains to constrain. Keep the case available when considering structured
answers. Recovering a risk of losing context across many repeated
judgements need not restore the worksheet or its repairs.

### Which tree is about to be committed?

A working tree can pass while a partial commit would fail. In a hook,
even the ordinary index can describe the wrong tree. The measurements
reported at 9be9bdb00 for Git 2.53.0 identify a temporary index for
some commit forms. The hook needs that index. Meanwhile a repository
selected by the caller's environment can lead the check outside the
project. This explains why the invocation layer treats the two kinds
of variables differently. A worktree operation unrelated to that commit
has a different reason to refuse an alternate index.

Compare `design@check@staged-tree-source`,
`design@git@repository-variables-dropped` and
`design@git@index-file-variable-kept`. The commit message reports an
owner ruling to support the hook and gives the session's interpretation
of it. That is a lead for
`issue@check@no-head-argues-that-the-checker-runs-from-a-pre-commit-hook`.
It leaves open why hook support itself matters beyond checking staged
content. Explain the common question without manufacturing that reason
or merging every local consequence into a single entry.

### What the exposition examples teach

Q872 through Q876. The recording chapter now separates the material
that might help a reader from the choice of where to begin. See
`design@methodology@explaining-design`. The two Git cases give
contributors a familiar operation to reason about. A hypothetical
comparison of experimental runs shows how to start with a desired
capability and explain two choices through different uses. The Git passages are
excerpts. The experiment example shows the Markdown too. In a temporary
index we placed that subject in the project knowledge area. With legacy
records off it added no findings. Removing its internal heading added
one finding. Keep a complete example when teaching register syntax.

The Git examples were checked in a temporary repository under Git
2.53.0. With one tracked file changed but unstaged, a pre-commit hook
of `git commit -a` read the new content with `git show :tracked`
and the old content when it dropped GIT_INDEX_FILE. HEAD then held
the new content. In the same repository a post-checkout hook exiting
with status 1 left a detached addition listed by `git worktree list`.
A second add at that path reported that it already existed. These
observations cover Git's behaviour in those trials. The pool's policy
comes from the project record and implementation.

Revisit `design@knowledge@experience-into-guidance` when recovering
other methods. A discarded reporting requirement can take the specific
mistake with it while leaving a useful observation about how readers
apply instructions. Preserve enough context to question the inference.

### Trying subject boundaries against real readers

After Q877 and Q878. The cases below test a proposal. They leave the
registers in place. We already call a subject an independently useful
explanation. What does independence mean when a reader can enter through
a citation?

Try to write the sentence in which a contributor would send someone
to the proposed subject. Read the result as they would receive it.
A direct lookup supplies area and group introductions and a route to
the map. It omits neighbouring subjects. What can this reader now
decide, explain or challenge? Which missing qualification might lead
them to the wrong conclusion? Then try the combined account. What
would a second reader have to work through to get their answer?

| Reader's need | Possible treatment |
| --- | --- |
| Find one case while judging a rule with its limits | A descriptive heading within the explanation |
| Approach several questions with the same starting knowledge | An area or group introduction and separately addressable subjects |
| Understand why the pieces must work together | Explain the interaction where the reader needs it. Give it its own subject if people need to consult that reasoning in its own right. |

#### What keeps a commit reachable after cleanup?

At e9be11990 the definition of a holder came out of the account of
when cleanup drops a backup. At f0b9e729c a review split the definition
again because three choices defeated different alternatives. The
commit message identifies one caller that still needed the whole set.
The earlier rejection of splitting by independent reversal at v0.12.0
had already identified the danger of separating a rule and its exception.

Consider a detached worktree. Counting only ordinary refs misses a
commit its HEAD keeps alive. Counting every HEAD can admit a prunable
worktree or a symbolic chain ending at the very backup being removed.
Today `design@history@a-holder-reaches-the-commits-through-no-backup-ref`
and `design@history@a-worktree-head-holds-a-backup-ref-s-commits`
send readers to each other. A reflog can expire. Two backups cannot
vouch for one another when both may disappear in one run.

Try keeping the cleanup policy and the meaning of a holder separately
addressable. Within the latter, give each case its own heading and
keep the evidence for each. The old review identified different
arguments worth examining. Examining each separately during design
does not settle how many explanations to deliver.

#### How should a new Git operation treat its environment?

The example above teaches several choices together. Someone protecting
repository selection from the caller's environment can use
`design@git@repository-variables-dropped` across operations. Someone
deciding whether an operation can run with an alternate index needs
both sides of `design@git@index-file-variable-kept`. A hook may need
that exact index. An unrelated worktree operation could affect the
wrong commit. Try two subjects with a common introduction. Keep the
separate question of where history commands enforce refusal with
history, as in 61631efe7. The teaching example can cross all these
boundaries.

#### What do callers mean by navigation?

In `design@knowledge@design-navigation` the query callers need to know
which premises accompany a selection. The model callers need to know
which landmarks have identities and why area and group names share
a namespace. Try separate subjects for context on entry and stable
addresses. Test the map ordering rules with the first question before
giving them a third address. A distinct implementation site alone
would make a poor reason to split. Existing citations give us examples
of readers. A new subject can have a recognisable use before anyone
has cited it.

### Which changes should reach both explanations?

Q879 through Q882. Adopt the four concepts and the imagined citation
exercise in recording. Separate the scrutiny of each choice from the
organisation of its explanation. Revisit this when designing reviews.
The owner recalls discussion threads turning into individual decisions
which reviews then asked to split. Other problems also contributed.

The earlier discussion around Q35 traced 3d1080101, 4eb69e1f1 and
345057b43. The goal tried to reduce both the cost of reading material
where unnecessary and the danger of separately maintained copies.
An exception for instructions enabled timely delivery to people who
might enter through different activities. The distinction between
authorship and delivery applies more broadly.

| | Delivered once to a reader | Delivered repeatedly |
| --- | --- | --- |
| One maintained source | Consult the original | Assemble a shared instruction at several points of use |
| Several maintained texts | Each audience gets its own account | Several overlapping explanations reach one reader |

Selection, teaching, applying a rule and reaching a reader at the
right moment can each justify another presentation. A paraphrase
that readers must always verify against the original can cost them
both readings without helping them do either. At Q255 we recognised
that the local consequence can itself be valuable knowledge.

The historical inventory at eee5176f reported nine inconsistencies
across about ten texts. One writer was asked for a measurement while
the reviewer expected the reproducing command too. See “Partial
explanations and shared wording” in
`path@methodology@docs/grounding/workflow-experience.md`. The issue on
reversal repairs before 1c50685b4 counted ten lines reporting missed
repairs in an intake of 79 retrospective files. These are historical
examples of drift, with no estimate of its frequency today.

Q666 distinguished exposing a dependency from creating one. A reviewer
needs to save a reproducer before a disposable checkout is released.
A change of disposal policy already warrants revisiting that advice.
Adding the exact pool layout could make a relocation silently invalidate
otherwise sound advice. Even a checked quotation can miss a newly added
exception outside the quoted passage.

Open after Q880. Suppose two subjects both use the observation that
reflog entries can expire. Changing how one operation preserves commits
can remove its need for that observation while leaving the other
argument intact. Correcting a mistake about expiry could affect both.
Try changing the solution and correcting the premise separately.
Where the observation needs a maintained account, both explanations
can point there. Making either application the authority for the other
merely because it was written first risks losing the observation when
that application disappears.

Try the same distinction with introductions. A convention for reading
an entire collection belongs at the entrance. A disputed explanation
people need to find and challenge independently may warrant its own
subject even if the introduction still supplies the conclusion.

### Preserve reliable explanations at each point of use

Q883 through Q886 settled the questions above. Use
`design@knowledge@shared-premises` for the two changes to try and
`design@methodology@partition-by-argument` for why the handbook
teaches them. Keep introductions useful to readers entering the
collection. Decide whether an investigation deserves a separate
account by what future readers would gain even at a single use.

The local principle now uses `principle@reliable-explanations` because
its earlier identifier suggested a single home in every case.
Compare the delivered recording guidance with the author and reviewer
routes before retiring it. The same evolving standard can matter to
both readers even when different examples help each apply it. Carry
the shared evidence case into
`issue@knowledge-architect@which-relations-should-guide-knowledge-selection`.

Three independent reviews compared the delivered chapter with adopter
needs, earlier guidance and the durable rationale. The cleanup example
needed a clear distinction between hypothetical independent policies
and the actual dependency in our history register. The introductory
table still suggested moving any repeated fact into a group opening.
Align it with the collection's readership. Explain what makes even a
cheap fact worth connecting, and keep maintenance locality as a clue
to a useful boundary. A change to an exception can leave its rule
intact while readers still need to see the two together.

The partition inventory called the enclosing group a subject. Use
“under” for the enclosing heading across registers. Teach the levels
and the two ways of entering partway through a design before asking
an adopter to try them. Revisit terminology at session entry when
restoring the introduction to the handbook.

### What can someone discover from either end of a citation?

Q887 and Q888. Include implementation, tests and instructions in the
investigation. Keep additional relationship kinds for later. These
are trial cases and proposals for discussion.

At v0.12.0 the agent-skills account “a-reference-claims-a-revisit”
treated every citation as a claim of dependency. The useful promise
was that an editor could find affected sites without keeping a manual
inventory at the target. It also dismissed a link as decoration if a
change at the target would leave the source unaffected. That loses
navigation, comparisons and ways to find examples. A dependence can
also exist without any citation. See `design@knowledge@direct-reliance`
and `principle@purpose-of-structure-and-citations`.

#### Try the route in the earlier checkout

Use the commit “Distinguish shared evidence from dependence on another solution”.

| Starting question | Try | What remains to judge |
| --- | --- | --- |
| Why does a register home require a different reference? | At `path@model@src/resolver.rs` follow `design@model@path-to-a-home-is-reported`. Its incoming references include a test in `path@check@src/check/references/tests/registers.rs`. | Does the distinction still matter? Which cases would that test protect? |
| Which old limitation could explain this caller's behaviour? | Follow `issue@git@rev-parse-answers-none-for-every-git-failure` from `path@git@src/snapshot.rs`. Inspect its incoming references with show. | They include the definition and the snapshot caller. The issue body and a search for calls also reach the first-parent lookup in `path@check@src/commands/history.rs`. No incoming citation from that caller appears. |
| Why teach combining methods here? | Follow the source comment above the section in `path@methodology@src/handbook/bundle/author.md` to `design@knowledge@methods-together`. Check the reverse lookup and compare the generated method. | The maintainer can recover the design in either direction. The person applying the method receives the explanation and examples without the maintenance comment. |
| Did the scanner see a comment that looks like a citation? | Compare `design@testing@binary-tests-in-testing` with the opening of worktree.rs under the testing component's tests. | The exclusion for fixture material also covers that comment. See the scan boundary in [the earlier investigation](model-recovery.md). |

The first case also distinguishes two directions often confused in
practice. Asking about the file itself finds issues naming the resolver.
Asking about the subject it cites reaches the test across components.
Neither result includes all the knowledge the other provides.

#### What should happen when the reason changes?

At 63b674506 the scanner gained limited support for parentheses.
The repair suggestion still used angle brackets. The comment that
had pointed to the closed issue now explained the remaining cases
and pointed to the scanner. Closing an issue can call for a new
explanation even when the code stays exactly as it was.

Try removing a proposed citation. Would a contributor lose a useful
route from this site, or would someone starting at the target be less
likely to discover a consequential application? Try the local text
without following the pointer too. A caller still needs the contract,
and a reader of a generated method still needs the guidance. Where a
future editor could mistake a condition for an incidental detail,
explain what it protects near the site. Keep a route to the wider
reasoning where it would help someone challenge or replace the solution.
For a new command or method there may be no local site yet. Retain the
wider search starting at design maps and comparable cases.

### Teach the connection at the point of use

Q889 through Q893. See `design@knowledge@citation-purpose`. Recording
gives six overlapping purposes and asks what either reader would lose.
Investigation starts with the line, the record or the file. Implementation
shows where a test can expose a consequential application. Authoring
gives particular weight to leaving the purpose of wording near it.

The primer at v0.12.0 asked for every entry cited in comments and every
entry citing the file before proposing a change. The recording guidance
at 0f0fe26db still asked for citations wherever a change requires a
revisit. Keep both ways in. A useful lead alone earns a citation, and
the existence of the pointer alone cannot make reading every related
entry worthwhile. A contributor designing a new operation may have no
existing site to start from.

The owner raised a tempting response to how easily a consequential
qualification can disappear. A test pinning the wording adds friction
to a justified edit while permitting the words to remain in a place
the intended reader never sees. See `design@methodology@instruction-rationale`.
Retain tests of what the generator does with sample text.

The checker treated invented references in a fenced example as real
targets in our sources. Use placeholders in the lesson. Substituting
the real recognition subject in the example comment outside the fence
in a temporary Markdown file under the local handbook sources made
that line discoverable with show. The generated example keeps the
comment visible inside its fence. The new actual maintenance comments
in investigation, implementation and recording appear together in
the incoming references of `design@methodology@code-change-reads-its-record`.

Review recovered the issue-to-design direction, the cost of dangling
pointers that carry no useful connection and the importance of naming
the built-in scan boundary. At the commit
“Trace citations in both directions through code, tests and instructions”,
a literal search could find
the checkout design in Cargo configuration where show could not.
Mention other files and uncited callers when teaching reverse lookup.
An issue can make a discrepancy visible from the promise it strains.

The first wording example invited a test for the right words in the
right file. Try adding a contradictory exception while preserving the
sentence in place. The owner emphasised how little protection a test
offers when changing the expected text is so easy. The exception is
an illustration of a separate limit on what such a test establishes.

## Reports from this work

Early comparisons covered [what earned a record](material/recording/early-selection.md),
[splitting and grouping](material/recording/early-boundaries.md) and [closing issues and transferring knowledge](material/recording/early-closure.md).
The later reports challenge successive drafts from different perspectives.

| Question | Earlier practice | Reader experience | Record review |
| --- | --- | --- | --- |
| What should survive? | [Discovery](material/recording/discovery-history.md) | [Newcomer](material/recording/discovery-reader.md) | [Preservation](material/recording/discovery-record.md) |
| How should we explain it? | [Exposition](material/recording/exposition-history.md) | [Reading the method](material/recording/exposition-reader.md) | [Reasons](material/recording/exposition-record.md) |
| What belongs together? | [Boundaries](material/recording/exposition-boundary-history.md) | [Shared premises](material/recording/exposition-boundary-cold.md) | [Reasons](material/recording/exposition-boundary-record.md) |
| What should a citation convey? | [Routes](material/recording/exposition-routes-history.md) | [Following citations](material/recording/exposition-routes-cold.md) | [Reasons](material/recording/exposition-routes-record.md) |
