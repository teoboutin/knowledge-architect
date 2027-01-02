# Design discussion with the owner

How a design discussion is opened, held and closed, how it turns to the code, what its examples commit to, and what we archive of it.

## What does it mean that a discussion is open? `subject:nothing-is-built-while-a-discussion-is-open`

### Both can see that it is open

The owner saw "extremely different behaviours" inside a design discussion and outside it. Agents challenge much less once it is over. The owner brings new ideas in a discussion, "which can be bad or incomplete", and smaller remarks later. So the discussion is a state that both can see, and a new idea opens it again.
The other way is to ask for equal challenge at all times. We ask for that too. What the owner saw suggests to us that it does not suffice.

Agents could fail to open one. This owner sees that clearly and can redirect them, so the condition for opening stays simple. An owner who does not know the form may miss it.

The opening and the close also say what is archived, per `design@methodology@a-design-discussion-is-archived-with-its-branch`.

Discuss counts on `assumption@cooperative-participants`. The owner reads the answers and tries to understand them, so a yes covers what they were shown, and the method has no rule to test whether they read it.

### Nothing under discussion is built

Agents are strongly drawn to building what the owner seems to want. "If we do that, we'd never find the better designs", in the owner's words. So it is an essential responsibility of the method Discuss, and so is that the owner closes the discussion. That the owner closes it leaves them the last chance to bring what only they know. What the discussion decides is settled by arguments, per `design@methodology@a-yes-closes-no-question`. The process matters here in itself, per `design@knowledge@how-much-authority-to-give-an-instruction`. A good result does not give back the chance to shape it. The other two in Discuss, to test ideas and to show a choice before it is settled, come with the owner's part in design.
A trial stays possible, since it can answer a question, and can even become the implementation later. What waits costs something when the owner is away. They were told, and did not object. A consequential choice that an agent meets while it works alone is treated the same, which is our reading of it.

The form itself, such as the rows of a proposal and the numbers, is plain instruction or guidance. "A (slightly) wrongly conducted discussion is not a reason to invalidate a design."

### A document carries the discussion over a compaction

A summary keeps the owner's "yes" more often than the proposal it answered, per `issue@methodology@recovering-context-after-compaction`. The whole exchange can be looked up, but an agent must first notice that something is missing. So it keeps what is settled and proposed in a document, and has it compared with the transcript after a compaction.

## How does the owner see that an idea was tested? `subject:a-discussion-shows-how-ideas-were-tested`

### What an agent shows is what the owner can trust

The owner cannot tell "I found nothing against it" from "I did not look", and an agent that keeps its reasoning to itself says neither. So what an agent shows is also what lets the owner trust it. The owner describes the structure of the 0.12 skill as "acting more as a proof of work than anything",
and as the reason why designs reached them more clearly than since.

Three things follow, and the method Discuss asks for them.

- **An idea is shown with its case.** For an idea of the owner that includes what was tried against it. An alternative is quickly written without any work behind it, and the result of a trial is not.
- **What shaped a proposal says what it decided.** A list of goals alone would show nothing. It also reveals a misunderstanding of the project, as the table of criteria of 0.12 was meant to.
- **Designs that change are named beforehand.** The owner follows the direction of the project through them. A change of direction is not bad, but they want to notice it.

`grounding@methodology@design-discussions-compared` has what agents showed under 0.12 and since.

### What the 0.12 skill asked

On 24 December 2026 the owner called its design skill "the best and most effective part of our old workflow". Its heart is an argued exchange in which both sides owe the same.

| What the skill asked | What goes wrong without it |
| --- | --- |
| Every proposal, whoever made it, says why it works, what it costs and what it enables or rules out | The owner approves without knowing what they pay |
| Argue for a better shape even when the owner's would work | The agent refines the approach it was given |
| Look for alternatives with real effort, and name the nearest rival with the fact that defeats it | One option is shown and looks like the only one |
| Do not assume the owner is an expert. Use drawings and pseudocode. | The owner cannot judge, and trusts |
| Check a premise before the owner rules on it | Their decision is only as good as a fact nobody checked |
| Trace what an accepted choice entails | Two agreed choices contradict each other, and nobody notices |
| Say how a vague answer was read, and do not ask for assent | A "yes to all" settles things the owner never weighed |
| Treat the request as the start and not the limit of what may be proposed | A better approach outside the request is never mentioned |
| Build evidence when both sides only repeat themselves, and accept a tie | Rounds go on without anything new to judge |

Two pieces of advice are ours, from what we saw in this repository. Keep routine questions apart from those that shape the project, since in a long list they look
the same. Answer an idea that the owner sends while you work. One of theirs waited more than half an hour, and nobody had noticed.

The skill said little on implementation architecture, which the owner saw as the root of badly argued decisions. The present method keeps its own
advice there. See `design@methodology@behaviour-discussed-first-and-then-the-code`.

### Real weight on alternatives, and none invented for the record

We do not ask to record the rival of each decision, as 0.12 did. That duty invited invented arguments, see
`design@knowledge@rules-that-work-against-their-purpose`.

That duty is easily confused with showing alternatives in the discussion, and we did confuse them. On 24 December the owner first wrote that we reduced the weight on proposing alternatives "for good reasons
overall because this tended to manufacture them", and that "showing them to me is important for my involvement". Later that day they
told the two apart. About discussions with the old skill they wrote:

> I don't remember seeing alternatives that looked excessively absurd or manufactured with the old design skill. Some were a bit
> forced, but nonetheless useful, and I think that the strong weight on considering alternatives was overall good at improving final designs.

And about the record: "I saw quite a few of them ending in record though, our record rules clearly manufactured them." So put real weight on
looking for alternatives before a choice, and show the strongest. The commit message keeps those that were really weighed, and a design only one that someone is likely to propose again.

Some old discussions named a weak rival only to rule it out. That is fine. "Proposing a weaker alternatives and stating it is dropped is not something to guard
against I think", the owner wrote. It shows them what was considered, and they may see more in it than the agent did.

Test even the claim that there is no plausible rival. A quota for every point rewards
inventing weak options and makes the chosen shape look better without testing it. So one strongest way is asked for a choice that matters, and an agent can say that it looked and found none.

### Give proposals the same opportunity to improve

The owner might bring an observation and a tentative solution while
the agent has already explored several refinements of its own proposal.
Comparing those versions directly rewards the attention given to one
side. Develop a workable version of each, including adaptations that
would answer objections. Agreement needs no invented disagreement.

Discuss the criteria as well as the solutions. For example, asking
which procedure ensures every review step happened would have hidden
a better question for this project. Which important aspects of the
work have independent readers actually examined? Changing the criterion
changed the design of the method.

A technical observation can change the comparison. A preference can
change what the owner wants even when the comparison still holds.
Explain which happened so a later reader knows what could reopen the
choice. Explaining a proposal can also prompt the owner to supply knowledge that neither
realised was relevant, such as that somebody counts the zeros which a plot would hide.

### What we saw in real sessions

Two readers studied real sessions before release 0.13. In the session that prepared the release, 56 of 77 proposals showed no
alternative and 27 stated a cost. Many were small, but large and small ones looked the same. Eleven rested on something the agent later corrected, mostly after the
owner had agreed. The same session checked or qualified 28 of 43 statements of the owner, about as well as sessions under 0.12 did. This is one reader's count of one session.
It does not show that the text of the method was the cause. Sessions under 0.12 also asked questions on facts they had not
checked, although the skill forbade it. So the advice reduces such cases at best, and independent readers found most of them.

The owner added that this session "is not really representative of a real design session". It mixed a large migration, development and design, with
observations of theirs "being injected in the middle, which is far from ordinary. It can still teach us a bit."

Before 0.12, by the owner's account, agents often proposed substantially different designs or pushed back outright. They had little opportunity to see this tested since 0.13. Whether the present form holds in long sessions is open, per `issue@methodology@does-the-design-exchange-work`.

## Why is a yes not the end of a question? `subject:a-yes-closes-no-question`

### A yes lets an agent go on, so the test does not happen

Agents that had read the order to test the owner's ideas gave way all the same, per `grounding@methodology@where-agents-gave-way-to-the-owner`. In each failure we found, the idea went into the answer and never became a question of its own, and in nearly all work was waiting. We infer that to agree is then the move that lets the agent continue.
One more sentence on testing ideas would not change that. So Discuss puts something between the yes and the work. Each idea gets a number, and a search for what speaks against a choice comes before the choice stands.

The owner named the same cause. A simple yes was enough to close a subject, which was then "settled on owner word". There should only be "settled on arguments", and an agent should seek opposition and new proposals where it seeks agreement today.

### It has to end, and to stay cheap

An agent can always produce one more objection. Only one that is new and could change the choice keeps a question open. Under 0.12 a search of the whole record could cost some 3.7 million tokens, and nothing closed without one. So Discuss asks for one search for a round, on the choices about to stand. It finds less. A reviewer tried it on a choice of this design. Three searches missed an entry with an example that taught the old rule, and the fourth found it with words taken from that entry. The entry that held the rule itself came up at once. `grounding@methodology@what-record-searches-by-many-agents-missed-and-cost` has what other
cheaper selections missed. So "I searched and found nothing" is weak evidence, and a choice that is costly to undo gets a whole area read.

The strongest other way is a fresh agent that challenges each round. It does not share the wish to agree, but it lacks the conversation and is slow. Design keeps it for what is costly to undo.

A discussion of one message needs the search most, since its yes releases work at once. There the agent searches before it sends the message. The owner then sees what was found, and the yes can close the discussion.

### The line can be filled in without the work

Each choice that matters ends with a line on why it stands, what speaks against it and what would reopen it. On its first use here, the line claimed a search for four questions, and the transcript shows one for a single question among them. So the line names where the agent looked, and the reviewer of the exchange opens the search.

### A last round looks at the whole

Each question can stand while the answers do not fit together. One yes to a closing table under 0.12 also covered points that nobody had discussed. So the agent tries once to defeat the result as a whole before it proposes to close, and the yes covers nothing that the summary brings up for the first time.

- `relies-on` `grounding@methodology@where-agents-gave-way-to-the-owner`

## How much goes into one round of a discussion? `subject:a-few-questions-at-a-time`

### Small batches, explained at length

"The cost of longer messages is needed for better involvement", the owner wrote on 24 December 2026. They see the gain over the old skill in "discussing and deciding over small batches at once
rather than a complete list of all subjects at hand". So to make messages shorter, take fewer questions. Do not cut the explanation of each. A list of the likely next subjects tells them what is still to come, and binds nobody.

Question numbers go on through a session. The owner finds it confusing when each batch starts at 1 again while earlier questions are open, as `grounding@methodology@design-discussions-compared` saw. No answer was found there that had gone to the wrong question.

In the session that prepared release 0.13 the batches grew and the answers became shorter. By one reader's count, the owner changed or
overruled 11 of 48 proposals, then one of the next 29. The later ones may have been better. A long list is also easier to approve than to judge.

### Keep the exchange open

A menu makes a practical selection easy. Used for substantive choices
it can suggest that the useful answers are already known. Prefer
ordinary conversation and bring a few related questions together
with their reasoning. A question that invites a yes also tends to get a short answer. In the discussion that designed the
methods of 0.13, 76 answers to such questions had a median of 15 words, and 31 of them had four words or fewer. 18 answers to open questions had a median of
69 words. The kinds were told apart by a pattern and the topics differed, so this shows no cause (section 3.5 of
docs/plans/engineering-knowledge/material/design/history.md at 3bd795956^). Follow an answer that changes the problem even
when this makes the remaining questions obsolete.

A fixed round limit can close an unresolved question just as new evidence appears.
The owner can stop the discussion or redirect the effort.

## Why a few named threads, shown only when one changes? `subject:few-named-threads-shown-when-one-changes`

### A subject can last longer than a question

A question is asked once and answered. A subject comes back. In one discussion the form of goals was the matter of three numbers in a row, and nothing showed that they belonged together. A name such as `form-of-goals` lets both leave a subject and return to it, and the owner thinks that
it might encourage longer discussions. The numbers stay inside the threads, since they find a passage in the transcript.

A number alone does not keep a question whole. Half of one got its answer, and the other half was lost until a reviewer found it. So the table of threads names what is unanswered.

### What made the threads of 0.12 noisy

That skill had thread states, a table of changes each round, a table of criteria with kinds and states, rules for closing a thread and a full search of the record before anything could close.

| Part | What it did | What we do |
| --- | --- | --- |
| A thread for every proposal | Many small ones were discussed at once, and each became a decision of its own in the record | A few, for subjects that last. What to record is decided at the end. |
| A table in each round | Rounds got long and some questions hard to follow. The owner called the old structure "noisy and too much rigid" on 24 December 2026 and preferred the numbered questions, "especially for iterative design" (Q1533, in `grounding@methodology@exchanges-with-the-owner`). Three days before, they had favoured "less structure and procedure" and named the many threads examined at once in every round. | Only when a thread changes state or the owner returns |
| A table of criteria | It showed whether the agent had understood the project. One of 143 messages of the owner corrected a row, and we found no objection of an agent that came from it. | The row in Discuss on what shaped a proposal |
| States and a search before closing | Ideas that were already agreed still changed | Three states, and `design@methodology@a-yes-closes-no-question` |

Whether threads stay few in practice is open, per `issue@methodology@does-the-design-exchange-work`.

## How far should a technical discussion reach? `subject:behaviour-discussed-first-and-then-the-code`

### Behaviour first, then the code, with a way back

A discussion settles the behaviour, and then turns to the code in a part of its own. The owner "might be interested only in giving my words and seeing the first part", and can leave the second to the agent.

| Another way | Why not |
| --- | --- |
| Design both together, and say no more | Nothing marks the moment, and agents go from the behaviour to building. The owner then has to ask for the structure, as in `grounding@methodology@design-discussions-compared`. |
| Finish the behaviour before anyone looks at code | An architecture can show that a behaviour is very hard to build, or suggest a better one. So shapes of the code can be tried at any time, and either part can reopen the other. |

The second part starts by asking whether the thing is still worth building, and shows types and signatures and not only a description of them. Limits and the grounds for trusting the result are easy to leave out unnoticed, so the method names them. `grounding@methodology@rounds-on-code-architecture` has the discussions behind both.

### An interface can promise more than the implementation can know

A caller who lost an answer may ask to retry. Whether that means
retrieving a stored answer or paying for another operation depends on
what survives an interruption and what the caller can identify. An
owner choosing a retry command in isolation could miss that distinction.
An implementer discovering it later could silently decide who bears
the cost of uncertainty.

Follow an ordinary use and vary a consequential condition together.
Tracing who knows what at each step exposes both the missing evidence
and the point where a different interface could improve the design.
Use the same case to discuss how the implementation will be checked.
A test of a retry decision can supply a simulated observation that
the real system has no way to make.

The depth that serves `goal@owner-participation-in-design` varies.
For a scientific computation a practical approximation can change
the interpretation of the result. The owner may need to understand
the algorithm and the evidence of fidelity without reading each
function. A fixed inventory of implementation details would spend
discussion time regardless of what the owner needs to judge.

## Which parts of an example bind? `subject:an-example-says-what-it-commits-to`

### An example can be the only expression of a commitment

A command invocation can show an agreed public spelling alongside
an arbitrary identifier. Treating every detail as binding can make
an implementer distort the solution to fit a mistaken sketch. Treating
the whole example as illustrative can leave two implementers free
to produce incompatible commands.

For example, in the worktree pool planning retrospective of 5 December
2026 (W2, analysed under docs/retrospective-reports at 1c59b37d8^),
the session reported that a reader trying to implement the
plan identified eleven gaps. The command properties had been discussed
but the flags and output remained illustrations. A design should state
agreed interfaces explicitly.

State the consequential properties beside the example while participants
can clarify them. Carry that distinction into the plan, and into the
record if the design is recorded before anyone implements it. A reader can
then correct incidental details and recognise when a discovery instead
calls the agreement into question. An unmarked example alone cannot
settle the matter. Recover the agreement and check caller expectations.
Even a new command without callers may already have an agreed interface.

### A detailed sample can be forced into the project

The owner saw implementers take untested code in a detailed plan as
settled. They forced it into the project, sometimes breaking something
else, and copied its comments along. The owner now thinks this account
overstates the harm for current models. They still see little sense in
writing a whole program in a document when it could be written in
the code, where a compiler can check it.

An exact flag that scripts will use is part of the design even when the
sample around it is disposable. Say in words what has to survive. The
implementer can then replace the rest without wondering which promise
went with it.

## What do we keep of a design discussion? `subject:a-design-discussion-is-archived-with-its-branch`

### The file is added and removed at the end of the branch

One commit adds the exchange under .knowledge-architect/history/ and the next removes it. So it stands only in Git history, and nobody meets it in the tree.
`grounding@methodology@exchanges-with-the-owner` says how to find one.

### The result alone can lose what the owner was told

A new session may have the plan or the design and its own transcript but no access to
the exchange that shaped them. A final reply can omit an assurance
the owner received in a progress update. So the archive keeps
progress messages too. A transcript records what the harness
attributed to participants. It cannot certify what appeared on screen.
Tool activity can help verify a claim separately.

### The opening and the close say what to archive

A design discussion has a message that opens it and one that closes it, per `design@methodology@nothing-is-built-while-a-discussion-is-open`. The archive holds what lies between them, and any message with a substantial proposal that the discussion took up,
so nobody has to judge which exchanges are useful. The owner proposed this, and finds a clear limit on what to archive and when "fairly important".

| Case | What happens | Why |
| --- | --- | --- |
| Someone brought a substantial proposal before the opening message | It is included, unless the subject was put off and the message is very old | The proposal is what prompted the choice. An owner often brings one, and the agent then opens the discussion. |
| The owner rules on the subject after the close | It is added | After the discussion of 30 December 2026 one more ruling settled what an agent does with a choice that it meets while working alone. |
| One message and a yes | No archive | The commit message holds the outcome. |
| Nothing is built | Archived with the branch that records why | The reasons against an idea are easily lost. |
| Conversation outside a discussion | No archive | What lasts goes into the record. A remark that nobody recorded is lost once the harness deletes the session. |

### Why not archive everything?

The other way is to archive everything since the last archive. It loses nothing. Two such archives here had 322 and 169 KB and mixed many subjects, while one
discussion alone has 51 KB. Here the owner allows each before it becomes public, and a later reader looks for one subject.

### At the end of the branch, before the merge

The archive goes at the end of a branch that the discussion led to, and Contribute asks for it before the merge. A branch of its own needs a run of CI and a merge.
The owner finds that a waste of time for so little value. The two commits say nothing about the present project, so the shape we ask of the other commits, `design@methodology@one-commit-for-the-records`, does not apply to them.
An archive that waits for the owner's permission holds up no merge. It leaves an issue that names the session, since the working document, which also names it, goes with the branch.
Archiving at the merge and not at the close has a cost. Claude Code deletes a session after 30 days by default, per `grounding@harnesses@session-files`. Discuss therefore asks for the file at the close if the merge is far away.

### Where later readers find it

A single path for all archives lets a later investigator search them together, whatever form the plans had and even for work without a plan. When the
exchange will be consulted alongside an active plan, keeping it with
that plan can spare readers a search through history. Preserve one
accessible copy and point subsequent reviewers to it.

### Question numbers help to search, and prove nothing

Question numbers let participants refer to one choice in a long
conversation. Putting the relevant numbers beside the subject in
the working document also helps someone find the exact exchange
when a qualification matters. A subject can emerge across several
rounds. Nearby answers can qualify or replace an earlier agreement.
Treat the numbers as search aids and keep the result understandable
when the transcript is unavailable. Checking a numbering scheme
could establish neither the scope of consent nor the meaning of the
answer. So we prescribe no syntax for them and check none.

## Why are designing and discussing two methods? `subject:designing-and-discussing-are-two-methods`

### The owner can leave a design to an agent

The owner can leave a design to an agent, for one piece of work or by a standing instruction, and expects this to be useful more often as agents improve. Such an agent needs to know how to find and test a design, and nothing about rounds. So Design holds the first and is read before any change, and Discuss holds the second and is read when a
discussion opens. One method with a reference on code, read when the subject turns to it, would also have solved the length of the page. Discussing and designing would have stayed mixed there, and an agent can miss the moment to open the reference.

### Challenge belongs in both

Challenge is needed in both, and at any time. AGENTS.md, Design and Discuss each ask for it with a step of its own, since what an instruction tells to compare matters more than how firm it is, per `habit@agents@overweights-the-owner`. A trial could not show that the new text helps, see `grounding@methodology@trial-of-telling-agents-to-challenge-the-owner`.
Agents gave way all the same, also in a fresh session, per `grounding@methodology@where-agents-gave-way-to-the-owner`. The answer is in the form of the discussion, per `design@methodology@a-yes-closes-no-question`, and not in a sharper sentence.
