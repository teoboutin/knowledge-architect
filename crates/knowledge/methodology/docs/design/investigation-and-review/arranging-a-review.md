# Arranging a review

Which reader answers each question that the work raises, when a review helps, what its reader is told and can reach, and what scrutiny is due after a repair.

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

### Repairs of code can bring faults too

Two sessions of 27 November 2026 had repairs of code read again, and their reports on the workflow tell what that found (W1 in both).

| Work | Found in code that the repairs had written or moved |
| --- | --- |
| The changelog command | In the first repair, five failures on accepted inputs and eight mutations that no test caught. In the second, two and four. In the third, no failure, one equivalent mutation and three gaps in the tests. |
| The changelog checks | A command that silently dropped the entries of a crate, and ten mutations that no test caught. That reader was sent only because the first one had been lost. |

These are two chosen cases and give no rate. A branch of thaum merged unread repairs at the time, and we know of no defect from it.
They show that a repair which adds or changes what the code does deserves a thought about a reader, so Review names it. `design@methodology@repair-decisions` says how
such a repair goes wrong.

When each round finds faults in the last repair, Review asks to stop and reconsider the design or the standard. That does not forbid another round. In the first
case above the findings were real failures on inputs that the command has to accept, and the third round found none. A falling number of findings does not tell the two apart. The review of our goals
had far fewer in its third round than in its first, and nearly all of these concerned the last repairs, per `design@methodology@review-goals-as-a-set`. What helps is to look at the
findings, and ask whether they are real failures or new questions about the wording.

### Neither a blanket exemption nor automatic rounds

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
changed. We have not measured it. That reason reaches less far for code, where the faults above lay in what the repairs had written and not in a
bad proposal of a reviewer. A mandatory reader for each repair of code would catch more of them, and could bring the endless rounds back, for the smallest repair too. Faults found later in unreviewed repairs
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
