# How investigations and reviews inform change

Investigation and review both depend on what the reader thinks to
examine. A reviewer can follow the grounds for a change and still miss
a constraint outside the original search. The account of review here
also covers checking what the owner was told and learning from findings
across contributions.

## Investigation and review `group:investigation-and-review-2`

### Revisit the question as the work changes `##record-searched-before-the-work`

#### A sound finding can change which constraints matter

A search identified a command in the wrong place. Moving it to the
maintenance tool introduced a library function exported for one caller.
The original search had set aside a rejection of that very approach.
A later reviewer caught the conflict and the export was reversed.
See the November 12 transcript-reader-gaps account in
`issue@orchestration@a-record-search-misses-what-is-added-after-it`.

The subject of discussion stayed the same. Even perfect coverage of
the original question could have left the new choice unexamined.
Waiting for a new discussion topic or a change of activity misses
that case. The session making the new choice can recognise it even
after the investigator has finished.

Investigating consequential choices remains essential throughout the
work. Put the responsibility at entry and help readers recognise the
occasion when choosing an alternative, adapting it to real code or
responding to a finding. Reuse earlier knowledge where it suffices.
Repeating a whole search or requiring evidence of each reconsideration
would consume attention without establishing that the reader noticed
the new consequence.

#### An entry can be read and its consequence missed

In the Ventus example in
`issue@methodology@a-searcher-misjudges-an-entry-the-work-contradicts`,
a proposal already added a command to the maintenance crate. A reader
identified the entry governing that crate but missed how the new command
widened its responsibilities. The report suggests that the reader
considered the entry's topic without applying the change to it.

Try using the explanation as if the proposal had shipped. A misleading
statement can reveal a problem with the proposal or with the explanation.
This is one way to exercise judgement. Requiring a verdict per entry
would recreate a procedure under which these misses already occurred.
The owner once approved a proposal contradicting an unread decision.
Whole-register assignments also missed entries present before the search.

#### How far to search

Give an investigator the actual question and a useful starting set.
A partition divides effort. It cannot certify relevance or completeness.
Use independent exploration to challenge what selection missed. A
complete reading remains useful for changing a classification across
the entire record. Split very large subjects along reader questions
and check interactions across the split.

#### Why challenge the selection separately?

An argument that nobody else uses an interface can look particularly
strong after careful examination of all the users someone identified.
The most consequential error may have occurred when deciding who
counted as a user. Giving a second investigator the same list up front
can direct attention to the same places.

Share the proposed change and its operating conditions. Let the reader
choose starting points independently, then compare what the searches
reached. Withholding the selection is a precaution against anchoring.
A reader who already knows the plan can still find omissions but
cannot give us that fresh start.

A broad title scan uncovered useful leads in a historical trial in
`grounding@methodology@record-search-coverage`. The trial gives us
no comparison of the two briefing orders. A dependency
incidental to a subject can be invisible in its title. Teach readers
to follow actual uses and try different vocabulary too.

Raise the question in design while it can change the alternatives,
and at plan finalisation because the commitments may have expanded
since the original search. The difference lies in what the caller
asks and when the reader sees earlier results. The investigator uses
the same techniques, authority and reporting standards. A dedicated
role would split their maintenance and could suggest an extra dispatch
even where a reader can explore first and then examine the plan.

### How far should an investigation test its answer? `##testing-an-answer`

A convincing first explanation can fit the example and still mislead
the person using it. A diagnosis may overlook a competing cause. A
design can preserve behaviour at one interface while invalidating a
caller's assumptions. An observation can hold in one mode of operation.
Teach investigators to imagine a consequential surprise and look for
evidence that would expose it. A fixed number of rival explanations
or reads would give little assurance that they tried the relevant case.

A nearby implementation can give a newcomer a working approach.
Copying it as a project convention can also spread a local workaround.
A use under different constraints or a deliberate exception helps
identify what the project expects other implementations to share.

Keep the three investigation questions together so a reader can see
how the evidence needed changes with the question. Knowing what an
instrument writes leaves open what happened to a particular file on
its way to the importer. Comparing the original and received copies
can settle that question without establishing how other export modes
behave or whether a downstream calculation can tolerate gaps.

The main session and a delegated investigator face the same problem.
Keep the technique in investigation. The use of the answer determines
which doubts matter. When further checks are unlikely to change the
decision, the caller can use the conclusion within its limits. When
a decisive source is inaccessible, an equally long search might still
leave the decision open. Explain the missing evidence and how to get
it so the caller can decide whether to pursue it.

#### When does using a tool warrant investigating the tool itself?

An instruction to verify every reliance can send each new contributor
back into a scanner to rediscover how to write a citation. Worse,
inferring the convention from the scanner can turn a defect into the
apparent rule. The owner has seen repeated source inspections. Whether
the instruction caused them and what they caught remain open in
`issue@methodology@verification-and-use-of-documented-tools`.

Teach the distinction through several questions about the same tool.
Documentation can establish how to use it. A claim about a particular
result needs evidence of that result. A claim of completeness needs
an account of what the tool can miss. This lets the contributor choose
a check that could actually expose the mistake.

A cheap check can also stop one step too early. In the thaum account
in `issue@methodology@verify-before-relying-lapses-recur-beyond-the-claim-check`,
a search for a function name missed a check reached through a harness.
Follow the property through intervening layers to where someone relies
on it. A trial at that point can settle the question even when tracing
each implementation step would be costly.

### When can a contributor reuse an earlier investigation? `##reuse-investigations`

#### Repeating the work can still leave the wrong question open

Someone who established that an inventory excludes ignored files
may have answered the tool question completely. Whether that excludes
actual samples depends on where an instrument writes. Teach contributors
to identify the claim they need and compare the circumstances that
could change its truth. A trustworthy account can settle the question
without a new trial. Independent scrutiny or a costly remaining doubt
can justify seeking another source even when the version is unchanged.

The old primer asked readers to establish claims through implementation
or observation. See
`issue@methodology@verify-before-relying-lapses-recur-beyond-the-claim-check`
for cases where a superficial check missed consequential behaviour.
The owner also recalls agents examining checker internals to write
documented syntax. Whether distrust, missing instructions or warranted
caution prompted that work remains open in
`issue@methodology@verification-and-use-of-documented-tools`.
Teach this choice in Investigate. A contributor deciding how to
use an earlier result needs it even when the author supplied a
careful account. Teach Record to preserve attribution and limits
as the result changes hands. If a reader can no longer tell an
observation from a proposed explanation, they may check whether
the observation still holds and silently accept the explanation.

#### What a reader needs to judge applicability

The measurements in `grounding@transcript@codex-history-discovery`
distinguish listing child conversations from reading them by known
identifier. A failed listing did not establish that direct access would
fail. The installation, versions and comparison explain both the value
of trying another route and the limits of generalising that result.

Preserve how a finding was established, what it shows and what it
leaves uncertain. A corrected measurement can invalidate an argument.
A newer installation leaves the historical observation intact but
raises a question about its reach. A useful account can outlive every
current application. Classifying each statement by evidence type would
add work without answering whether it supports a particular conclusion.
A witness can establish what they saw even when their explanation of
the cause is doubtful.

### What can we recover when the current explanation falls short? `##recovering-reasoning`

A contributor questioning a restriction usually needs the problem
it solves and the conditions where it matters. A sound current account
can supply both. Reconstructing the discussion each time would defeat
much of the purpose of maintaining that account. Offer historical
recovery for consequential gaps and for questions about the history
itself. Give the reader an occasion to recognise in investigation,
then put the extended search techniques in a reference.

#### Why follow the choice in both directions?

At 345ee6eab, the argument for attaching a register to a component
drew on a trial of an alternative. The correction at 0d4055a7a
explains that direct placement introduced at a7f7f1b39 had already
changed what that alternative could do. The correction preserves
other reasons for attachment. A diligent search ending at the apparent
decision could still turn convenience into necessity.

The issue about splitting files in crates/agent-skills at f4adf87d3
reports work that repeatedly brought a question to attention without
requiring anyone to decide it. Its proposed remedies depended on a
division of work we have since removed. The observation can still
help an author judge whether a cue reaches someone able to act.
That lesson is a present inference. A plausible reconstruction can
be worth preserving even when the evidence cannot establish what
someone intended. Teach readers to distinguish events, motives,
the underlying problem and their own judgement of what still matters.

### When does delegating investigation help? `##delegating-investigations`

#### What makes the cost of a separate investigator worthwhile?

Following old vocabulary through deleted plans, issues, review repairs
and earlier layouts can fill a session with intermediate material.
The main session often needs only the conclusions, qualifications and
a way to check the decisive evidence. Recommend delegation in that case.
A report that hides a contrary observation can make a wrong account
look settled. One that omits how to find the evidence forces a second
search. Give the investigator the actual choice, room to follow leads
and a place for detail. Let the caller judge the inference and decide
whether an open question warrants another dispatch.

The installed primer at v0.11.0 encouraged dividing work to preserve
the main session's context. At v0.12.0 it favoured carrying one's
own work while explicitly retaining investigations and surveys as
candidates for delegation. The owner reported difficulties with the
broader approach. The costs of briefing, repeating investigation and
checking reports remain uncertain. See `grounding@methodology@intake-reliability`.

A quick lookup rarely repays briefing someone else. Where each finding
could redirect discussion with the owner, separate out a narrower
question or work directly. See `design@methodology@session-carries-its-own-work`.

#### Which instructions reach the person doing the investigation?

A delegated investigator can face the same doubts as the caller.
If only the caller reads the method, much of the teaching reaches
someone who has delegated the choice it should help with. Give both
the full investigation method. Duplicating selected parts in a role
would leave two apparent accounts of what the investigator should
do if they later open the method. Sharing fragments would still
require maintaining both reading orders and explaining which parts
of the full method apply.

Keep the main session's commissioning and follow-up together under
an explicit heading. The investigator identifies discoveries and
reports them. The caller involves the owner, arranges further work
and decides what to preserve. Keep the conditions of an assignment
distinct from suggested leads. The common prompt designates which
instructions a worker can act on per `design@agents@worker-request`.

The same technique can require different tools in different sessions.
Check whether the worker can reach the decisive evidence before
dispatch. A failed route alone leaves open whether the answer is
available elsewhere. A web fetch in `grounding@harnesses@worker-web-access` returned
only a preview of a manual. Searching the saved response and reading
an omitted line reached the requested section. Teach the investigator
to try a permitted alternative, pursue independent parts and tell the
caller what a remaining gap prevents them from concluding.

#### What the report has to carry

A list of source locations can let the caller check every claim while
still leaving them to repeat the reasoning. A conclusion alone can
settle the immediate choice while leaving a future contributor unable
to judge whether the result applies elsewhere. Teach usability and
verifiability together in the role. Give the caller a way to ask for
the balance they need. The same instrument example calls for conditions
and observations when preserving grounding, and the consequences of
a particular input when judging whether a design fits.

The v0.12.0 primer required independent verification of each returned
conclusion before use. Repeating sound work consumes the attention
delegation was meant to save. Judge the claim against the evidence
and its scope. Target further checks at consequential uncertainties.
A separate reader can still be worthwhile when an independent
judgement is itself the purpose of the assignment.

### Learning from other systems `##learning-from-other-systems`

#### A survey can change the question

The v0.12.0 design skill asked for an inspectable solution to the
same problem and owner assent before a survey. It guarded against
spending a round on adjacent literature when the answer depended on
local contracts. It also recognised that a survey could displace both
proposals. Requiring a prediction of which one would win would exclude
that use.

Teach contributors to identify a shared engineering difficulty within
different applications. A build system can suggest a way to discover
affected documents. Completeness depends on knowing the dependencies,
a condition that may fail for prose. Separating a mechanism from its
conditions makes the comparison useful even then.

Give designers a reason to consider a survey while alternatives are
open. Teach the investigation itself alongside the other techniques.
The source and the question determine what the evidence can support.
Reading an implementation to understand a specification differs from
checking what a particular dependency actually does.

Consulting an outside source alone calls for no special approval.
A substantial expansion of the work or cost deserves discussion.
Authority over paid dispatch remains separate. Limit the investigation
without discarding useful incidental discoveries.

#### A predecessor can reveal a requirement

The Ventus experience reported in
`issue@methodology@no-installed-procedure-runs-a-survey-of-prior-art`
describes three missing concepts found by following what crossed
the old system's boundary. An earlier partial reading had left those
gaps. Tracing a familiar task gives a contributor a way to find such
distinctions without assuming every feature must survive. Apply the
same technique to replacements inside a project. A commissioned port
and a search for ideas can examine identical code with different
questions about what must be preserved.

### Find the knowledge behind a proposed repair `##code-change-reads-its-record`

#### Where diagnosis stops helping

Reproducing a failure can establish which line causes it while leaving
open which behaviour the project should preserve. The owner recalled
bug investigations in thaum and rootpoint where sessions looked for
issues with little guidance on finding the design. The gap mattered
particularly when they proposed a fix. The account survives in the
v0.12.0 agent-skills design on reading the record before a code change.
It gives a reason to teach the transition from diagnosis to design.
It gives no frequency estimate.

#### Start from whichever end the contributor knows

| Starting point | Route | What it can reveal |
| --- | --- | --- |
| A line about to change | Follow typed citations in nearby Rust comments, tests or handbook source comments. | A reason to keep an apparently redundant guard, comparison or phrase. |
| A file | Ask `klarch show` for its anchored path and inspect incoming references. | An outstanding problem or explanation that names this implementation even when the file says nothing about it. |
| A design subject or issue | Inspect incoming references to the entry before changing its meaning or closing it. | Implementations, instructions or workarounds that could now need attention, and issues that challenge the design. |

For example, the resolver cites `design@model@path-to-a-home-is-reported`
at the check it explains. Following incoming references to that subject
also reaches a test in another component. Looking up
`path@model@src/resolver.rs` reaches issues about the implementation.
The two searches answer different questions.

#### What brings a reader to the connection?

A writer thinking only of justification can miss a reader looking for
an application. The owner endorsed using justification, explanation,
discovery, application, maintenance and scrutiny to prompt questions
about who might benefit. Several
can apply to one citation. Requiring a label would add work with no
corresponding selection we currently need. Try removing the pointer
from either reader's perspective, as in `design@knowledge@citation-purpose`.

A call already connects code to a function. What ordinary navigation
can miss is the significance of the result to that caller.
At the commit
“Trace citations in both directions through code, tests and instructions”,
the incoming references to
`issue@git@rev-parse-answers-none-for-every-git-failure` included
the definition and the snapshot caller. One
explains the discrepancy with the contract. The other explains how
an error can look like the absence of an initial commit. The issue
body also identified a first-parent lookup that a search for callers
could find even without a citation there. That caller illustrates
where a pointer would help. A failed lookup can make a commit with
a parent look like a root, changing which trees the checker consults.
An editor starting at the caller could miss that consequence.
Requiring a reference at every call could bury the exceptional case
among ordinary uses.

The issue in turn cites `design@git@failed-git-is-an-error`. A reader
starting at that design can discover a known discrepancy before
assuming the implementation fulfils the promise. Keep this direction
available when teaching issue writing. A list of open problems in
each design would need updating even when only the issue changes.

#### Leave a route that will still work after an edit

Put a checked citation close to code whose purpose or limits an editor
could miss. A workaround can cite the issue that prompted it.
At 63b674506 the scanner gained limited support for parentheses.
The repair still needed angle brackets for unbalanced or more deeply
nested parentheses. The
resolver's comment changed from pointing to the closed issue to
explaining the remaining limitation and pointing to the scanner.
That lets the next person start at either end without anyone maintaining
a second list of affected sites. For wording see
`design@methodology@instruction-rationale`.

An incoming reference gives a reason to inspect a site. It may supply
background or an example. Changing a premise can invalidate its uses
while every reference still resolves. Removing an identity makes
checked references dangle, but a check cannot reveal a connection
that nobody wrote down. Search the surrounding design, alternatives
and behaviour too when the consequences could extend beyond these sites.

### Keep the useful result of a search `##search-record-kept-per-occasion`

#### What is cheap to keep now and expensive to recover later?

A report is already available when the investigator returns. Reducing
it to the conclusion that mattered today can discard a worked example
needed during implementation, evidence for a later record or the only
account of an alternative someone ruled out. Recovering it can require
repeating the investigation against a project that has since changed.
An inconclusive search can explain why a question remains open.
A critique can explain a change of direction even after every finding
has been repaired.

Teach the caller to keep substantive reports with a plan as they arrive.
This is also where someone pursues an implementation question or looks
for the objection that changed a proposal. Keeping the original separate
from later interpretation preserves what the reader actually reported.
A report provides evidence of the inquiry and its stated limits. Its
presence cannot establish completeness or that a finding was correct.

#### Why leave the files outside the checked record?

An investigator can quote obsolete syntax or challenge a statement
that later disappears. Requiring those citations to keep resolving
would force the project to rewrite historical evidence. Check the
plan's links into its material. Let the plan explain which draft the
report addresses and how the work responded. Retire the files with
the plan while preserving the revision that holds them.

Give the knowledge people repeatedly need during development a
maintained home where it can be found, checked and revised. Saving
the original can happen immediately, even while interpretation is open.

A reader searching the tree can encounter an obsolete claim alongside
the current answer. Group reports under the plan so readers can
exclude them when looking for current guidance. Reconsider how much
we retain if historical matches routinely obscure current knowledge
or the cost of storing the material becomes significant.

One earlier search produced over eight megabytes of output. Asking
for an account of every read would turn preservation into an extra
assignment. Keep the report the work produced. A transcript or journal
can help reconstruct particular actions if a question arises later.

## Independent scrutiny `group:independent-scrutiny`

### Select independent perspectives for the risk `##review-axes`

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

#### When can scrutiny still change the direction?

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

#### How can a reviewer get beyond initial agreement?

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

#### What warrants a specialised reviewer?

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

#### When is an independent derivation worth its cost?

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

### What should an independent reviewer know at the start? `##independent-judgement`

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

#### Why keep access to evidence that could influence a reader?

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

#### Who can tell that a useful reference was overlooked?

A transcript can establish that a contributor promised to consult
a source. It cannot by itself show whether a different test oracle
would expose a common error. Ask each reviewer to consider references
in the area they judge. They can challenge the calculation even if
the author read the reference. Conversely, an author can independently
reach an equally sound approach. Ask what the technique would change
and judge compliance separately where consultation was required.

#### What if the contribution changes its own standard?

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

#### What can a reviewer miss while checking correct statements?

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

#### Why ship a role for reviewing instructions?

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

#### What if two readers would act differently?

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

#### What warrants asking for a repair?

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

### Check the account the owner received `##check-the-account-the-owner-received`

Start from what the owner saw. Compare it with the work, including
what happened to findings and decisions. Look for invented facts,
overstated approval, consequential actions left unexplained and useful
knowledge lost. Quoting an approval verbatim can still attribute the
agent's reasoning to the owner.

#### When only the conversation can reveal a discrepancy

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

### What scrutiny does the work still need? `##review-repair-appended-or-folded`

#### A repair can invalidate confidence or leave it intact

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

#### How to recognise enough examination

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

## Audits and retrospective learning `group:audits-and-retrospective-learning`

### Check whether an audit is creating its own findings `##convergence-count-scope`

In one workflow audit, 30 of 38 findings in a pass concerned words
written on the audit branch. A declining count can reflect the scope
of the reading. A continuing stream of findings can reflect the repairs
themselves. Trace recurring problems to their cause, compare independent
readings of a disputed rule and check how proposed repairs interact.
Adding a qualification at each site can make the combined instructions
harder to follow. A shorter instruction can also add a duty. Discuss
substantial changes to what contributors must do with the owner.
Counting new instructions alone misses that distinction.
Use small investigations when they let the project
apply and reassess useful changes sooner.

### Route unexpected transcript data at discovery `##unrecognised-entries-reach-upstream`

Keep the report request with the diagnostic under
`design@transcript@transcript-format-tolerated-and-reported`.
Review accounts for missing evidence. A retrospective can carry a
checker defect to the owner for possible upstream submission without
exposing raw sessions. The owner preferred the risk of missing an
occasional notice to asking a dedicated question at every retrospective.

### Learn from selected experiences `##targeted-retrospectives`

The owner found that offering a retrospective at every merge with a
fixed questionnaire produced more reports than they could economically
investigate. Ask for concrete episodes that bear on a live question,
especially when trying a method before release. A question useful for one
experiment can stop with it. Preserve selected reports as received and
investigate related observations together when the question merits it.
This separates the original account from later interpretations and avoids
a standing obligation to audit every batch.
