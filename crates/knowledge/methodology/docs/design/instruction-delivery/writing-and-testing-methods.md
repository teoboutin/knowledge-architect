# Writing and testing methods

## When does an author need help deciding what to teach? `subject:authoring-occasion`

### The question comes before the mechanics

A project extending the handbook can publish a perfectly valid addition
that tells agents to do something unnecessary. By the time the author
looks up how to declare a fragment, the design discussion may already
have made that choice. Make authoring a method discoverable from the
task and from design. Keep the mechanics of editing and regenerating
files available separately. A reviewer judging a reusable brief
needs the same distinctions even if it lives outside the handbook.
The method commissioning an individual assignment gives criteria
for that task. See `design@methodology@method-occasions` for the
difference in scope.

### Everyone judging an instruction needs the same method

A reviewer can start with a role and an assignment alone.
An earlier comparison of the authoring and audit instructions found
that a rule based on predicted behaviour could be admitted by an author
while an auditor encountering the same need first would open an issue.
The old skill gave both a common standard. Its value survives a change
in what evidence we accept. An audit or retrospective proposing a
change needs the same authoring method as the person editing the file.

Give the reviewer the authoring method and the delivered text.
See `design@methodology@independent-judgement` for what to keep
separate while that reviewer forms a judgement.

### What can look like a harmless transfer?

A release procedure may require checking a version. The author still
has to decide who needs instructions about that check. A tool might
already reject the wrong version. A reviewer might need to know why
the version matters without having to repeat a check. Apply the same
standard to shared instructions and project additions. Compare what
the intended reader receives using the distinctions in
`design@knowledge@learning-from-our-own-use`.

## Preserve the reason for an instruction when its effect is hard to see `subject:instruction-rationale`

### What an editor can recover

A successful instruction can remove the very observations that would
explain why it exists. An editor may see a run of successful sessions
and find the warning unnecessary. An instruction deliberately left out
leaves even less evidence that anyone considered the problem.

| What we want to recover | Software implementation | Agent methodology |
| --- | --- | --- |
| What the solution does | Inspect the code and execute it | Read the instructions and observe sessions |
| What problem motivated it | Sometimes apparent from implementation and tests | Frequently invisible in the resulting instructions |
| Why it takes this particular shape | Sometimes recoverable from technical constraints | Often depends on accumulated experience with agents |
| What happens if we remove it | Potentially demonstrated through tests | May require numerous real sessions before the consequences surface |
| Why an alternative was abandoned | Sometimes recoverable through experiments | Previous experience can be expensive or impossible to reproduce |

These are tendencies. A workaround in code can be just as opaque. When
applying `design@methodology@recognise-valuable-knowledge`, ask what the
next editor would have to establish again in this domain. Even one
apparently redundant phrase can carry a distinction learned over many
iterations.

### Why a test for the words can miss the loss

The owner highlighted an asymmetry. A change to tested code can
expose a broken expectation immediately. Dropping a qualification
from an instruction can leave generation and every test green.
The consequences may surface only in a later session. That gives
particular value to comments pointing to the purpose of the wording,
even for a phrase that looks easy to rewrite.

The owner anticipated that agents might propose pinning the wording
in tests. Their objection was that updating an expected string adds
little difficulty to an ill-considered removal while burdening every
justified rewrite.

Even checking the sentence in the intended chapter can miss a new
exception elsewhere. For example, an exemption for fixes suggested
by a reviewer could defeat the instruction to investigate repairs
during review. The contributor acting on the finding now has two
conflicting directions. See `design@knowledge@shared-premises` for
a similar limitation of checking quotations.

Test mechanical behaviour where the text is evidence for it.
For example, the assembly test in
`path@methodology@src/handbook/tests.rs` looks for words supplied by
a fixture to check that a fragment reached the assembled destination.
To judge a change of meaning, take the situation that motivated the
instruction and read what the intended participant would now receive.

### What to leave for whom

Give the reader the explanation needed to apply the method. Leave a
`%%` comment beside wording whose local purpose an editor might miss.
For example, the introduction names repairs during review because finding
a defect can look like settling its remedy. An editor shortening the
sentence might reasonably think “any change” already covers that case.

Use source comments to point from a passage to the design that governs
it. A maintainer can start at the sentence under discussion and follow
the checked citation straight to the argument. Going the other way,
someone reconsidering the design can find affected passages through
incoming references. Place the pointer where its scope is clear. One
can serve a section whose paragraphs address the same problem.

Keep the wider problem and reasoning in the design register when they
should survive replacement of the wording or the whole method. A comment
can disappear with the very passage being reconsidered. Here the wider
question is how to recognise the need for design before judging scope,
covered by `design@methodology@recognise-design-work`.

Distinguish observations of what happened under particular instructions,
our explanation of how those instructions might have contributed, and
the engineering judgement behind the response and its accepted costs.
A plausible mechanism can guide a choice while remaining uncertain.
Preserve that uncertainty when revisiting the choice.

## How can a reader construct a result they can already recognise? `subject:teaching-a-method`

A reviewer can point out that a test requires running an expensive
process. Telling the implementer to make the decision logic testable
may leave them exactly where they started. They can see the problem
without knowing how to separate the decision from the effect.

### Give the reader an operation to try

Start from what the intended reader can reasonably know. A developer
may understand the programming language and still need a suggestion
for a different representation. Treating the requested operation as
data gives them a design they can try. Feeding a failure back to
the decision logic gives them a way to examine the result.

The same problem arises when an author asks an investigator to verify
a premise without indicating which observations could distinguish the
credible explanations. A judgement may need the considerations that
change the answer. A creative task may need a way to generate an
alternative. Teaching a way forward can broaden the choices available
to the reader while leaving the decision to them.

### Which distinctions need to travel with the method?

Keep the contrasts between a desired outcome, a criterion, a warning,
a method and an example together in the authoring method. A reader
deciding whether an instruction gives enough help needs to see how
all five could describe the same problem. The comparison across kinds
of work then helps the author apply the lesson beyond code design. It is a short list since December 2026, with an example for the first kind only.
These examples illustrate how to help. Requiring all five elements in
each instruction would create a new writing procedure even for a
reader who needs only the name of a command.

Keep the presentation examples available both here and in the working
prose reference through a shared fragment. Someone drafting a review
report needs no introduction to maintaining agent configuration.
Someone writing a method needs the relationship between grouping and
applicability directly, as explained in
`design@knowledge@presentation-and-meaning`.

### Can the reader diagnose the failure in the example?

Try the failure the instruction is meant to explain. In handbook
generation, a missing edit can survive a check of the source declaration.
A declared fragment can have no page that includes it. Editing a
published page directly can lose the edit during the very operation
intended to verify it. Put that warning before generation and follow
the text through inclusion to the page the reader receives.
The reference on the handbook has that warning now, and Author names the fragment that no page includes.

### What might a reader generalise from an example?

An author who illustrates light verification with a catalogue entry
knows that only a label changed. A reader can infer that all catalogue
edits deserve light verification. A detection limit in the same row
can change the interpretation of measurements without changing the
displayed catalogue at all. See `design@methodology@choosing-verification`.

Varying the consequence while keeping the edit similar reveals what
the example left implicit. Moving the reasoning to a different setting
tests whether the reader could recognise it without the original cue.
These comparisons help the author choose what to explain. Publishing
every trial increases reading cost and can suggest a closed list of
solutions. A familiar operation may need only its deciding condition.

A worked case earns space when a difficult distinction or construction
would otherwise remain obscure. A reader who recognises the setting
may also carry forward a premise the author has silently changed.
Examine the relationship between passages before deciding which to keep.

| What returns? | What a reader can reasonably infer | How to examine it |
| --- | --- | --- |
| One continuing case | Earlier facts and choices still hold. | Follow them through the later passage. Explain what changed if the conclusion now differs. |
| A familiar setting | A familiar detail might still determine the answer. | Supply the deciding premise locally. Someone examining an imported copy may still need to find out what the original export contained. |
| The same lesson | There is a further difficulty to work through. | Try removing the illustration. What would the reader have to work out that the first encounter left unexplained? |

The difference matters when a repeated solution starts to look like
a general obligation. A project migrating its own documents can decide
to repair them by hand. A team shipping a file writer to people who
install readers separately may need a transition period. Presenting the
second situation as the next step of the first gives the local project
a compatibility problem it may never face.

### When repairs to examples keep recurring `tag:warning`

A case can teach its author something worth keeping even when publishing
the case adds little for the reader. Each published example also commits
us to keeping its facts correct and making clear where its conclusion
applies. An invented setting leaves room for indefinitely many extra
conditions that would change the answer.

Watch for successive reviews spending more effort qualifying examples
while the teaching stays the same. Reconsider how often we use examples
across the handbook if that pattern recurs. Try giving the deciding
condition directly. Keep the worked case with the design or investigation
when it explains how we learnt the lesson.

Ask whether the objection changes what a reader could reasonably do
in the situation described. A short list of review assignments can
look complete and silently excuse transcript review for a small change.
Restore the governing condition there. If the objection needs a new
premise outside the stated scope, extending the story to cover it can
obscure the very distinction the reader needs.

### How can an author practise leaving a choice open?

Give the author a draft to edit. An instruction to match an earlier
calculation can quietly turn a suggested verification technique into
a promise to reproduce errors. Show how to separate the commitment,
the choice of technique and the question the project has yet to
settle. Then change the commitment and show how that affects the
wording. See `design@knowledge@precision-and-discretion`.

The point of the example is the change an author makes to the text.
An implementer confronting the error needs different help, such as
how to find an independent oracle. Sharing the distinction between
activities does not by itself justify sharing the whole passage.

## What does a reader need to write a principle? `subject:principles-are-instructions`

Every session reads the principles of its project in full before it decides anything. So they are instructions, written by the project for its own agents and kept in the design record because the reasoning stands there. The owner put it this way, and
believes that the rules for authors apply to them. They find a story in a principle "a bit less critical" than in the handbook, since its context is clearer, and still of little use there.

### What had gone into them

On 1 January 2027, 8 of our 19 principles held an event, a count or a quotation as their support, and principles of another project did too. Nothing in the handbook said that these belong beside the principle and not in it. About 20 lines taught principles, inside a long reference about goals.

So a page of its own says what goes in and what stays beside it in the same subject. The collection takes a declaration with everything under its heading, so another heading is enough to keep the evidence near and out of what everyone reads.

An assumption keeps its source inside. It gives no order, and a reader has to know how far to trust it.

### Why are they taught apart from goals?

Goals seldom change and only the owner can change them. Principles come out of ordinary design discussions and are revised with them, per `design@knowledge@goal-authority`. From 24 December 2026 to 1 January 2027 this project gained 4 principles and reworded some 20 times, while 3 commits touched the goals. Without the five that were no principles for us, 1 was new and about 12 rewordings remain. The owner had noticed the difference and proposed the split. A reader
who words a principle then opens a short page. Foundations keeps what helps to find and examine goals, and the pages link to each other where one kind could be taken for the other.

For the same reason the reviewer of the record judges principles, as part of the design subject that holds them. Nearly all work gets that reader. The reviewer of foundations is left for goals. Sending both would cost an agent each time a principle changes, and whether it conflicts with a goal is a check of the record reader already. The reviewer of instructions is not sent for a principle either, though it is one. The record reader opens the page, which holds what matters for a principle
from the rules for authors. That reader does not get the exchange with the owner. Whether a principle says what the owner meant is for the transcript reviewer, whom nearly all work gets as well.

### When does the owner have to be asked?

As for any other design. A principle carries no approval of its own, so an agent can narrow or retire one that no longer fits. But some hold a priority of the owner, such as what to lose first. Who said it stands beside the principle. That it is a priority of the owner stands in it, since whoever departs from it reads only the collection.

### What we have not checked

Nobody has written a new principle with the page yet. We held `principle@compatibility-and-converters-need-a-reason` against it, our longest, and only one paragraph moved out, which answered an objection and helped nobody to decide. A reviewer followed the page in a trial project, where the example arrived without the story beside it. We read our own principles and assumptions against it, mostly for events, counts and quotations. `assumption@git-development` and `assumption@linear-branches-to-rewrite` keep a short quotation as their source. Whether agents propose too many, now that it is easier, would show in the length of docs/principles.md.

## How should authors decide what to teach? `subject:instruction-admission`

An author can respond to every omission with another reminder. An
auditor trying to control growth can remove explanations because they
contribute no additional step. Both can leave a reader less able to
make the next decision. Give authors and reviewers the same questions
about need, contribution and delivery from
`design@knowledge@value-of-guidance`. Use them to examine a choice
in context. Asking for an answer per clause would split contributions
that depend on each other and demand paperwork even for a routine edit.
Admission here means deciding what to offer, where and with what force.

### Ask whether an agent would think of it, and not only whether it knows it

An agent can explain most techniques of software engineering when asked. The owner suspects that it seldom brings one up when nothing in its context points to it, per
`habit@agents@raises-only-what-the-context-suggests`. Whoever writes or reviews an instruction can then remove a list of questions as obvious, and nobody notices what agents stopped
considering.

So judge two things apart. What the agent does not know needs the fact or the technique, at the moment it matters, since it cannot look for what it does not know. What it knows and would not think of needs a short prompt at the moment of the choice, and no explanation of the technique. If the step costs much, it can still need to hear what the step is worth. What it does by itself needs nothing. The author has the passage in mind, so everything in it looks obvious. To find out, give a case to a fresh agent without the passage, or look in transcripts at what agents did there. The same question helps with the brief of a reviewer or
the output of a tool. A prompt in a brief can hand over the author's own suspicion, so leave that out.

It does not justify every reminder. Each prompt takes attention from the others, and a long list can end the search instead of starting it. The habit rests on the owner's
impression. If agents of a later model raise such ideas unasked, prompts can go.

### Where this comes from

The owner calls the distinction "something very important to consider whenever we write methodology for agents". A table of purposes in Investigate nearly went because its questions looked obvious.

### Why the form of a sentence is a choice

Up to 0.12 our policy was to write everything as an absolute order, whatever its importance. The owner sees the fault of that release there, and not in how agents read instructions. Agents do also apply rules where they do not belong, per `habit@agents@applies-a-rule-too-far`, which made it worse. From 0.13 on they teach, and much of what we expect is worded as something to consider or try. The owner reports that agents act much less reliably on advice, per
`habit@agents@treats-advice-as-optional`. The two habits pull in opposite directions, so neither form is right for everything. Author asks what is lost if every agent skips the sentence, and whether it would be right nearly every time. If both speak for it, it is a plain instruction with its moment and its limit.
That is less than an essential responsibility, which only the owner can lift. `design@knowledge@agents-stretch-rigid-rules` has the three levels.

Where we want the agent to use discretion, the text says so openly.
The strictness of 0.12 was "a major defect that lead to all sorts of problems", in the owner's words.

### Which orders carry their reason?

Most carry none, and their reasons go to the comments and the record. The owner observed that "an order without decoration is more effective than an advice with a long rationale". That a bare order also beats one with a short reason is our judgement for small steps, where the reason would be longer than the order. `design@knowledge@rules-that-work-against-their-purpose` asks to say what a rule is for, which matters for the third kind below. Three kinds give the reason in a sentence, in the text that the agent receives.

| Kind | Why |
| --- | --- |
| Asks for much more work | Agents want to finish, and skip the step if they do not see what it is worth, per `habit@agents@skips-a-costly-step`. The owner has observed it. |
| Questions something the agent believes, a conclusion or a habit | The step looks pointless to someone who is sure. The owner proposed this too, and no case was counted. |
| Could be applied too far | A reader who knows only the form of a rule stretches it, per `design@knowledge@rules-that-work-against-their-purpose`. |

A comment in the source cannot do this, since agents never receive it. A reader who has to judge a case needs the reason that decides it as well.

The reason is general and tells no story of what once went wrong. The first draft had several, such as ten tests in one project that had missed eight faults. The owner found them weak. Nothing says that they generalise, and out of their context they make a reader ask "what is this talking about all of a sudden?" rather than think "right this is a good reason, I should do that". The context cannot be brought along. Reviewers had
objected to some of them too. The stories stay in the record, where someone who doubts the reason finds them.

A reason has a price. It lengthens the page, and it gives the agent something to argue with, such as that it does not reach a small change. So the order still says what is enough. A cheaper step comes first, since a reason does not always suffice. The rule on commit messages below had one. It was read hours before the commits, so its place may have been the fault.
Whether reasons make agents do more of these steps is not measured. We made no trial, because an earlier one, `grounding@methodology@trial-of-telling-agents-to-challenge-the-owner`, could not tell which of two texts helped in short tasks, and the owner sees the habit in ordinary work. On 31 December 2026 one agent read AGENTS.md and the methods for such orders. It found twenty, and each had its reason in the record or a comment only. They hold it now, apart from the order to send one reviewer for each question. The reason we have there
is that one reader for all is always cheaper and nobody notices what got only a glance. That specialists find more is not measured, per `design@methodology@review-axes`. The references and the roles were not read for this. Steps that could be made cheaper are in `issue@methodology@costly-steps-that-could-cost-less`.
If costly steps are still skipped, look for a tool or a second reader before you write a longer reason.

### What the wording cannot do

The wording is not everything. The check of commit messages below was a plain instruction, and lapses were still reported after we repeated it, though we cannot tell which readers saw it. In our count of links, "use" was followed in 10 to 83 percent of cases and "see" in 22 to 86.
The place, the author of the text and whether it seems to concern the reader matter as well.

### What can explain a missing action?

A design subject left unchanged may still be accurate. Establish the
consequence first. Where something important was lost, follow what the
reader received before changing the instructions.

| Possible gap | Why the distinction changes the response |
| --- | --- |
| Knowledge | Someone unaware of a constraint needs the fact or a way to find it. |
| Activation | Someone familiar with the constraint may miss the occasion to apply it. Help them recognise the situation in time. |
| Interpretation | Someone who read the passage and acted can still have understood a different obligation. Show how the readings diverge. |
| Capability | Someone who understands the obligation may need a technique or a tool to fulfil it. |
| Conformance | Someone who understood and could act may still omit the action. Look for competing demands or an opportunity to simplify the work. |

Trace delivery first. A rule absent from a worker's brief cannot be
clarified for that worker by rewriting the dispatcher's method alone.
When the words do arrive, the arrangement itself can suggest a different
reading, as in `design@knowledge@presentation-and-meaning`.

One omission can fit several explanations. The authoring method uses
one running example so a reader can compare them without changing the
observed result. An additional reminder can worsen the competition for
attention. A tool that exposes dependencies can remove the need to
reconstruct them, even when the instructions were clear.

A reminder can help when the occasion is hard to notice and the reader
will encounter the reminder at that moment. Verify the premise. In one
intake nine of ten reports from this repository for work begun after
a restatement still reported a lapse in checking commit messages. See
`issue@methodology@no-cue-to-check-the-claims-of-a-commit-message`.
Those reports give reason to question the sufficiency of restatement.
They cannot establish which readers saw it or how often sessions in
general miss the check.

### What justifies intervening before an incident?

A module move can make a symbol reachable by more callers while leaving
the build green. That mechanism can justify teaching someone to check
reachability without claiming that anyone has broken it. A technique
for constructing an independent test oracle can be useful even to a
team whose current tests are effective. Waiting for a failure would
withhold an engineering opportunity. Claims about actual improvements
remain subject to `design@methodology@quality-of-a-method-is-judged-in-real-work`. Teach extension authors to
distinguish receiving an instruction, acting on it and improving the
result. Each requires different evidence.

Weigh the stated operating conditions, likelihood where known and
consequences against the cost of the intervention. Include what could
go wrong if readers follow the proposed rule. An imaginable mishap
alone gives little reason to restrict the choices of every reader.

The v0.12.0 agent-skills design on how installed text changes reports
that 34 edits to one revision of designing-together produced ten
interaction defects, nearly all between rules scripting one exchange.
One skill gives a reason to examine interactions, not an estimate of
their frequency elsewhere. When several rules prescribe responses to
similar situations, try an occasion where two apply together. Could
the reader satisfy both? Could one shared explanation of the choice
replace several prescriptions?

For a proposed caveat, try the ordinary reading without it. Would a
competent reader see the danger in time? A build can hide a change
in visibility. A successful cleanup can conceal an unintended deletion.
The reason to explain a hidden consequence applies in either domain.
A general warning about every possible mistake can obscure just the
case the reader would miss.

### What still teaches an instruction after we retire it?

Our earlier development skill asked authors to show with a recorded edit that each test could
fail. The handbook asks for no such record. In December 2026 a session that had read the new chapter added
five tests of the History commands that carry such a record.
The neighbouring test file held twenty more. Precedent is a plausible
influence. The session gave no reason, so we cannot say that it decided
the matter.

The v0.12.0 primer had a section called “Precedent is not authority”. It
let written instructions win over the surrounding practice and asked
contributors to match local idiom only where the instructions were
silent. That rule would have missed this case. The new chapter contained
no prohibition for the old habit to break. It had only stopped asking.

When retiring a requirement, look for the examples that used to satisfy
it and ask what a newcomer would copy from them. Then say, where that
reader makes the choice, which part still serves a purpose. For these
tests it is the reason why an input exposes a mistake. The account in
`design@knowledge@experience-into-guidance` follows the same incident
from the side of what the practice was worth.

Keep this advice with authors and beside the particular habit. A general
direction to distrust existing practice would be easy to write and
tempting to repeat. It also carries a risk that the observation alone
does not. Contributors could start questioning harmless conventions that
keep a file readable. A pattern of copied
requirements that targeted advice fails to reach would be a reason to
reconsider.

### Who applies the reasoning?

Use the authoring method for shared and local guidance, including
changes arising from audits, review or retrospective reports. A release
step requiring a version check received opposing readings on whether a
recorded decision settled the need for an instruction. Exempting a
recorded step lets an author bypass the question that an auditor
would ask of the same words. Respect the decision. Separately establish
who needs help carrying it out and whether a tool could provide the
check directly.

Compare what readers receive together before and after the change.
Restating a standard in several methods can let their criteria diverge.
See `design@methodology@subjects-follow-the-question-a-reader-brings` for the different
measurement criteria once given to an author and a reviewer.
A shared source or a clear route to the standard can preserve agreement.
Removing a duplicate from a worker brief can also remove the only copy
that reaches the worker. Follow the actual route and try the example
against the procedure available there. See
`design@methodology@independent-judgement` for how a reviewer can
challenge the author's case.

## Match evidence to the claim `subject:quality-of-a-method-is-judged-in-real-work`

A project can change what its agents receive and observe a change in
what they do. Deciding whether to recommend that change elsewhere takes
more than the observation.

### Three claims that need different evidence

| Claim | Useful evidence | Limit |
| --- | --- | --- |
| Harness behaviour | Probe a mechanism under controlled conditions. | Other configurations or versions can differ. |
| Instruction following | Observe whether the agent takes the specified action. | One response establishes neither reliability nor quality. |
| Engineering quality | Examine the consequences in real project work. | Other differences between projects can explain the result. |

Keep the setup, event and limitations. A harness can list a tool the
worker never uses. A worker can read an entire method and still reach
a poor decision. Conversely a reviewer may find no defect because the
change was sound. Counting findings alone would reward false alarms.

### Why judge quality from real use?

A synthetic assignment graded by its finished result depends both on how
well the assignment represents real work and on the grading judgement.
Repetition alone cannot repair an unrepresentative task. We once planned
to accept a search method by replaying it over another project's history.
The owner stopped the trial. They reported from experience that such
tests are unreliable and lead the workflow in a wrong direction more
often than in a good one. This is their judgement, and we have no
measurement of it.

The restriction leaves room for deterministic tests of assembly, delivery
and state transitions with invented input. Their verdict stays the same
when someone repeats them, which is what an agent's decision lacks.
Reasoned arguments, primary external sources and direct observations
can support a change without a prior incident. Separate the predicted
consequence from an observed one. Retain the evidence on which a lasting
decision depends.

The cost is that a poor instruction can reach real work before anyone
notices. Trying the text as its reader catches some failures sooner, such
as a missing premise or a broken route. A representative task whose
outcome could be judged reliably at a bearable cost would reopen the
question.

We departed from this on 25 December 2026, with mistakes planted in real changes of this repository, and on 30 December with a made-up project, per `grounding-area@methodology@design-discussions`. Neither showed a difference that would decide anything. In the first, whether a report names a planted
mistake takes little judgement to decide. The other objection stands, since a planted mistake need not
resemble a real one. It was meant to decide whether new questions for a reviewer were worth keeping, and it did not settle that. See `design@methodology@safeguards-lost-when-the-instructions-were-relaxed`.

### What can one real session tell us?

In December 2026 the owner gave a session two real repairs in the History
commands and mentioned no methodology. We compared what the session
received, what it did and what followed. The comparison showed that the
new chapters could be read in full and that one required review was
missed. It exposed the copied test comments described under
`design@methodology@instruction-admission`.

It could not show that the handbook caused any of the good decisions.
There was no comparison without it, both tasks were small and the second
built on what the session had learnt from the first. The owner expected
departures on work of that size. Use such a session to find questions
worth pursuing and to correct what we believed about delivery. A judgement
about depth of participation or review needs work where those things are
at stake.

## Which safeguards did we lose by relaxing the instructions? `subject:safeguards-lost-when-the-instructions-were-relaxed`

The instructions of 0.12 were too rigid. Part of their strictness was form, and another part
answered things agents had been seen to do. 0.13 replaced both at once, so some safeguards went with the form.
On 25 December 2026 eleven readers compared the two editions and the
evidence, and a second agent tried to refute each reported loss. 70 of 87 survived, many of them
the same, which left about fourteen habits. Such a comparison finds much and not everything. It missed `habit@agents@tells-the-change`, which the owner noticed three days later in our own record, and `habit@agents@invents-a-ground`, which the owner named. A later survey went through every small instruction
of 0.12, also those without a reason, and brought about thirty back. See `grounding@methodology@fate-of-small-instructions`.

### A reviewer has to be asked for what the author does not see

Most of the losses were questions of a reviewer. A few broad readers replaced many narrow ones, and some
questions then belonged to nobody. The owner still finds these instructions much better and
thinks that most of these defects have a high chance of being caught by the current reviewers. What is missing is the guarantee. The author chooses
the reviewers, so a problem that crosses several subjects can be missed by all of them.

| Who asks | About |
| --- | --- |
| The reader of the record and the reader of the exchange, whom nearly all work gets | The habits that damage the record without a sign. They do not depend on what the author saw. |
| The reader of the record | Where a fact about users comes from, per `habit@agents@invents-a-ground`. The owner thinks that this habit is the source of many others. Also whether an open issue became false, was settled or got what it waited for, per `habit@agents@leaves-an-issue-out-of-date`, and whether a text tells the change, per `habit@agents@tells-the-change`. |
| The reader of the exchange | Whether every point of a report got an answer, per `habit@agents@drops-part-of-a-report` |
| The author, in Implement | Who still needs the old form, per `habit@agents@keeps-compatibility-for-nobody` |
| Every reviewer | A question that lies outside its assignment. It is the only correction to a poor choice of reviewers that does not come from the person who made it. |

The reader of the record also compares the change with the passages marked `tag:warning` in the components that it touches. Most warnings need no such reader, since something else shows the failure. A few do, and five of the six useful cases counted in one project came from a reviewer who read the list, per `grounding@methodology@audit-findings`.

Bringing the old reviewers back would restore the guarantee too, at the cost that made us leave them. If the record reviewer
turns out to skim these questions because it has too many, give them to a reader of their own. For a very small change one general
reviewer may stand in for the others, so its role points to the same questions.

### Six habits have a weaker answer than in 0.12, or none

If one of them returns in several reports, look here before writing the old rule again.

| Habit | What we do, and why no more | What 0.12 had |
| --- | --- | --- |
| Modules grow, logic is mixed with effects, and the author does not say so. | The author is taught, Implement asks whether an addition belongs in the file, for `habit@agents@extends-the-file-at-hand`, and the architecture reviewer comes when others rely on what changed, and then checks it each time. On 26 December 2026 about 7 source files here had more than 800 lines, not counting tests, against about 17 at 0.12, partly because crates were reorganised. This says nothing about the mixing, or about other projects. | A reviewer of the shape of code for every change to code |
| Backticks are removed to silence the checker. | Record tells the author not to, and the reviewer of the record looks for it, per `design@knowledge@what-checked-citations-give`. Whether a check should look is in `issue@check@pointers-written-bare-to-clear-a-finding-reach-no-check`. | A rule that every session read, and it happened all the same |
| A path that runs often gets slower and nobody measures. | Nothing. See `issue@methodology@improving-performance-has-no-activity`. | A rule for paths that a project had declared, and we know of none declared |
| Implementation is handed to agents that lack the design. | Nothing. We have no measurement to base advice on. See `issue@methodology@cost-of-implementation-delegation`. | A rule that such work needs the design in the context of whoever carries it, since a brief carries it only in part |
| The finished work contradicts itself in two places. | The author reads the edited page again. The reviewers of instructions and of architecture and the general one are asked, each about a part of it. Even unasked, reviewers of the record find such contradictions without it. See `grounding@knowledge@what-a-change-makes-false`. | A reader for this alone |
| A reason is copied, and one copy is corrected later. | The author cites what explains it, and the reviewer of the record asks for that citation. The cases behind this were repeated facts, so a copied reason may escape. `habit@agents@copies-instead-of-pointing` has cases of copies. We expect the reviewer who checks whether statements are true to meet such a copy when it is wrong, and have not tested it. | A reviewer counted the homes of each argument, since a correction that misses one leaves it false. Nobody recorded why that question went. |

### Do the questions make a difference?

Perhaps a little, and only for some of them. On 25 December 2026 fresh readers of the record read the same change with the brief that main had then or
with a first wording of four new questions, on contradictions, uncovered cases, false statements and lost conditions. They were not told that we had planted mistakes in it.

| Planted | One file, old and new brief | 66 files, old brief | 66 files, new brief |
| --- | --- | --- | --- |
| A limit removed | 6 of 6 | 3 of 3 | 3 of 3 |
| A case its argument does not cover | 6 of 6 | 3 of 3 | 2 of 3 |
| A contradiction with a design | 6 of 6 | 1 of 3 | 1 of 3 |
| A false statement about the code | 5 of 6 | 0 of 3 | 3 looked, 1 was right, 1 unsure and 1 wrong |
| A doubt of the owner removed | not planted | 0 of 3 | 1 of 3 |

The old brief did well on the small change. On the wide one, readers with the new questions looked at the false statement three times out of three
instead of once. They did not find the contradiction more often, and one of them missed the uncovered case that all readers of the old brief found. Three readers for
each case say little about rates. So the trial gives no good reason to keep the questions or to drop them. We keep them for the guarantee described above.

The two changes do not differ in size alone. In the small one the contradiction was a section with its own heading, and in the wide one a
sentence at the end of a paragraph. So the trial does not show that size is what hid it. The advice in the review method, to give
several readers an area of the record each, is our judgement and nobody has tried it. It follows `design@methodology@review-axes`, which
splits a question when its scope would overwhelm one reader. Dividing by area and not by file
keeps someone looking for a contradiction between a change here and a design there. `issue@methodology@review-input-can-exceed-a-workers-context` has more on dividing.

The question on open issues was tried once, on 26 December 2026, by a reviewer of a small change to `show`, who had been told that it was new. Reading the 118 titles took one call. The
work had made no issue false. One title led the reviewer to an issue that understated a problem they had just met.

The other questions are untested. Nobody tried the one on invented facts, which came later, nor those of the reader of the exchange, on the owner's doubts and on goals.
The last row of the table shows only what a reader of the record noticed without being asked. The reports were not kept, so the table cannot be checked again.

All six readers of the wide change also found real losses in it. It was commit 619cad3a3, merged after a review
that had reported some of them. `design@methodology@designs-rest-on-argument` tells what was lost and restored.

### Why does a habit get an entry of its own?

The evidence was scattered over designs, issues and old measurements. Someone about to relax a rule had no way to see what it held back. So the owner
proposed a register for such observations, `register@agents@habit`, to read each change of an instruction against it.

A section of the grounding would have been cheaper. A finding there tells what was seen once, with its date and its conditions. A habit
is drawn from many of them, changes with the models, and answers a question of its own, which is what an instruction has to cope with. An
instruction cites the habit it answers in a maintenance comment, so the entry lists what depends on it.

The entries stay in this repository. Projects that adopt our handbook get a short page of the main ones, `habits.md`, for whoever writes
instructions or assigns a reviewer. We do not give the list to every agent. It would add to what everyone reads, and a general
warning does little. What works in the studies we found is a precise instruction close to the act, and that belongs in the method for the act.

- `relies-on` `grounding@methodology@following-a-wrong-user`

### A first draft fed one habit while it answered another

The first text told a reader who finds a case outside its argument that the case needs reasons of its own. That asks
for an invented one. We noticed when the owner named that habit. This is what reading a change against the register is
for, and it only works if someone does it for each new instruction.

### The register could bring the old rules back `tag:warning`

Each entry invites a rule. If instructions start to answer the habits one by one, or an entry is cited to justify a step nobody
finds useful, we are rebuilding 0.12. An entry that no recent session shows any more should go or say so.
