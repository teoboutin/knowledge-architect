# Independent scrutiny

## Select independent perspectives for the risk `subject:review-axes`

Earlier review axes grew one failure at a time. Choose complementary
questions before deciding how many readers to involve. Check both
whether the work respects the knowledge it used and what material it
missed. A cold reading asks whether someone can act from the plan.
Comparison with discussion asks whether the plan conveys what was
settled. Supplying the answers to the cold reader defeats the first
question. Treat independence as a condition of the assignment since
the same checkout can make history accessible.

A plan can be actionable and faithful to a discussion in which
everyone overlooked the same operating assumption. Ask a reader to
compare the proposal with the standing record as well. This can fit
an existing assignment while preserving the cold reader’s independence
from the discussion. Conversely, an issue alone can embody a design
choice. Examples grouped by the size of the result can hide the need
to examine the exchange that produced it.

Let reviewers explore files, history and evidence directly. When each
lookup went through main, one reviewer exhausted its attempts asking
for evidence. Another received only the combined patch and could not
verify attribution across commits. A passing test today cannot establish
that an earlier run happened. Give access to the relevant evidence and
state any limits on what can be checked. Routine gates belong with
the implementer. Reviewers choose focused experiments. An expensive
workspace run or paid delegation needs justification and authority.

### When can scrutiny still change the direction?

The owner observed that prescribing review at integration encouraged
treating it as the only occasion for scrutiny. Wanting earlier feedback
then encouraged separately mergeable slices, sometimes with little
justification for their order. This experience suggests a risk when
teaching other projects how to plan. It does not establish how often
it occurs elsewhere.

If review waits until integration, a poor premise may already have
shaped the whole implementation. Point to review during design so
a contributor without a plan can recognise the opportunity.
A reviewer can already challenge the model of the
data while the first caller is taking shape.

Teach dispatchers to identify a consequential choice, the evidence
a reader would need to challenge it and when the answer could still
change the work. Leave timing to the circumstances. An early reading
can examine a premise without assessing the resulting implementation.
The root introduction offers early scrutiny outside the essential
responsibilities. Making it a duty at each consequential choice could
turn an iterative discussion into a succession of mandatory dispatches.
Before integration, require independent coverage of the actual result
and interactions that no intermediate reader could see. Earlier work
can supply that coverage without an extra round at integration.

### How can a reviewer get beyond initial agreement?

An author and a reviewer can share a blind spot even if they work
separately. Repeating the author's checks gives them a particularly
good chance of doing so. Ask how the most convincing evidence of
success could coexist with a consequential failure. This gives
reviewers a way to start even when the change looks right.

For example, the links from a plan can all resolve to the right
reports while a contributor cannot tell which findings apply to the
current proposal. Reconstructing every verdict could fix the ambiguity
at the cost of making people reluctant to save any reports.

Teach three directions in the shared reviewer brief. Inward scrutiny
tests what was promised. Outward scrutiny looks for missed consequences.
Challenging the grounds asks whether the expectation itself serves
the intended use. Keep the third distinct so a reviewer can question
a costly rule while still assessing conformance to it.

A plausible failure can disappear on following it to the caller.
Have reviewers investigate their own findings before presenting them
as defects. Preserve important doubts they could not resolve. Ask
what meaningful challenges the work withstood so the caller can
distinguish initial agreement from examined confidence. An inventory
of every attempted check would give little insight into their value.

### What warrants a specialised reviewer?

Different questions can lead capable readers to repeat the same
investigation. Teach each role how to expose a consequential shortcoming
that its reader might otherwise overlook. Give authors and reviewers the
same standards. Keep common review responsibilities in the shared brief.

Offer examples as choices. Requiring an attempt from every row can
make reviewers seek attacks that fill the report even after they have
ceased to shed light on a consequential risk.

| Perspective | What can look convincing | What a specialist can try |
| --- | --- | --- |
| Correctness | Tests cover the documented path. | Find another writer, earlier refusal or adjacent fault. Check wider coverage before attributing a gap to the suite. |
| Knowledge | Every edited statement is accurate. | Make the next decision from an untouched consumer of a changed premise. Recover the need behind a surprising removal. |
| Instructions | The source states the right responsibility. | Reconstruct the actual delivery. Try the next choice with only the information available at that point. |
| Fitness | The proposal handles every use the author named. | Walk a real use and seek an omitted commitment independently of the author's selection. |
| Architecture | A split makes each unit easier to describe. | Trace a shared invariant across the proposed boundary and ask what a maintainer must now understand together. |
| Specification | Implementation and project interpretation agree. | Derive the permitted outcomes directly from the applicable source first. |

A second path can defeat both a code claim and its tests. Keep these
techniques together in correctness review. A knowledge reviewer can
also discover a false code claim while pursuing a different question.
Neither needs to drop a consequential lead because the other could
pursue it.

Ask the knowledge reviewer explicitly to examine how the record uses
the model. A reader who follows every reference by hand can recover
the whole argument while missing what an ordinary lookup leaves out.
In the first grounding migration, the Transcript argument for reading
local Codex events cited the comparison. A reader opening the argument
could miss that it concerned one installation. Declaring reliance makes
that qualification visible. See `design@query@register-partitions`
for how the lookup and a worker assignment deliver it.

A contributor may combine several kinds of review in one assignment.
Point general readers judging a record change to the same guidance.
This keeps the standard available without requiring an extra reviewer.

The same comparison illustrates `design@knowledge@grounding-subjects`.
Declaring reliance there would make a change in one installation look
like grounds to reconsider why we give evidence an address. Review
both omissions and overstatement against what the recording method
teaches. The earlier decision reviewer explicitly examined placement
and splits. Requiring a finding for every unused feature could recreate
the disputes over divisions described in `design@knowledge@design-subjects`.
Judge what a reader could miss or infer incorrectly.

Fitness needs both the intended use and the existing record. A proposal
can overlook a constraint missing from its own brief. Treating every
departure as a defect would give precedent authority even when its
premises no longer hold. Recover the problem behind the old choice
and compare how each solution serves it. Leave changes to goals to
the owner.

Architectural advice is easy to justify with hypothetical requirements.
Ground a change experiment in actual variation, project direction or
history. Look for both needless coupling and the cost of scattering one
responsibility. A better direction may warrant an opportunity issue even
when undertaking it now would disrupt unrelated work.

Choosing a technique and assigning another person are separate
decisions. Split the work when one reader needs information the other
must initially lack, the scope would overwhelm one reader, a second
route can challenge a shared assumption or specialist expertise matters.

Aim for constructive findings. Identifying a conflict the owner needs
to resolve can change a decision even when the reviewer cannot propose
a remedy. Requiring a solution could suppress the finding or invite
premature design. Conversely, observing an unused suggestion gives the
caller little to act on without showing its consequence. Participation
or verification can itself be promised. Its absence can matter even
when the product works.

### When is an independent derivation worth its cost?

An explanation can make the chosen result seem inevitable. A reviewer
who has seen the implementation may interpret an ambiguous rule through
it. A reviewer who starts with the rule can establish what it requires
and what it leaves open. A different answer can reveal either a defect
or legitimate discretion.

Use that ordering beyond specifications when seeing an answer could
hide a consequential difference. Bound the effort by identifying the
smallest useful comparison. Recovering what an old mechanism protected
may expose a loss without independently designing its replacement.
The dispatcher can preserve this opportunity by describing the problem
without giving away the solution. Readers can also choose this technique
within their assignment while the opportunity remains.
A reader who already knows the answer
can still test it, but cannot demonstrate unaided discovery.

A project can claim conformance to a standard or fidelity to a
scientific algorithm. Establish the claimed relationship first so
the reader knows which part of the source applies. Derive expectations
before reading the project's detailed interpretation, then account for
authorised departures. This comparison can expose a mistranslation.
It cannot establish the mathematical soundness of the source itself.
That question calls for relevant expertise and a separate assessment
which a project can teach in its own reviewer role.

## What should an independent reviewer know at the start? `subject:independent-judgement`

If a reviewer is left to invent the criteria for success, a disagreement
can reflect two different assignments. Giving them the author's reasons
for believing the result meets those criteria can instead conceal a gap.
The reviewer may supply a missing inference from that explanation before
they have tried to use the result.

| Material | How it affects the initial judgement |
| --- | --- |
| The intended use, applicable requirements and standards of judgement | Share them so both parties can identify the same failure. |
| The result as delivered, including explanations its readers receive | Examine it intact. Removing a useful explanation creates an artificial failure. |
| The author's separate defence of the solution | Let the reviewer judge the result first. Compare reasons afterwards and follow disagreements into the evidence. |

### Why keep access to evidence that could influence a reader?

For a cold reader, the discussion can reveal the premise that the
document failed to communicate. For a transcript reader, that same
discussion is the primary evidence. Give each role its starting
question before the shared invitation to pursue leads. Teach readers
to form an expectation independently before comparing interpretations.

Keeping access lets readers resolve apparent discrepancies. Disabling
a journal helper would still leave explanations in plans, commits or
other reports. A caller could wrongly assume that a restriction had
guaranteed a fresh reading. If exposure matters, have the reviewer
explain the limit. A fresh reader can still be commissioned for the
question that depends on first impressions.

Let a reader use the project as the intended audience would. Finding
a standard through a named reference can be ordinary work. Having to
recover a decision from unrelated records can reveal a problem even
when a skilled reviewer succeeds.

### Who can tell that a useful reference was overlooked?

A transcript can establish that a contributor promised to consult
a source. It cannot by itself show whether a different test oracle
would expose a common error. Ask each reviewer to consider references
in the area they judge. They can challenge the calculation even if
the author read the reference. Conversely, an author can independently
reach an equally sound approach. Ask what the technique would change
and judge compliance separately where consultation was required.

### What if the contribution changes its own standard?

A proposed method can relax verification and appear to justify skipping
the very check that would reveal its weakness. Conversely, insisting
on every old condition could prevent an authorised change of purpose.
Compare editions, recover the need the old rule addressed and establish
the authority for changing it. Give reviewers this direction themselves.
Advice to the dispatcher alone may never reach the reader.

Keep the common guidance in the published roles. A contributor can
inspect a complete role without reconstructing the dispatcher's reading.
This repeats text in the handbook and can direct several readers towards
the same example. Tailor the technique if readers start missing the
questions their specialist openings were meant to uncover.

### What can a reviewer miss while checking correct statements?

A reviewer questioned whether giving authors and reviewers the same
basis for judgement would compromise independence. The review did not
catch that the direction to supply the criteria was buried in a paragraph
about handling a conflict. The owner found that problem when trying to
understand what the method asked a reader to do.

Try following the passage from the recipient's starting point. Identify
where they would first need an instruction and what knowledge would let
them act. See `design@methodology@authoring-occasion` for reaching the
same criteria from authoring and review. A reviewer can locate a missing
premise this way without making a claim about how often agents will
overlook it.

### Why ship a role for reviewing instructions?

A transcript can establish what an owner was told. It cannot show by
itself what a fresh contributor could do with the resulting instructions.
Even a faithful implementation of the agreed text can leave its reader
unable to act. For instance, a relative link can work in a published
role while the same text delivered in a prompt lacks the file location.

A local role would serve this project's frequent work on instructions.
Other projects may extend the handbook only occasionally. Those readers
have even less opportunity to learn from repeated experience and can
use a published role without having to author their own. Give the
techniques to the reader trying the delivered instructions. Leaving
them only with the dispatcher makes their use depend on how much the
dispatcher repeats to each reviewer. Keep assignment preparation in
the review method and point direct readers to the role.

Inspect the result of following the advice faithfully. A test of
whether each sentence changes an action can remove the explanation
of why a reviewer is there. This happened when applying the need test.
Commit 6f6916936 explains why a new agent-text reviewer omitted that
opening. Commit 1fb77ccdc removed it from seven existing reviewer
sources. The edits establish the loss of context. How often it affected
reviewers remains unknown. See `design@knowledge@value-of-guidance`
for the pressure this test puts on authors.

A request to justify every choice can
reward supplying an unexamined reason. A reader can establish a
contradiction from the delivered text, or demonstrate a plausible
harmful reading. Claims that agents actually misread it, how often
or why require observations and consideration of other causes.

### What if two readers would act differently?

A contributor can fulfil a responsibility using a technique the
reviewer would never choose. If both agree on what the work owes its
readers, the reviewer can challenge the result by showing what the
chosen technique missed. A preference for another technique alone
cannot establish a defect.

A different problem arises when one reader believes the technique
itself is required and another believes it optional. They might even
choose the same technique today. When a later contributor chooses
another one, a reviewer could reject sound work or accept a real
omission. Settling the question privately for one session leaves the
next pair of readers with the same problem.

The absence of a prohibition elsewhere is weak evidence that the author
intended discretion. In the first workflow audit, four of six findings
that such a criterion would have set aside had an intended reading
recorded only in a temporary plan. See the pass 5 account in
`grounding@methodology@audit-findings`. This is a
reason to look for lost intent before dismissing a disagreement. The
counts cannot tell us whether prescribing a single action would have
improved the work. See `design@knowledge@value-of-guidance` for the
combined pressures on authors.

### What warrants asking for a repair?

A reviewer can construct a second reading even when no contributor
has voiced one. An instruction can say “any design work” and then
list occasions. Try a design choice that arises during a repair outside
that list. The reader who took it as exhaustive may see no reason
to consult the standard. Reviewers who made the same inference can
miss the omission. Establish the intended scope before declaring the
work deficient.

Compare what the readers believe would be permitted in the same
circumstances. Then ask what would change if a contributor took
another course. Two readers can both ask an expert today but disagree
over whether any other qualified reader would be acceptable tomorrow.

| Source of the difference | What would warrant action |
| --- | --- |
| Ambiguous responsibility | The readings change who owes what, when or under which conditions. Clarify that boundary. |
| Legitimate discretion | The choice may still produce a poor result. Identify the consequence before challenging the choice. |
| Difference of judgement | Readers apply the same standard but weigh the evidence differently. Investigate the disputed premise or consequence. |
| Missing design decision | Establish whether the question was settled elsewhere. If it remains open and matters, take it to whoever can decide. |

These explanations can coexist. For example, an author can explicitly
leave the choice of technique open yet omit the knowledge needed to
judge a risk. Ask how the reading could affect a responsibility or
the quality of the decision before recommending a wording change.
A reader can show that risk before a mistake occurs.

An actual contradiction leaves the reader no permitted course. Establish
that both requirements apply together and check for a governing priority.
Removing a constraint that serves no purpose may restore a choice
without adding another rule. See `design@knowledge@precision-and-discretion`
for the distinction between helping someone choose and choosing for them.

## Check the account the owner received `subject:check-the-account-the-owner-received`

Start from what the owner saw. Compare it with the work, including
what happened to findings and decisions. Look for invented facts,
overstated approval, consequential actions left unexplained and useful
knowledge lost. Quoting an approval verbatim can still attribute the
agent's reasoning to the owner.

### When only the conversation can reveal a discrepancy

A technically coherent account can omit the condition under which
the owner accepted a choice. Even if the record is the whole result,
someone independent needs to compare it with the design discussion.
A clarification that locates evidence may settle no design question.
Base the obligation on what the exchange decided or explored together,
regardless of the number of messages or files changed.

For long work inspect bounded parts while the discussion and evidence
remain available. Reconcile later changes and unresolved gaps before
integration. One reader asked to reconstruct a long refactor at the
end can miss an entire subject. Requiring a report on every clause
merely makes main perform the comparison again.

## What scrutiny does the work still need? `subject:review-repair-appended-or-folded`

### A repair can invalidate confidence or leave it intact

In the first goals slice, retrospective observation W2 of 2026-11-11
attributed all eight record defects found on another pass to repairs
exempt from scrutiny. In the sample recorded in the fewer-review-rounds
milestone (README at b10326fb5^), 99 of 129 follow-up findings on
decision records concerned text written in the preceding repair.
The same study found seven disputes over how to apply the rule about
one decision per entry. Those counts describe work under that standard.
They cannot tell us how often repairs in general introduce defects,
or whether another pass under the same standard would improve the work.

A blanket exemption misses risks introduced by a repair. Automatically
repeating review can perpetuate a dispute over an ill-suited standard.
Both approaches let the occasion decide the depth of scrutiny.
Teach the same judgement throughout the work. Look at what matters,
what readers examined, what changed and which questions remain open.
Follow the effect of changes on earlier conclusions. A new paragraph
can reverse a premise used throughout a project. A spelling correction
can leave every earlier judgement intact.

### How to recognise enough examination

Asking an author to anticipate what another reader would discover
can make confidence in a flawed design a reason to skip scrutiny.
Instead, examine how readers challenged the result, including where
they looked beyond the author's account. Check what became of the
findings, including any pattern that suggests a wider problem, and
whether independent examination still covers the consequential parts
of the result together.

A list of completed assignments cannot establish that the readers
examined the right things. Requiring authors to reconstruct every
conclusion in a coverage report would add a second account to keep
current. Use the discussion, actual work and reports already available.
Saving a substantive report for later use serves a separate purpose.
A pointer to existing evidence can help a later session judge what
remains covered without duplicating that evidence.

Choose the next action by the question. The original reviewer may
understand a subtle failure best. A fresh reader can challenge a
premise that reviewer shares with the author. A contributor can verify
a straightforward correction directly. When a question turns on
performance or how agents behave in practice, measurement or observation
can supply evidence that further readings alone cannot.
