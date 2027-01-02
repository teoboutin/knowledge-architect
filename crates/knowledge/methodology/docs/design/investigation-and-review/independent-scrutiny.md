# Independent scrutiny

## Why does each question get its own reviewer? `subject:each-review-question-gets-its-own-reader`

### Two sound readings can miss the same thing

A plan can be actionable and faithful to a discussion in which
everyone overlooked the same operating assumption. A cold reading asks
whether someone can act from the plan. A comparison with the discussion
asks whether the plan conveys what was settled. Both can succeed while
the standing record holds a constraint that neither reader was asked to
look for.

Choose complementary questions before deciding how many readers to
involve. Our earlier list of review axes grew by one after each failure,
which made the number of readers a result of our history. Some questions also
need separate readers because answering one spoils the other. Supplying the settled answers to
the cold reader defeats the first question above, while a comparison with
the standing record leaves that reader's independence from the discussion
intact.

Check both whether the work respects the knowledge it used and what
material it missed. The size of a result is a poor guide to the questions
it needs. An issue alone can embody a design choice, and the exchange that
produced it may need a reader even though nothing else changed.

### One general reader is always the cheaper choice

Release 0.12 sent an agent for each axis that applied. While preparing 0.13 we let one general reviewer take several questions if the
author thought that reader could look closely. The author alone judged that, told nobody, and it was always the cheaper choice.

In that session the large pieces still got several specialists. Four of the improvements that followed got one general reader each for code, record and effects on users.
The fitness and architecture reviewers had read the plan and never saw any finished work, although one improvement changed exit codes.
That left too much to the agent, so the rule is stricter now. The owner finds the quota well spent on it.
We have not measured whether a general reader finds less.

The general reviewer is meant for very small changes. We found no definition of very small that holds, so the method gives an example on each side and says to send the
specialists in doubt. We had proposed that the main specialist could also take a question the change barely touches, if the session told
the owner. Without that exception a small fix can get readers with almost nothing to examine. The owner preferred the stricter version at that cost, and confirmed it when asked whether the
exception should stay. It stands until something new separates the two. We add that the exception would have left it to the author to judge what "barely touches" means.

### What readers learn of each other

Reviewers do not see each other's findings, because those who share a list "converge on it", as the 0.12 skill said. The transcript reviewer is the exception and goes last,
since only that reader sees whether the findings were acted on. We had dropped this order by oversight, and a reader of the record found it in 0.12.

A look at how the parts fit is due when different readers examined different parts. If each of them read the whole change, a further reader would mostly repeat their questions.

### What it costs

A reader for each question costs more agents on each contribution, about four for an ordinary fix. Claude Code runs them together. Codex takes three at once by default, so some wait. Reports that repeat each other, or readers with nothing to examine, would be a reason to look again. What made reviews costly before was their findings, per `design@methodology@a-finding-says-what-acting-on-it-costs`.

### Nearly all work needs the readers of the record and of the transcript

When the review of the record was discussed, the owner called it "specifically important for the quality and completeness and reachability of the record, which is itself important for
multiple of our goals". An example supports this. The change that lets a clone without a default branch use `main` of `origin` edited no record, and the design on creating projects then missed a
step and its reason. We first asked for a record reader only when a design, a finding or an issue was edited. If the code changed and nobody updated the record, nobody was asked what
was missing. The question now covers what a contributor needs to know, whether or not a record was edited.

The method expects a record review for nearly all work, and a transcript review too, since no other reader can see what the work forgot or overstated from the
exchange, per `design@methodology@check-the-account-the-owner-received`. How much work needs them is an estimate. In December 2026 the owner thought both "probably nearly
required" for every piece of work, and we have not measured it. A session that leaves one out says why. A rule without exception would send readers to fixes with almost
nothing to examine, and nobody has compared the two.

### When one question needs several readers

One question can need several readers too. Split it when the scope would
overwhelm one of them or a second route can challenge a shared assumption.

## What does a specialised reviewer look for? `subject:what-a-specialist-reviewer-looks-for`

### What warrants a specialised reviewer?

Different questions can lead capable readers to repeat the same
investigation. Teach each role how to expose a consequential shortcoming
that its reader might otherwise overlook. Give authors and reviewers the
same standards. Keep common review responsibilities in the shared brief.

Offer techniques and examples as choices. Requiring an attempt from every row can
make reviewers seek attacks that fill the report even after they have
ceased to shed light on a consequential risk. Only the few named checks are asked for each
time, per `design@methodology@levels-in-a-reviewer-role`.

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

### How the record uses the model

Ask the knowledge reviewer explicitly to examine how the record uses
the model. A reader who follows every reference by hand can recover
the whole argument while missing what an ordinary lookup leaves out.
In the first grounding migration, the Transcript argument for reading
local Codex events cited the comparison. A reader opening the argument
could miss that it concerned one installation. Declaring reliance makes
that qualification visible. See `design@query@limits-of-direct-premises`
for how the lookup and a worker assignment deliver it.

A general reader can meet a change to the record in a very small change.
Point them to the same guidance, so that they judge by the same standard.

The same comparison illustrates `design@knowledge@grounding-subjects`.
Declaring reliance there would make a change in one installation look
like grounds to reconsider why we give evidence an address. Review
both omissions and overstatement against what the recording method
teaches. The earlier decision reviewer explicitly examined placement
and splits. Requiring a finding for every unused feature could recreate
the disputes over divisions described in `design@knowledge@design-subjects`.
Judge what a reader could miss or infer incorrectly.

### Fitness and architecture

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

### May roles be merged or dropped?

On 22 December 2026 we proposed to reduce the reviewer roles, since some had seen no use. The owner found all of them valuable and saw that some might need merging. "Their existence and
independence were extensively discussed and designed. Do not change them on a whim." They put the lack of use down to the roles being new and to instructions
that did not say well when to use each. So look for that first. See `design@methodology@lack-of-use-does-not-justify-removal`.

## How can a reviewer get beyond initial agreement? `subject:reviewers-ask-how-success-could-hide-a-failure`

### Ask how success could hide a failure

An author and a reviewer can share a blind spot even if they work
separately. Repeating the author's checks gives them a particularly
good chance of doing so. Ask how the most convincing evidence of
success could coexist with a consequential failure. This gives
reviewers a way to start even when the change looks right.

For example, the links from a plan can all resolve to the right
reports while a contributor cannot tell which findings apply to the
current proposal. Reconstructing every verdict could fix the ambiguity
at the cost of making people reluctant to save any reports.

### The tests of an author can share the mistake

The tests of an author can contain the coincidence that hides a mistake.
In December 2026 a session made `squash-scattered` refuse a fold whose
joined message would be misread under its target's encoding. In the
author's fixtures the first commit of the range was also the target, and
each fixup named its final target directly. A reviewer separated those
identities and altered the code to confuse them. The existing tests still
passed. One of the altered versions recreated the corruption the change
was meant to prevent. The production code was right, and nothing in the
suite would have noticed if a later edit had made it wrong.

That reviewer also followed the advice the change gave to a caller. The
design said a refused automatic fixup had to be repaired by hand. Naming
the commits, with a UTF-8 commit as the anchor and a message file, worked.
Confirming that the command refused would have left the false advice
standing. When a result tells someone what to do next, try doing it.

### What the roles teach of this

The shared part of the roles gives ways to do this. The first two, using the result for real and searching every place of one kind, are what led to most unexpected findings, per
`grounding@methodology@how-reviewers-use-their-role`. Keep the one that questions the expectation itself, so that a reviewer can question
a costly rule while still assessing conformance to it.

A plausible failure can disappear on following it to the caller.
Have reviewers investigate their own findings before presenting them
as defects. Preserve important doubts they could not resolve. Ask
what meaningful challenges the work withstood so the caller can
distinguish initial agreement from examined confidence. An inventory
of every attempted check would give little insight into their value.

## When is an independent derivation worth its cost? `subject:derive-the-answer-before-seeing-ours`

### What starting from the rule shows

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

### Asking for the order does not show that it happened

Asking for that order does not show that it happened. The reviewer of the
fold described in `design@methodology@reviewers-ask-how-success-could-hide-a-failure` was asked to derive risky cases before opening the
code, and reported doing so. The first list visible in its transcript
comes after it had read the implementation, and the faults are expressed
in the implementation's terms. The findings stand on their own evidence.
We cannot credit them to the ordering. Where a conclusion depends on the
order, ask the reader to save the expected cases before looking.

### When the project follows an outside source

A project can claim conformance to a standard or fidelity to a
scientific algorithm. Establish the claimed relationship first so
the reader knows which part of the source applies. Derive expectations
before reading the project's detailed interpretation, then account for
authorised departures. This comparison can expose a mistranslation.
It cannot establish the mathematical soundness of the source itself.
That question calls for relevant expertise and a separate assessment
which a project can teach in its own reviewer role.

## Why does a finding say what acting on it costs? `subject:a-finding-says-what-acting-on-it-costs`

### The findings, and not the number of readers

Reviews had grown costly under 0.12. The owner did not find the number of reviewers excessive, and finds specialists "overall much better at reviewing".

> The real cost of the old reviewers was more in how they performed review and returned findings that tended to manufacture records or over invest in code
> robustness.

See also `design@methodology@adverse-conditions` for a case where review after review added checks.

### A finding comes with its cost

The shared brief asks a reviewer to say what acting on a finding would cost, and lets them report what the project could do without. A first draft told them to leave costly findings out.
The owner corrected it: such a finding "should still get returned", with its cost. Otherwise the reviewer decides alone what the caller never hears of. The session that receives
a finding owes it a judgement and not a change. More specialists make this more important. If reviews
again lead to guards and entries that nobody needs, look at these two passages of the brief before reducing the number of readers.

### A finding needs no remedy

Aim for constructive findings. Identifying a conflict the owner needs
to resolve can change a decision even when the reviewer cannot propose
a remedy. Requiring a solution could suppress the finding or invite
premature design. Conversely, observing an unused suggestion gives the
caller little to act on without showing its consequence. Participation
or verification can itself be promised. Its absence can matter even
when the product works.

## Why do reviewers look for evidence themselves? `subject:reviewers-look-for-evidence-themselves`

### Whoever supplies the evidence chooses what can be questioned

Let reviewers explore files, history and evidence themselves. When each
lookup went through the main session, one reviewer exhausted its attempts
asking for evidence. Another received only the combined patch and could
not verify attribution across commits. The author then chooses what can be
questioned, and a reviewer less able than the author can do little more
than check the author's account.

Say what the available evidence cannot settle. A passing test today does
not establish that an earlier run happened.

### Routine checks stay with the implementer

Leave routine checks with the implementer. Their result is the same
whoever runs them, and a reviewer's attention is better spent on judgement
and exploration. Reviewers choose focused experiments. An expensive
workspace run needs a reason, and a reviewer leaves further dispatch to its caller.

## Which parts of a reviewer's role bind the reader? `subject:levels-in-a-reviewer-role`

A review has two tasks that pull apart. Some mistakes come back so often that someone should look for each of them every time. Others depend on what this work means and does, and nobody can list
them. A role that states both in the same tone leaves the reader to guess which is which. Readers do drop orders without saying so, per `grounding@methodology@how-reviewers-use-their-role`, though we do not know that the tone is why.

So a role uses the three levels of `design@knowledge@how-much-authority-to-give-an-instruction`, each under a heading of its own.

| Part | Level | Holds |
| --- | --- | --- |
| Essential responsibilities | Essential, and the same for every reviewer | How to conduct a review. A report without findings looks the same whether or not anyone looked, so here the process matters in itself. |
| Start here, and Check each time | Plain | The order of reading, and the likely mistakes that we can name |
| Where to look further | Guidance | Questions, techniques and examples |

What concerns the report has one place, and so has what keeps others' work safe.

### What earns a place among the checks?

**A likely mistake that we can name beforehand.** The owner gave this criterion. We add that the reader needs something to look at. "The design may be too complex" is likely and has a name, but it only asks for an opinion.
"Likely" means that we saw it happen, or have a good reason to expect it in most work of that kind. Everything else is guidance.

Without that brake the register of habits would fill the roles, since each entry could ask for a check. That is what `design@methodology@safeguards-lost-when-the-instructions-were-relaxed` warns of.

### Why is looking further essential?

A list of orders invites the reader to stop at its end, and agents tend to take what is worded as advice for optional. So it binds that the reader goes on, and how is guidance.
Readers went further before anyone made it essential, so we do not know that the list would have stopped them.

### Why does each check get a line in the report?

Otherwise a skipped check leaves no sign. The owner was "a bit doubtful", and wants it only "with the limits properly stated so it does not devolve" into the forms of 0.12. So only the checks get a line, "nothing found" is a good result, and the guidance asks for none.
Naming only the skipped checks would be lighter, but a reader who forgot one would not name it. The order of reading gets a line too, since readers drop it more than anything else.

A line shows that the reader says it looked. It does not show that the review was good, or what it missed. Do not count lines or compare reviews by them. The owner had put it this way about reports on lapses, that they
"can only ever report lapses that were caught at review time in any case, which is biased data of little use".

### Why does the caller pass on no questions?

The caller is the author. The owner calls it "a significant issue we had introduced earlier" that the questions which the work raises reached the reviewer in the assignment, since "this amounts pretty much to the implementer deciding on what is likely to be wrong", which is where
they are likely to be wrong themselves. We extended this to pointing at a place. The caller does know what will rest on the work, and says so where the project does not show it, but as a fact and not as a place to look.

So the caller writes what the role cannot know, and the reader chooses at most three questions of its own to follow to the root. A question of the owner, one of another reader and a task that a method gives to the reader do not come from the author's guess, so they are passed on. An author still chooses which reviewers to send. The two that nearly all work gets do not depend on that choice.

This may cost something. In our count most findings answered the assignment, and one matter was hardly ever reported unless the caller asked. In a small trial, five of six readers found the known defect without a question, per `grounding@methodology@trials-of-reviewer-roles`. The owner also felt that the named questions led to deeper review and to more findings on root causes and architecture, "but I can't say for certain on this, so I'd lean to removing this for now and observe before reintroducing". See `issue@methodology@do-reviews-lose-depth-without-questions`.

An investigator is different. Its caller needs an answer, so it has to name the question.

### Why does "no harm" need support?

A reader can choose the right question and settle it by reading. One did in the trial, and answered that there was no harm where the others lost a file by trying. So the roles ask for the worst case to be built and run, or for the
answer to say that it was only read. We saw no sign that this rule helps, since a reader without it found the defect too. It costs little where there is nothing to run.

- `relies-on` `grounding@methodology@how-reviewers-use-their-role`
  It shows which orders readers drop, and what they find outside the lists.
- `relies-on` `design@knowledge@how-much-authority-to-give-an-instruction`

## When can scrutiny still change the direction? `subject:early-scrutiny`

### What waiting until integration costs

If review waits until integration, a poor premise may already have
shaped the whole implementation. A reviewer can challenge the model of
the data while the first caller is taking shape. The same finding made
after five callers exist competes with the cost of changing them.

The owner observed that prescribing review at integration encouraged
treating it as the only occasion for scrutiny. Wanting earlier feedback
then encouraged separately mergeable slices, sometimes with little
justification for their order. This experience suggests a risk when
teaching other projects how to plan. It does not establish how often
it occurs elsewhere.

### Why offer the occasion without requiring it?

Teach dispatchers to identify a consequential choice, the evidence
a reader would need to challenge it and when the answer could still
change the work. Point to review during design as well, so that a
contributor without a plan can recognise the opportunity.

Leave the timing to the circumstances. The root introduction recommends early
scrutiny beside the essential responsibility of review, and leaves it to the reader except for a plan that the owner chose. Making it a duty at each
consequential choice could turn an iterative discussion into a succession
of mandatory dispatches. The accepted cost is that a contributor can pass
over a useful occasion. Choices found wrong at integration that a reader
could have challenged from a sketch would be a reason to reconsider.

The instructions single out three moments. One is a plan, before anyone builds on it. The owner asked for this, and a fault found there costs
least to repair. When a discussion closes, the agent says whether it would write a plan first, and the owner decides. A plan chosen so is reviewed, since they see little point in one that is not. For other plans a review is strong advice and no duty. That holds too when another agent carries out the plan on the same branch. A plan merged on its own is the work itself and gets its review.

For what the project knows already, Plan sends the reader of the record. That role starts from the designs and not from the plan, so it can meet the one that the author overlooked, and it opens the source of what the plan says about the code. The fitness reader comes as well when users are affected.

The second is narrower. If a plan depends on having found every user of something, and nothing else would show a missed one, Plan orders its author to have that list challenged, and Investigate asks the same of whoever makes such a choice without a plan, for the reasons in
`design@methodology@a-second-reader-looks-for-missed-users`. It is a plain instruction and no essential responsibility.

The third is a design that the owner left to the agent. A choice that would be costly to undo gets a fresh challenge before anyone builds on it, since nobody else questions the approach then. A report afterwards would show a mistake only once it is built.

### What does an early reading leave open?

An early reading can examine a premise without assessing the resulting
implementation. Before integration, require independent coverage of the
actual result and of interactions that no intermediate reader could see.
Earlier work can supply that coverage without an extra round, as
`design@methodology@when-a-repair-needs-another-review` explains.

## What should an independent reviewer know at the start? `subject:independent-judgement`

### Which explanations help and which prejudge?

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

Why the author passes on no questions either is in `design@methodology@levels-in-a-reviewer-role`.

### Why does a review never start from a fork?

A harness can launch an agent with the whole conversation of its caller.
That reader has followed the author's reasoning and tends to supply the
inference the result leaves out. The defect is then invisible to the one
person asked to find it. The owner calls a fresh start very important and
a review from a fork mostly useless. `goal@independent-review` holds the
commitment.

The rule names the conversation that produced the work. A plan, a goal
or a design record has no implementer yet, and a fork of the discussion
behind it would prejudge it just as much.

Codex copies the whole conversation by default with its current agent
tools, and an agent definition cannot prevent that. See
`grounding@harnesses@native-agent-definitions`. Tell the caller to refuse it on each launch and the
reviewer to stop if it finds that conversation in its context. The second
depends on a compromised reader noticing. A transcript reader examines
the same conversation as evidence, so its test is whether it started as
a fork. The owner's own messages are no reason to stop, since the owner
did not produce the work.

Give each reviewer a checkout of its own as well, which the owner requires.
It fixes the commit under review while the author keeps working, and gives
the reader somewhere to build and try changes.

An investigator can start from a fork when what the caller knows helps.
The owner attaches less importance to a fresh start there.

### What has the reviewer already been told?

A dispatcher knows what it wrote in the assignment. The harness can add
more. Two reviewers dispatched through Claude Code's own subagents in
December 2026 received the owner's earlier messages as background,
together with the standing instructions. The main session first told the
owner that they had started with none of the conversation. The owner
opened a reviewer's transcript, saw their own words there and raised it.
A search found none of the main session's replies, although it could have
missed a paraphrase.

Describe a reader's starting point from what was delivered. Then ask
whether any of it bears on the comparison they were asked to make. An
owner's request states the intended use and usually helps. An owner's
agreement to a design tells the reader which answer is expected. That
matters to someone judging the design afresh and hardly at all to someone
looking for a missed test case. See `grounding-area@harnesses@native-agents` and
`grounding-area@harnesses@instruction-files` for what each harness adds.

### Why keep access to evidence that could influence a reader?

For a cold reader, the discussion can reveal the premise that the
document failed to communicate. For a transcript reader, that same
discussion is the primary evidence. Give each role its starting
question before the shared invitation to pursue leads. Teach readers
to form an expectation independently before comparing interpretations.

Keeping access lets readers resolve apparent discrepancies. Withholding
the transcripts would still leave explanations in plans, commits or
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
reach an equally sound approach. Ask what the technique would change.

For plain instructions, reviewers judge the result and never how the author worked. The owner requires this. Such instructions are there to make the work better, so whether
someone followed one matters only as far as the result shows it. A design written as a ledger of changes is a defect in the record, whoever read which page.
A reviewer who went through the steps would also report many that changed nothing. What binds is different, such as an essential responsibility or an instruction of the owner. There the process can matter in itself, per `design@knowledge@how-much-authority-to-give-an-instruction`, and only the owner can accept that it was not met.
What this leaves open is a lapse that the result does not show, such as a search nobody made. A reviewer can only find what was missed by looking for it independently.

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

## What if two readers would act differently? `subject:disputed-instructions`

### A different choice and a different obligation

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

### Was the freedom intended?

The absence of a prohibition elsewhere is weak evidence that the author
intended discretion. In the first workflow audit, four of six findings
that such a criterion would have set aside had an intended reading
recorded only in a temporary plan. See the pass 5 account in
`grounding@methodology@audits-kept-finding-faults-in-their-own-repairs`. This is a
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

### What disappears without leaving a trace in the diff

A reviewer can read the entire change and still miss a condition the
owner attached to an approval. To establish what the owner was told,
read the exchange, including progress messages and later corrections.
An author's summary can omit the very qualification under review.

A discovery dropped from the work can leave other traces. An
investigator's report may describe a defect that nobody mentioned to
the owner. An earlier plan revision may explain a constraint that
disappeared during editing. Follow those sources to establish what
was known. Check the exchange separately before concluding that the
owner heard about it.

First establish whether the work matches the account the owner received.
They will direct future work from that understanding. The implementation
and record can agree with each other while both depart from it. Recovering
other valuable knowledge comes second. A closing comparison after repairs
can establish what became of findings that an earlier reader could only
see being raised.

### Why does the owner value this review above the others?

They proposed it, and on 15 December 2026 called it "probably the single best idea I got in this project". They then noticed that
their reasons "have never been recorded in the project actually. We must not forget to do that." In their words, it makes sure that an
agent has

1. "not forgotten to fix or record anything of value"
2. "not overstated my words or invented any fact"
3. "not taken any action that I should have been informed of"

They called all three "extremely important so that a project that is developed fully by agent does not "crumble" due to all sort of
documentation and knowledge debt". A reader of the code or the record alone cannot see them. The transcript reviewer's
role asks about each.

The reading has found such losses. When our first skills were installed,
one of six reviewers noticed a decision recorded more narrowly than the
owner had approved. It was the one comparing the record with the
conversation. Later transcript reviewers found two findings that had been
acted on only in part, and four items of review reports that had vanished
across two branches. During the migration of our record, first drafts bent
the owner's words six times in one day, and readers caught them. These cases show what the comparison can expose.
They do not tell us how often it is needed.

For a while the role relied on this reader to see dropped findings and did not say so. In that time a session acted on
part of a finding, dropped the rest and merged. The role now asks what became of each point, and the caller gives it
the reports. It asks the author for no list. In 0.12 every item had to get one of a fixed set of outcomes, and points were dropped all the
same. This reader was often the one who found them. See `habit@agents@drops-part-of-a-report`.

### Start from what the owner saw

Compare what the owner was shown with the work, including what happened to
findings and decisions. Quoting an approval verbatim can still attribute
the agent's reasoning to the owner. A technically coherent account can omit
the condition under which the owner accepted a choice. Even if the record
is the whole result, someone independent needs to compare it with the
design discussion.

The transcript shows what was sent. It cannot show what the owner read or
which consequences they understood.

### What authority will the next contributor infer?

The owner saw agents turn ordinary approvals into binding rulings.
Later agents treated those records as reasons to stop exercising
engineering judgement. The owner holds that agents are trained to give
excessive weight to a user's words. Published studies show the same tendency in
conversation. We can observe the attribution
error without knowing what in the training might explain it. See `habit@agents@overweights-the-owner`
and `grounding@methodology@following-a-wrong-user`.

The owner recalled needing extensive instructions to prevent this.
We now teach the distinction on arrival, when recording a choice
and when comparing it with the exchange. The error came back under the shorter guidance of 0.13.
`design@methodology@designs-rest-on-argument` tells what we found in December 2026 and the test
we added.

An earlier audit found that about two in five citations to the owner
in its sample recorded approval of an agent's position. See
`grounding@methodology@misattributed-owner-words-and-conflicting-rules`. The sample tells us
neither how many approvals became constraints nor how often agents
do this today.

A transcript reader can catch a change of authority even when every
word quoted is accurate. Compare what the owner was asked to settle
with what a later contributor would think they needed permission to
change. The implementation and the record can agree perfectly while
the record gives an ordinary choice lasting authority. Conversely,
a genuine limit can disappear when a record preserves the solution
but omits what the owner required. See
`design@methodology@which-choices-the-owner-takes-part-in`.

### Which differences matter?

The owner reported that when they accept a proposal they are rarely
approving its exact wording. They agree with an idea and a direction. A
refinement in that direction is ordinary work. A change that weakens a
condition, narrows what was promised or turns the choice another way takes
a decision the owner did not make. A reader who reports every added detail
buries that finding, and the owner asked for more attention to what was
forgotten than to small additions.

A tighter goal can look like a refinement while ruling out work the
owner intended to allow. See `design@methodology@goal-one-meaning-any-breadth`.

Agreement also leaves the premises open to correction. The owner once
agreed to a proposal whose account of a workaround later proved false.
Correcting it and telling them respected the agreement better than
preserving the words would have.

### Does a short exchange need its own reader?

Base the obligation on what the exchange decided or explored together,
regardless of the number of messages or files changed. A clarification
that locates evidence may settle no design question.

The smallest cases are where this is hardest to apply. In the session that
changed `squash-scattered`, the agent proposed the behaviour and the owner
answered with one word before any code was written. The review method
called for a transcript review. The session had read that method in full,
arranged none and did not say so. The reviewer of this change worked
from the session's summary, which left out the claim about the workaround.
That reader met the claim in the design and disproved it. A later
comparison found no loss from the omission.

Transcript review remains essential before work that rests on the exchange is integrated.
Departing from that responsibility requires a deliberate owner decision,
for the case or as a standing exception with its scope. Reporting an omission alone cannot authorise it.

Should we change that rule for a proposal and a one-word answer?
We keep it for now. One harmless case cannot settle it. Cases where a short
agreement was misrecorded, or a run of short exchanges where the reading
added nothing, would help.

### When is it due?

Until 24 December 2026 it was due "as the discussion concludes". The session that prepared release 0.13 answered questions, built, and asked
again for days, so nothing ever concluded. It read the rule twice and left the comparison out for a day, in which a large
branch was merged. The owner was not told. Two readers then found an agreement cited for its opposite and a choice made on counts that did not match.

It is now due before integration. That moment is clear, and what the reader finds can still be repaired. It costs one more reader on many contributions.
Waiting for the end of a session or a plan would cost fewer, and is how it was missed.

### Why divide a long discussion?

For long work inspect bounded parts while the discussion and evidence
remain available. One reader asked to reconstruct a long refactor at the
end can miss an entire subject. Reconcile later changes and unresolved
gaps before integration, since a part examined early may have been
superseded. Requiring a report on every clause merely makes the main
session perform the comparison again.

## What scrutiny does the work still need? `subject:when-a-repair-needs-another-review`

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

### Why is one round mandatory and the next one a choice?

The owner observed that reviews were too light, and that rounds on repairs
could continue without end. Both are served by a fixed set of questions
that someone independent answers once. The timing and any reading of a repair
stay with the contributor. A repair can then
introduce a fault nobody sees. The owner expects far fewer of these than
before, because the methods that made reviewers propose bad repairs have
changed. We have not measured it. Faults found later in unreviewed repairs
would be a reason to reconsider.

A session must be able to do what the methods ask. The owner lets it launch
the harness's own agents without asking, for an investigation or a second look at a
repair as well. `design@methodology@delegating-investigations` explains when it asks first.

An author who believes that nothing changed sees no question to ask. That
belief is what an independent reader would test, so work beyond a trivial
correction gets at least one. A general review is enough when it raises none
of the questions. Reconsider this if short edits to designs
keep costing more to review than the reviews find.

State the questions in terms of what the work changes, so that a session
can tell which apply. Applied to four recent contributions, they would
have added a transcript reader and an architecture question to one, and
readings of the record and the generator to another. They would have
asked nothing of an issue that recorded an observation.

A review of a plan does not count for the work that carries it out. The
first asks whether the direction is right, and the second whether the
result is. Readers of the plan have not seen the result. The goal once said
that the two are examined separately, which could be read as requiring a
review of every plan. The owner leaves that review to the agent and strongly recommends it before
substantial changes. They did not think it needs to enter the goal, so the goal says nothing of it.
See `design@methodology@early-scrutiny`.

A session could call everything very small and send one general reader with
every question. It has to tell the owner when it does so, which would show it.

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
A pointer to existing evidence lets a later session judge what
remains covered without duplicating that evidence, so Review and Plan ask for one at a handover.

Choose the next action by the question. The original reviewer may
understand a subtle failure best. A fresh reader can challenge a
premise that reviewer shares with the author. A contributor can verify
a straightforward correction directly. When a question turns on
performance or how agents behave in practice, measurement or observation
can supply evidence that further readings alone cannot.

### When does earlier scrutiny still cover a repaired result?

In December 2026 a session changed how `squash-scattered` handles the text encoding of messages, the case that
`design@methodology@reviewers-ask-how-success-could-hide-a-failure` describes. Both of its reviews examined a revision that was then
repaired. The author reran the faults the second reviewer had found,
followed the corrected workaround and told the owner that no further
review was planned, with the reason. The repairs changed tests and prose.
No production code changed. The new advice about the workaround was more
than a change of wording, and the author had evidence for it from trying
the operation.

That illustrates how to reuse scrutiny. Ask what the reviewers examined,
what has changed since and whether the change leaves their conclusions
standing. A repair that altered which commits are compared
would have touched the very thing the reviewer had tested, and a direct
check by its author would have covered much less of the doubt.
