# How project purposes were found, tested and corrected

This report asks what the discussion of 15 to 22 December 2026 can teach
another project about establishing its foundations. It traces the exchanges
that changed what this project says it is for, then compares them with the
current handbook.

The short answer is that direct questions about purpose did only part of
the work. The most consequential corrections came when the owner reacted to
a concrete case, told the story behind an old rule, or pictured a success
they would not want. The owner also said nothing was missing from a goal
inventory and found a missing purpose within a day. A foundations discussion
therefore needs ways to provoke recognition, and ways to be reopened by use.

## How to follow the evidence

Locators such as L27238 identify messages in the discussion export at
`target/foundations/discussion.md`. Each appears in the heading of its
message. Q numbers restart several times early in that export. Here Q1 to
Q63, Q101 and later numbers belong to the sequence that opens at L27231.
Before that, another Q1 concerned harness support and was answered at L96,
and another Q4 concerned a Rust library.

I read L27209 to L28028 closely, together with the exchanges around the goal
inventory, Q101, the drafting of the goals and the later rulings cited below.
I searched the remainder by topic. I checked the historical claims marked
“checked in Git” against commits. Other history is as the agent reported it.

I use “the owner said” for the owner's own words, “the owner accepted” for
agreement with an agent's proposal, and “I infer” for my own reading.

## Where the redirection came from

The owner opened it with a doubt about level. The recorded goals felt too
close to the ground and prescribed shapes, when a goal should explain why the
project exists, for whom and under which conditions (L27209).

The agent first tried a hierarchy, then argued that authority matters more
than abstraction. An owner can require something very specific. It proposed
asking whether the owner would still want the property if a better solution
met every other purpose without it (L27231). The owner accepted that test and
tried it on Rust. The focus could be a principle, because it simplifies the
tools. It could also be a goal, because the owner builds this for personal
Rust projects and does not want the effort of expanding (L27238). The same
sentence can therefore carry an argument and a preference. The test finds
out which one would survive losing the other.

The first statement of authority was soon qualified. At L27238 the owner said
a point against a goal is not receivable, and in the same message observed
that this is why a goal leading in a wrong direction never surfaces. Q5 then
settled that agents should raise a doubtful goal while the owner keeps the
ruling (L27250). Quoting only the first remark would reverse the outcome.

## What actually changed the answers

### Picturing a success the owner would not want

This produced the largest single correction. On 17 December the agent asked
whether anything was missing from 22 proposed goals (Q59). The owner saw
nothing missing (L28697). The next day the owner returned with a realisation.
An agent could build every feature they wanted, and leave them with no
understanding of how the software works. The owner called that outcome
contrary to the project's identity (L32088).

The owner reached it by removing the easier explanations. Supplying missing
knowledge could not be the whole reason for discussion, since a questionnaire
might collect it. The agent then sharpened the case at Q101. Suppose
explanatory material gave owners the same understanding without any part in
the design. Would that succeed equally? The owner answered that participation
matters in itself (L32118). A separate goal followed at Q226 (L39256).

Q102 made the goal usable by asking how deep the understanding must go. The
owner wanted the shape of interfaces, the purpose of components, the data
models and the testing approach, without every function. Scientific software
adds algorithms, practical deviations and evidence that the code computes
them (L32118).

A later exchange limits the lesson. Asked about a small encoding decision,
the owner said it warranted no discussion. Participation matters when a
change affects how the project fundamentally delivers its goals. The owner
also rejected the agent's suggestion that the amount of investigation was the
main criterion (Q1362 to Q1364, L100597). “Participation is a goal” should
not become “discuss everything”.

### Asking what an old boundary was protecting

Several goals turned out to be shields. Someone had needed a firm statement
to end an argument, and the statement acquired the force of a purpose.

| Recorded as a goal | What the owner explained | Where it went |
| --- | --- | --- |
| Git and linear history | Added so designs would not be judged wrong for failing elsewhere. A compatible contribution would be merged (Q19, L27729). | Two separate operating assumptions (Q240, L39668) |
| Consumers use a published version | Added so the main branch could fail some platform checks while releases enforced them (Q22, L27753). | Release and CI design |
| Every item is cited wherever it bears on work | A leftover from an early search that sorted entries by whether they “bear” (L27717). | A question about what a citation gives its reader |
| Changes to methods need evidence from real use | A stopgap against agents adding needless instructions (L4206). | A goal about learning from experience, with the evidence rules in design |

The published-version case is checked in Git. Commit 2d2f1d246 records the
condition as an owner ruling made during a review of CI. It does not state
the motive as plainly as the owner later did. The owner had first agreed at
L27741 that it was only an operating condition, and recalled the reason in the
following message. I infer that a repeated or slower look at the same item
can recover what a first classification misses.

This also shows a danger of reclassifying by form alone. Once the boundary
stops being a goal, something still has to carry the need it protected. The
CI distinction survived because someone recovered it first.

### Testing a boundary with a welcome contribution

The agent asked directly whether the owner independently wanted to restrict
the project to Git (Q19). The owner said no and explained it with a thought
experiment of their own. If an outsider contributed support for other
conditions without conflicting with the rest, they would merge it (L27729).

The agent drew out the value. This separates a promise, an absence of promise
and a refusal (L27734). It added that a contribution can still bring
maintenance and new obligations. That caveat matters. Without it the test
invites the owner to accept a gift with no price attached.

The test has a further limit here. The owner applied it to Git and linear
history. I found no ruling on a contribution that supports another language.
The owner said “primarily Rust” (Q18) and had disliked the effort of
expanding. The current record speaks of such an offer as one that *could* be
welcome, which respects the gap. A handbook example should not turn it into
a settled answer.

### Separating a purpose from the first implementation

The goal to render documentation as a linked site looked specific and
possibly peripheral. The agent asked whether an independently wanted
capability could be a goal even if peripheral (Q1). The owner agreed, then
explained that the goal had never been clear. They wanted to help people
navigate a project, now imagined an interactive viewer, and also wanted to
serve users of scientific software (L27238).

One goal became several outcomes. People can explore the project. Projects
can publish for outside readers. The second was confirmed separately at Q38
(L27860), because a viewer could satisfy the first without it.

An earlier success followed the same pattern. The owner asked that the goal
promise support for several harnesses and leave the list to design, so that
adding one would not require restating the goal (L96). Asking what should
stay true after the next foreseeable change is a practical way to find the
durable part.

### Asking for the story behind a constraint

The agent had proposed retiring most assumptions about owner behaviour, since
they seemed to justify particular conversational procedures (L28690). It
later asked whether an assumption about owner availability deserved to remain
(Q239). The owner told a story. Early agents had kept adding instructions for
an owner who refuses, forgets or changes the subject, and this distracted
from the method (L39668).

The agent reread all 16 expectations and found that they had a collective
purpose nobody had stated. It proposed an assumption of cooperative owners
and agents, distinct from having someone able to decide (L39732). The owner
accepted at Q243 (L39739). Examining each rule alone had lost the reason for
the group.

Stories about past trouble also reveal what an owner cannot easily put in
answer to “what are your goals”. A sketch of the owner's experience with test
suites only agents knew how to run (Q21, L27741) gave the common verification
goal its reason. Annoyance at redefining Git and merge procedures for each
project led to a new goal for a common workflow (Q917, L75728, accepted at
Q922, L75872). That second goal appeared while editing an introduction,
three days after the supposedly complete inventory.

### Letting a reader compare the draft with the original words

The owner read the whole proposed goal home and noticed two things. One entry
combined Rust with small teams on large projects, although the second mattered
more. Some reasons might also have been lost, so the owner asked for readers
to compare the draft with the discussion (L39392).

Two independent readers reported missing motivations. Both found that agents
create an opportunity to maintain deep documentation as well as a need for it.
One found two weakened commitments. Contributors should learn of constraints
they had no reason to look for, and adopting projects should be able to build
their own tools on the model (L39520, L39541). The agent reported checking
these against the original exchanges.

An earlier reader had examined the word “opportunity” in the participation
goal. A workflow could leave owners out until they intervened and still
satisfy it (L39364). This gives a sharp test for wording. Can you describe a
result that satisfies the sentence and defeats the purpose?

## Counterexamples to our own approach

### Better elicitation once made the goals worse

This is the strongest warning. Issue text from commit 1b8b51989, checked in
Git, describes a review of two goals. Three rounds returned 9, 13 and 6
findings, nearly all about tests and exceptions the draft had absorbed. Each
finding became a question for the owner, and each answer made the goal more
specific. The owner answered five questions, received five more, then judged
that most of the content was design.

The instructions already told authors to keep design out of goals. They even
offered a test. Imagine the implementation gone and ask whether the statement
still means something. Every part of the unwanted detail passed. The owner
later traced the habit to a method that had begun as specification writing,
with goals “met while” some mechanism existed (L27936).

Drawing out more intent is therefore no defence by itself. An owner can answer
a detailed question sincerely without wanting the answer to bind the future.
Before asking the owner to settle an ambiguity, ask whether either answer
would change what the project owes. That repair is present in the current
handbook.

### Agreement is weak evidence of a purpose

Most questions from Q1 to Q38 carried the agent's preferred answer. Most
replies accepted it, often in a word. By my reading the owner materially
redirected the question only at Q6, Q19, Q20, Q26 and Q27, although many other
answers added useful context. The most informative replies tended to include
an example or a refusal.

I cannot tell from this record how often agreement reflected prior intent,
persuasion or limited attention. The project had already met the problem. An
earlier audit found that about two in five owner citations it examined were
approvals of an agent's position (reported at L27710). The practical response
is modest. Preserve whether the owner introduced an idea, explained it or
accepted it, and seek a contrasting case when much depends on a bare yes.

At Q20 the danger is visible. The owner called recovering a project's lost
knowledge out of scope, then said the option in which methods assist recovery
could be in scope at little cost (L27729). The agent resolved the tension by
distinguishing a promise from assistance available through ordinary methods,
and labelled it as its proposed reading (L27734). Stating the interpretation
gave the owner something to correct. I found no explicit confirmation of that
particular reading, only later agreement with goals and assumptions built on
it (Q233 and Q241).

### An achievable-sounding goal can become impossible

The owner recalled a game engine whose goal said that loading a saved board
should reject invalid games. That was sensible at first. As the rules grew,
deciding whether real play could reach a position became impractical.
Reviewers kept finding accepted invalid states and agents kept adding checks.
In the owner's view, agents would have continued without questioning the goal.
They eventually dropped the capability because driving a real game served
every use they had in mind (L42360).

The agent confirmed 327 refusal sites across 30 files in that project's record.
It could not confirm the owner's recollection of about 15,000 lines, nor how
much the method caused (L42395, L42404). I did not inspect that project.

No question at the start would necessarily have exposed this. The useful
signals came from work. Checks grew with every unrelated feature, reviews
found variants of one problem, and nobody could name a user of the guarantee.

### A legitimate goal can be stretched beyond its subject

The owner saw many decisions cite the goal of owner authority merely because
an owner had approved something, and called such citations meaningless
(Q97, L29141). They also attributed an excessive concern about publishing
ordinary discussion text to that goal (L38293). A goal's quality depends
partly on what readers derive from it. Looking at a few decisions that claim
its authority can reveal a problem invisible in the wording.

### Completeness changed with use

The set went from 24 goals to 22 candidates, then 25, 26 and now 27. The counts
of 24, 26 and 27 are checked in Git or the current file. More telling than the
numbers is the change to a goal that everyone had accepted. Work on recording
methods showed that preservation had been framed around knowledge that is
hard to recover. The owner agreed that the central purpose was to let
contributors build on established understanding and said they had lost sight
of it (Q661, L63281). The goal was rewritten at Q669 (L63403).

I read this as normal learning. It argues against treating the end of a
foundations discussion as proof that the set is complete.

## Rulings that replaced earlier positions

A reader mining the early exchanges could easily teach something since
abandoned.

| Earlier position | Later position |
| --- | --- |
| Assumptions get a root register beside principles (Q12, L27717) | Principles and assumptions are declared inside the design subject that explains them, with a collected reading (Q782 to Q784, L69243) |
| Establishing foundations is a dedicated activity (Q44, L27977) | It is carried through investigation and design with a foundations reference, often iteratively (Q860, L72125) |
| Redesign the goal method before judging the goals (L27860) | Record the settled goals early and revise them as work teaches more (L39071) |
| The owner approves exact wording | The owner approves the meaning. Faithful edits can proceed (Q43, L27977). The owner still reads the whole set. |
| Assumptions exclude uncertain expectations (Q48 proposal, L27999) | An ordinary expectation can be an assumption when its grounds and exceptions are clear (Q49, L28035) |
| Reject designs serving cases outside an assumption | Judge the extra support on its merits (Q47, L28006, and Q245, L39739) |

The owner may also decline to decide. Asked whether protecting capabilities
over easy migration should become a binding goal, they reserved the question
until the project approaches stability (L51238). An explicit open question was
more faithful than a premature goal.

## How the current handbook compares

The reference at `.knowledge-architect/handbook/references/foundations.md`
already preserves much of this. It opens with a person using the project,
tries a boundary, asks about conflicting outcomes and asks what would
disappoint the owner even if the features worked. It includes the
better-solution test, the welcome-contribution test with its cost, and the
navigation example. It protects legitimate freedom during review and tells
contributors to raise a harmful or unachievable goal. It also asks readers to
follow displaced knowledge.

The design record in `setting-and-reviewing-goals.md` within the methodology
component explains the specification failure well. The foundations reviewer
role looks for missing purposes, accidental exclusions and impossible
obligations.

What remains is mostly the *how*. The opening offers four good prompts in one
paragraph and gives no example of an answer changing the next question. These
gaps seem worth discussing.

| Observed in the history | Present coverage |
| --- | --- |
| A story explains why a boundary was added | General advice to recover the problem exists as a principle. The foundations reference does not suggest asking the owner for the occasion behind a rule. |
| One sentence can report a fact, an expectation or a wish | The table classifies claims. It offers no technique for finding out which one the owner meant. |
| The owner sees nothing missing, then finds a purpose | The reference allows an incomplete record. It does not say that agreement on completeness deserves later tests. |
| Work reveals that a goal cannot sensibly be met | The response is described. The signs that should prompt it are absent here. The implementation method has a related game-loading example. |
| Wording can be satisfied while the purpose fails | Discovery asks about disappointment. Neither the reference nor the role applies that question to the proposed sentence. |
| Two commitments share a heading | The withdrawal test is in the design record but not in the reference a consumer reads. |
| An owner accepts an agent's proposal | “Establish what the owner accepts” leaves out the difference between acceptance and an expressed purpose. |

## Points for discussion

I would favour enriching the discovery section with a worked conversation and
a few recognisable occasions. A longer list of questions would risk rebuilding
the questionnaire the owner has rejected as insufficient.

**1. Start from recognition.** Show a conversation where each answer leads to
a contrasting case. The following is invented for illustration.

> **Agent** Imagine the analysis runs overnight and the report is ready each
> morning. Who opens it, and what do they do next?
>
> **Owner** A scientist decides whether to repeat the experiment.
>
> **Agent** Suppose the report always recommended the right decision but gave
> no way to see why. Would that be enough?
>
> **Owner** No. They have to defend the decision to their colleagues.

The first answer describes an output. The second reveals that the explanation
matters independently. The same step exposed participation here.

**2. Teach the search for a boundary's occasion.** For an existing project,
ask what happened just before a restriction appeared and which argument it
was meant to settle. Then ask where that need should live if the restriction
goes. If nobody remembers, record that. A plausible reconstruction can become
a false purpose.

**3. Show how one statement can hold several claims.** “Our users work on
Linux” may mean that the owner supports nothing else, that known users happen
to use Linux, or that they expect this to continue. The agent raised this
example at L27746 and the owner did not discuss it specifically. Offering the
owner two situations in which the readings differ seems more natural than
asking them to choose a category.

**4. Match the test to the doubt.** The history supports complementary uses,
with known weaknesses.

| Doubt | A case to try | Where it can mislead |
| --- | --- | --- |
| Purpose or chosen means? | A better solution without the property | A costless hypothetical hides operating burdens. |
| Exclusion or no promise? | A compatible outside contribution | Maintenance may be the owner's real objection. |
| One commitment or two? | Withdraw one and keep the other | Closely related traits may only describe one use. |
| Does the sentence protect the purpose? | A result that obeys it and disappoints | A contrived failure can invite needless qualifications. |
| Is the capability still worth its guarantee? | The simplest solution serving today's known uses | Unknown users may still rely on it. |

**5. Describe signs from ordinary work.** Repeated exceptions, defences that
grow with unrelated features, a goal cited for every choice and an owner
explaining the same preference in several projects each prompted, or could
have prompted, a useful reconsideration. These could sit where implementers
and reviewers will meet them, with a link back to foundations.

**6. Say when to ask less.** If two answers lead to the same commitment, leave
the choice to design. If the owner can only approve, the question may add
little, a view the owner expressed during the November review (checked in the
analysis at 5c7233791). Participation later qualified that view. A discussion
can still be valuable when it helps the owner understand how the project
delivers a central purpose.

**7. Let the owner leave a question open.** Record what would make the choice
timely. This protects a provisional preference from becoming a commitment
because a page seemed to need an entry.

**8. Extend the reviewer's question about wording.** Ask for a plausible
result that satisfies the proposal and fails the owner's stated purpose. Pair
it with the opposite search for a good solution the wording needlessly
forbids. Together they guard against vague promises and hidden specifications.

## What belongs to this project alone

Owner participation in architecture, the focus on Rust, support for several
harnesses, agent-maintained documentation and limited supervision are this
owner's commitments. Another project may want an owner who sees only results,
or may value stability above every other quality. The handbook can use our
experience as an example while leaving those answers open.

The transferable part is the method of finding a contrasting case, the care in
separating a wish from its supporting claim, and the readiness to reopen a
purpose when use reveals something new.

## Limits and open questions

- The evidence comes from one project with one highly engaged owner who also
  designs the method. An open issue in the methodology component already notes
  that the workflow assumes a single unnamed owner. Several owners who disagree
  are untested here.
- This was a mature project with recorded goals to react against. It says
  little about a new project whose owner has no earlier rules or failures to
  recall. Trying a concrete use may matter more there.
- The changes in the goals are observable. No comparison shows that a
  particular question caused a better outcome than another would have.
- The participation goal emerged between conversations. Time away may have
  helped, but one instance cannot establish that.
- The owner's accounts of early agent behaviour and of the game engine are
  recollections. I have kept the parts confirmed elsewhere separate.
- I found no trial in which a consumer project established its purposes with
  the current reference. Watching one, especially with an owner who did not
  help write the method, would be the most informative next evidence.
