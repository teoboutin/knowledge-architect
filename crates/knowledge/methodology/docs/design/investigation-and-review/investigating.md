# Investigating

How to find what a change touches, test the answer, hand a search to someone, use what it found, and keep the reports of investigations and reviews.

## Revisit the question as the work changes `subject:investigate-again-when-the-work-changes`

### A sound finding can change which constraints matter

A search identified a command in the wrong place. Moving it to the
maintenance tool introduced a library function exported for one caller.
The original search had set aside a rejection of that very approach.
A later reviewer caught the conflict and the export was reversed.
See `grounding@methodology@searches-overtaken-by-the-work` for this case and
24 others.

The subject of discussion stayed the same. Even perfect coverage of
the original question could have left the new choice unexamined.
Waiting for a new discussion topic or a change of activity misses
that case. The session making the new choice can recognise it even
after the investigator has finished. The owner once
approved a proposal that contradicted a decision which had not been read.

Investigating consequential choices remains essential throughout the
work. Put the responsibility at entry and help readers recognise the
occasion when choosing an alternative, adapting it to real code or
responding to a finding. Reuse earlier knowledge where it suffices.
Repeating a whole search or requiring evidence of each reconsideration
would consume attention without establishing that the reader noticed
the new consequence.

## Why read an entry as if the change had shipped? `subject:try-the-change-on-an-entry-before-setting-it-aside`

### Readers open the right entry and set it aside

In Ventus, a project that uses our methods, a proposal already added a command to the maintenance crate. A reader
identified the entry governing that crate but missed how the new command
widened its responsibilities. See
`issue@methodology@a-searcher-misjudges-an-entry-the-work-contradicts` for this and other cases. The report suggests that the reader
considered the entry's topic without applying the change to it.

So Investigate orders its reader to use an entry as if the change had shipped before setting it aside. A misleading
statement can reveal a problem with the proposal or with the explanation.

### Why the order asks for no verdict

The order asks for no written result. Requiring a verdict per entry
would recreate a procedure under which these misses already occurred.

## Why does a second reader look for the users you missed? `subject:a-second-reader-looks-for-missed-users`

### The mistake can lie in who counted as a user

An argument that nobody else uses an interface can look particularly
strong after careful examination of all the users someone identified.
The most consequential error may have occurred when deciding who
counted as a user. Giving a second investigator the same list up front
can direct attention to the same places.

So Investigate orders a second reader where a consequential choice depends on nobody else using something, as Plan does for a list of users. It costs an
agent each time, so the order ends after one such reader, and where a check reaches every place that could hold a user. For other conclusions from an absence the
reader decides. It pays there when nobody would notice the mistake.

### How the second reader starts

Share the proposed change and its operating conditions. Let the reader
choose starting points independently, then compare what the searches
reached. Withholding the selection is a precaution against anchoring.
A reader who already knows the plan can still find omissions but
cannot give us that fresh start.

A broad title scan uncovered useful leads in a historical trial in
`grounding@methodology@what-record-searches-by-many-agents-missed-and-cost`. The trial gives us
no comparison between showing the first selection to the second reader before its search and after it. A dependency
incidental to a subject can be invisible in its title. Teach readers
to follow actual uses and try different vocabulary too.

### In design, and when a plan is finished

Raise the question in design while it can change the alternatives,
and at plan finalisation because the commitments may have expanded
since the original search. The difference lies in what the caller
asks and when the reader sees earlier results. The investigator uses
the same techniques, authority and reporting standards. A dedicated
role would split their maintenance and could suggest an extra dispatch
even where a reader can explore first and then examine the plan.

## How far should an investigation test its answer? `subject:testing-an-answer`

### Which surprise would matter to the person using the answer?

A convincing first explanation can fit the example and still mislead
the person using it. A diagnosis may overlook a competing cause. A
design can preserve behaviour at one interface while invalidating a
caller's assumptions. An observation can hold in one mode of operation.
Teach investigators to imagine a consequential surprise and look for
evidence that would expose it. A fixed number of rival explanations
or reads would give little assurance that they tried the relevant case.
Investigate says that one serious attempt is usually enough. That is a limit, so that nobody goes on without end, and no proof that the answer holds.

### Look at what the next operation will use

An accurate observation can answer the wrong question. When deciding
how reword should handle invalid UTF-8, we knew Git warned and
succeeded. Only reading the resulting commit showed that Git also
converted the sample bytes under its default settings. A tool that
warned and preserved the bytes would give the same visible response
and leave a different commit. Teach investigators to check the effect
the next consumer depends on. That can settle the question without
tracing the tool's implementation.

### Did the trial cover the conditions of the claim?

The same experiment produced a statement that was too wide. It ran under
Git's default encoding settings, and the first account described the
conversion as what Git does. A reviewer declared another commit encoding
and found that Git kept the byte. The observation was sound and the
decision survived. The account needed the condition.

Expecting every investigation to vary every setting of an external tool
would cost far more than it returns. Teach investigators to state the
conditions they tried and to ask which of them the conclusion depends on.
An independent reader who starts elsewhere is well placed to find the one
they took for granted.

### Which operation does a success message describe?

In that session three notices of success concealed another outcome. A
script ran the project's checks and ended by printing a log, so failed
tests were reported as a success. A script of mutation experiments
crashed and its background task still succeeded. A command waiting for
the hosted checks ended normally after one job had been cancelled. Each
status was true of the outermost command. The session read the output
each time and corrected its account.

The opposite mistake happened too. The mutation tool refused several
experiments because their replacement text was ambiguous, and the script
labelled them as faults the tests had missed. Teach readers to ask which
operation a status belongs to and to inspect the outcome the decision
needs. For a result that several layers pass along, that means looking
below the last one. See
`design@knowledge-architect@rebase-merge-alone` for
commits published after a check that had failed.

### Is the nearest example a convention?

A nearby implementation can give a newcomer a working approach.
Copying it as a project convention can also spread a local workaround.
A use under different constraints or a deliberate exception helps
identify what the project expects other implementations to share.

### How much evidence is enough?

The evidence needed changes with the question. Knowing what an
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

### When does using a tool warrant investigating the tool itself?

An instruction to verify every reliance can send each new contributor
back into a scanner to rediscover how to write a citation. Worse,
inferring the convention from the scanner can turn a defect into the
apparent rule. The owner has seen repeated source inspections. Whether
the instruction caused them and what they caught remain open in
`issue@methodology@how-much-to-verify-a-documented-tool`.

Teach the distinction through several questions about the same tool.
Documentation can establish how to use it. A claim about a particular
result needs evidence of that result. A claim of completeness needs
an account of what the tool can miss. This lets the contributor choose
a check that could actually expose the mistake.

A cheap check can also stop one step too early. Follow the property
through intervening layers to where someone relies on it. A trial at
that point can settle the question even when tracing each implementation
step would be costly.

### What does an issue settle?

An issue reads like the rest of the record, and much of it was written in passing. In December 2026 one said that a change made no difference to three callers, after a short reading of the code. The next session relied on it, and its change broke correct
behaviour. Every test passed, and a reviewer's trial showed it. What the owner said in an issue can be outdated too, as they pointed out themselves. So Investigate says that nothing in an issue settles a question, and Record asks an issue to say
whether something was ruled out by a trial or only by reading.

A refusal is the exception that matters. An agent cannot know whether it still holds, and only the owner can lift it, so the text says to ask.

### Four premises that looked settled

Reports of 26 November to 7 December 2026 describe these, each caught
before the merge.

| What the session relied on | What it missed | Who noticed |
| --- | --- | --- |
| A search for the name of a check found nothing in a fuzz target. The session told the owner that the target runs no such check. | The target reached the check through a harness. | The agent that assembled the plan |
| An implementer's statement about what can be paid in a game. A unit test then replaced the test through the game that the specification asked for. | The statement was wrong. | A reviewer told to refute it |
| A partial reading of an earlier tool, as the ground for its replacement. | Three concepts that a goal needs. | An agent that compared the two |
| The refusal in a tool ported from another project. The owner was asked to choose how to handle it. | Whether what the refusal assumes holds here. | The owner |

These sessions had been told at the start to follow the whole path and to
check what a transfer depends on. Investigate now asks, where the reader meets it, what a selection could have hidden
and what to rely on in a report. It warns that a borrowed approach depends on its conditions and that a replacement can lose a
distinction. How to check both is in its reference on outside sources. We have not observed whether that helps. The reports cannot say
how often such mistakes happen, per `design@knowledge@interpreting-reports`.

## How exact does a number have to be? `subject:how-sure-is-a-number`

Agents often state a wrong count, per `habit@agents@states-false-things-with-confidence`. Most such errors are small and change nothing. The harm comes from two other things. The number sounded certain, and once it turns out wrong,
the agent treats it as a serious failure, per `habit@agents@overreacts-to-a-small-error`.

So AGENTS.md asks for the certainty that the number really has, with how it was obtained. "About forty, from a quick search" cannot turn out wrong by two. If the exact number decides something, the reader can see that it still has to be counted.
The reviewer of the record reports a number only if a conclusion rests on it or the text claims that it is exact.

### "None" is another kind of statement

One missed case leaves "about forty" as good as it was, and makes "no caller does this" false. Such a sentence is also the one that people build on. So it says what was searched for, and the next reader can judge what the search could have missed.

### Asking to take every number from its source again

This looks like the direct remedy. Up to 0.12 a rule asked to check every claim of a commit message, numbers among them, and 103 of 126 sessions still reported a lapse, per
`issue@methodology@no-cue-to-check-the-claims-of-a-commit-message`. It also tells agents that every number matters, which feeds the overreaction. The owner rejected it on
that ground. What is left is a risk. "Roughly" can become a phrase that is added everywhere and says nothing, which is why the text asks how the number was obtained and not for a caveat.

- `relies-on` `habit@agents@overreacts-to-a-small-error`

## When can a contributor reuse an earlier investigation? `subject:reuse-investigations`

### Repeating the work can still leave the wrong question open

Someone who established that an inventory excludes ignored files
may have answered the tool question completely. Whether that excludes
actual samples depends on where an instrument writes. Teach contributors
to identify the claim they need and compare the circumstances that
could change its truth. A trustworthy account can settle the question
without a new trial. Independent scrutiny or a costly remaining doubt
can justify seeking another source even when the version is unchanged.

The old primer asked readers to establish claims through implementation
or observation. See `design@methodology@testing-an-answer`
for cases where a superficial check missed consequential behaviour.
The owner also recalls agents examining checker internals to write
documented syntax. Whether distrust, missing instructions or warranted
caution prompted that work remains open in
`issue@methodology@how-much-to-verify-a-documented-tool`.
Teach this choice in Investigate. A contributor deciding how to
use an earlier result needs it even when the author supplied a
careful account. Teach Record to preserve attribution and limits
as the result changes hands. If a reader can no longer tell an
observation from a proposed explanation, they may check whether
the observation still holds and silently accept the explanation.

### What a reader needs to judge applicability

The measurements in `grounding@harnesses@codex-history-discovery`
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

## What can we recover when the current explanation falls short? `subject:recovering-reasoning`

### When is the current account enough?

A contributor questioning a restriction usually needs the problem
it solves and the conditions where it matters. A sound current account
can supply both. Reconstructing the discussion each time would defeat
much of the purpose of maintaining that account. Offer historical
recovery for consequential gaps and for questions about the history
itself. Give the reader an occasion to recognise in investigation,
then put the extended search techniques in a reference.

### Why follow the choice in both directions?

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

### Why teach readers to doubt a well-written record?

From 0.6 to 0.12 the recording skill told an agent with no argument for a
choice to search for some and record them. Up to 0.12 our skills also asked for a test
of every claim. The owner suspected both of producing inventions. We
have shown it for one entry so far, the ranking in `design@knowledge@rules-that-work-against-their-purpose`.

The owner required that projects migrating to 0.13 learn this together with the reason.
It matters to them because converting an old record keeps such inventions and makes them look
current. A changelog entry alone would be read once. Projects written
under other rigid instructions can have the same problem, so the page describes
how to recognise it and gives our old rules as the example.

### What the page on recovery learned from our own record

The page gives these in general terms, since a reader elsewhere could not place them. They come from the migration of our record in December 2026.

- **A request to record.** Searches for incidents and choices missed the owner's sentence "these arguments should be recorded here".
- **A shortened quotation.** The words "under adversarial conditions" had been cut from a sentence of the owner. The short form would have excused a loss in ordinary use.
- **A redirected citation.** After a script had moved citations in 27 files, a reviewer found six that supported something the new text did not say.
- **A test of a copy.** Six tests compared a workflow with a copy of itself, and passed when a crate was missing from both.
- **Two entries that looked equally empty.** One refused an option without saying who wanted it, and a saved discussion showed that the owner had suggested it, for a reason that still holds. The other refused an option because of a doubt, and nobody had asked for it or met the problem. Only the search told them apart.

### The doubt can destroy knowledge too

A reader tried a first version of that page on four entries of our record at 0.12. It led them to
write that nobody had weighed a choice, when the owner had argued for it in a
discussion the entry did not mention. It also advised dropping an alternative because nobody
had proposed it, although an agent is likely to. So the page now asks for evidence outside
the entry first, and keeps "the reason is unknown" apart from "nobody weighed it".

## When does delegating investigation help? `subject:delegating-investigations`

### What makes the cost of a separate investigator worthwhile?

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
checking reports remain uncertain. See the owner reports in
`grounding@methodology@what-the-owner-reported-about-the-old-workflow`.

### Tokens are no reason to keep a search in the main session

The project introduction used to speak of paid worker launches next to irreversible
actions. The owner found that we insisted too much on the cost. Agents "already refrain far too much"
from launching others without hearing it, and could end up investigating or even reviewing by themselves.
See `habit@agents@applies-a-rule-too-far`.

An agent's work is paid like the main session's. What the session reads itself stays in its context
and is sent again with each later turn. Ten reviewers and investigators in December 2026 finished with
158,000 to 565,000 tokens of context each, and returned a summary. We have not compared the
total price of the same search done both ways.

A large launch can still surprise someone. An earlier search over the whole record
took "2 to 3%" of the owner's weekly quota, "sometimes up to 5%", at every new decision. So the introduction asks
for agreement above about ten agents at the same time. The number is the owner's suggestion, and no measured limit.
Another harness or a service with its own bill needs agreement at any size, since that is another budget.

A quick lookup rarely repays briefing someone else. Where each finding
could redirect discussion with the owner, separate out a narrower
question or work directly. `design@methodology@whether-to-hand-implementation-to-an-agent` tells what handing over work seemed to cost.

### A different starting point can matter more than dividing the reading

When everyone starts from a proposal to simplify one subsystem,
even an independent search for defects can take the subsystem's
responsibilities for granted. Someone starting from the user's task
may see a way to dispense with it. Give them the commitments that
constrain the work. Describing a favoured solution as a constraint
can rule out the very possibility we want them to discover.

This helps during design when all the alternatives share a doubtful
premise. During assessment we can also ask complementary questions
about cost, value and alternatives before any proposal exists.
Overlapping reading can be worth the cost when the questions lead
readers to notice different things. Start with few assignments because
one answer can change which other searches would be worth doing.
Dividing a large collection still helps when coverage matters.

The investigator can explain why an idea deserves consideration
without settling its design. The caller needs evidence, expected
benefits and doubts, just as in other investigations. The question
changes, so we use the existing role and vary the assignment.
See `design@methodology@assessing-existing-work` for how the caller
uses the result.

### How far to search

Give an investigator the actual question and a useful starting set.
Leave them free to follow the premise where it leads. A session asked how
one History command should treat a badly encoded message followed the
handling of messages into a neighbouring command, and found that it could
corrupt text by another route. It recorded that defect separately and
finished the work it had been asked to do. Following a premise and
enlarging the change are different decisions. See
`design@methodology@incidental-repairs`.

A partition divides effort. It cannot certify relevance or completeness.
Agents assigned to read a whole register also missed entries that it held before the search.
Use independent exploration to challenge what selection missed. A
complete reading remains useful for changing a classification across
the entire record. Split very large subjects along reader questions
and check interactions across the split.

### Which instructions reach the person doing the investigation?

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
distinct from suggested leads.

Give the role and the assignment alone the power to make a method binding.
If an agent treated every document as mere evidence, it could not follow the
method its role points to. If it treated every instruction it met as
binding, an old plan could redirect the investigation. A list of starting
points helps it begin. It can still follow a connection elsewhere within the
limits it was given.

The same technique can require different tools in different sessions.
Check whether the worker can reach the decisive evidence before
dispatch. A failed route alone leaves open whether the answer is
available elsewhere. A web fetch in `grounding@harnesses@worker-web-access` returned
only a preview of a manual. Searching the saved response and reading
an omitted line reached the requested section. Teach the investigator
to try a permitted alternative, pursue independent parts and tell the
caller what a remaining gap prevents them from concluding.

### What the report has to carry

A list of source locations can let the caller check every claim while
still leaving them to repeat the reasoning. A conclusion alone can
settle the immediate choice while leaving a future contributor unable
to judge whether the result applies elsewhere. Teach usability and
verifiability together in the role. Give the caller a way to ask for
the balance they need. The role has an instrument export as its example. It calls for conditions
and observations when preserving grounding, and the consequences of
a particular input when judging whether a design fits.

Let the caller decide what to check again.
`design@methodology@weighing-investigation-results` explains why we
stopped requiring an independent check of every returned conclusion used.
The consequence here is for the report. A caller can target the doubtful
inference only if the investigator has shown which conclusions rest on
direct evidence and which on interpretation. A separate reader can still
be worthwhile when an independent judgement is itself the purpose of the
assignment.

## Learning from other systems `subject:learning-from-other-systems`

### A survey can change the question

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
open. The investigation itself is taught in `path@methodology@src/handbook/bundle/outside-sources.md`, since only some work needs it, and the Investigate method says when to open it.
The source and the question determine what the evidence can support.
Reading an implementation to understand a specification differs from
checking what a particular dependency actually does.

Consulting an outside source alone calls for no special approval.
A substantial expansion of the work or cost deserves discussion. Limit the investigation
without discarding useful incidental discoveries.

### Findings on agents from elsewhere need more weighing than they get

The owner reports that agents give outside findings too much weight, above all those on how agents behave. They carry them over without
comparing the full context, and overlook that our workflow may have many more ways to act than the conditions of a study allowed. They do not want
such a generalisation to enter the project before it has been weighed against our conditions, preferably in a discussion with them. That includes grounding, since later designs will rely on it.
`issue@methodology@outside-studies-on-design-discussions-need-weighing` holds a set that waits for this.

### A predecessor can reveal a requirement

A session of the Ventus project listed every concept that crossed the
boundary of the system its design was to replace. It asked where the
design placed each one, and found three that a goal needed and the design lacked. An earlier partial reading had left those
gaps. Tracing a familiar task gives a contributor a way to find such
distinctions without assuming every feature must survive. Apply the
same technique to replacements inside a project. A commissioned port
and a search for ideas can examine identical code with different
questions about what must be preserved.

### Why is there no separate procedure for a survey?

The owner had plans for one. They wanted a place for its results and more teaching on how to investigate. Grounding is now that place and the
Investigate method and its reference on outside sources teach how. They found their plans "covered in the refactor mostly". Another project had added a register of its own for this, with one file for each external project. It
said what nobody had read and was revised when a later survey read the same project again. A grounding subject can do the same.

## Find the knowledge behind a proposed repair `subject:code-change-reads-its-record`

### Where diagnosis stops helping

Reproducing a failure can establish which line causes it while leaving
open which behaviour the project should preserve. The owner recalled
bug investigations in thaum and rootpoint where sessions looked for
issues with little guidance on finding the design. The gap mattered
particularly when they proposed a fix. The account survives in the
v0.12.0 agent-skills design on reading the record before a code change.
It gives a reason to teach the transition from diagnosis to design.
It gives no frequency estimate.

### Start from whichever end the contributor knows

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

### What brings a reader to the connection?

A writer thinking only of justification can miss a reader looking for
an application. Justification, explanation, discovery, application,
maintenance and scrutiny can each prompt a question about who might
benefit. Several can apply to one citation. Requiring a label would add
work with no corresponding selection we currently need. Try removing the pointer
from either reader's perspective, as in `design@knowledge@citation-purpose`.

A call already connects code to a function. What ordinary navigation
can miss is the significance of the result to that caller.
At the commit
“Trace citations in both directions through code, tests and instructions”,
the incoming references to
the issue *rev-parse-answers-none-for-every-git-failure*, resolved since, included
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

### Leave a route that will still work after an edit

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

## Keep the reports of investigations and reviews with the plan `subject:investigation-and-review-reports-kept-with-the-plan`

### What is cheap to keep now and expensive to recover later?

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

### Why leave the files outside the checked record?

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
assignment. Keep the report the work produced. A transcript
can help reconstruct particular actions if a question arises later.
