# Do our goals still say what the owner wants, and how did we find out?

This report covers two questions. The first is whether `docs/goals.md` at
cd7e4d68b matches what the owner said across the archived discussion,
including later reversals. The second is which ways of working changed
that result, and what other projects could learn from them.

## Conclusions

**The goals are faithful as a set.** I found no goal that contradicts a
ruling and no agreed purpose that has clearly disappeared. I would not
reopen the set.

**One pair of goals could mislead a real decision soon.** The owner now
doubts the project's own orchestration manager. Two goals sit next to that
question and only one of them could block a retreat. The doubt is
recorded only as a question in an active working plan. See finding 1.

**The current foundations reference already teaches most of the reasoning
tests.** What it lacks is mainly about how those tests fail, how a review
can damage a goal, and how to compare a finished draft with what
the owner said. The project's own design record explains much of this
already, but an adopting project does not receive that record.

**The most useful lesson for an independent foundations review** is that
two different jobs were done by separate readings. One reading asks whether
the text is sound. Another asks whether the text kept what was agreed.
The second found losses that the owner's own reading and an earlier
independent reading had not reported.

## How to check this report

The archive is recoverable from the repository.

```sh
git show 9f2fed3d1:.knowledge-architect/history/engineering-knowledge/README.md
```

L numbers are the locators printed on each message. Question numbers
restart. An early series runs from Q1 to Q14 between L96 and L4263. The
series used here restarts at L27231. Always read a Q number with its L.

A short follow-up exchange from L103269 to L103726 is archived separately
at 3b68cb00f. I read the owner's messages there and searched the rest for
goals, foundations and orchestration. Nothing in it changes a goal.

I label claims as follows.

- **Fact** means I read it in the archive, the history or the current files.
- **Inference** means I conclude it from those facts.
- **Gap** means I could not establish it.

# Part 1. The goals compared with the owner's intent

## What has changed since adoption

The revised goals landed at b587c252d on 19 December with 26 goals. Two
later commits changed them, and both follow explicit rulings.

| Commit | Change | Ruling |
| --- | --- | --- |
| 2d1f447a0 | Preserving knowledge became building on established understanding | Q661, L63281 |
| 3f8e66cf7 | A common development workflow became the 27th goal | L75728, then Q922 at L75872 |

Every other goal has kept its 19 December commitment. Later statements by
the owner are therefore the main place to look for drift.

## Finding 1. The orchestration doubt needs a home that outlives the plan

**Would it change a decision?** Yes. It bears on whether to keep, shrink or
retire a large part of the software.

**The goals in force**

| Goal | What it commits to |
| --- | --- |
| `former goal independent-agent-delegation` | The benefits of native delegation, with comparable operational quality |
| `former goal compose-agent-and-mechanical-operations` | Our own developers can combine agents, project knowledge and mechanical operations in a program |

**What the owner said, in order**

1. At L38706 parallel work and proper resumption were called first class.
   The owner added that if we could not match the quality of the harness's
   own subagents, going back to something else might be better.
2. At Q227 (L39256) the owner agreed that programmatic composition was
   important. The proposal had kept public programmability by consumers
   outside the commitment.
3. At L100405 the owner began to think that writing our own orchestration
   manager "might have been quite excessive". They called it a very large
   commitment, found a simple native agent reading a role file reasonable,
   and saw a rarer need for many subagents at once.
4. At Q1361 (L100450) they agreed to reconsider, and parked it.

**What follows**

- The first goal does not require a manager. Its text asks for a quality
  of delegation, and native delegation could supply it. Citing this goal
  as proof that the manager must stay would be a misreading. (Inference)
- The second goal is where a conflict could bite. Programmatic composition
  might survive in a much smaller form, or it might need the owner to
  withdraw or narrow the goal. (Inference)
- The later statement is a doubt and not a ruling. Both goals remain in
  force. A contributor who dropped the manager on the strength of L100405
  would be acting without the owner's decision.

**The practical weakness.** The parked question appears in
`docs/plans/engineering-knowledge/investigation.md:1220`. I found no
mention of it in the roadmap, the root issues or the orchestration issues.
Outside that plan, no tracked file cites either goal. When the plan retires,
someone extending the orchestration component could find two goals that seem
to support the investment and no sign that the owner is uneasy about it.

**For discussion.** An issue owned by the orchestration component could
carry the question. A useful way to frame it would be to list what the
manager is actually used for, then ask which of those uses the owner would
miss under native delegation. The goals need no edit before that.

## Finding 2. The joining of two kinds of knowledge has uncertain authority

**Would it change a decision?** Possibly, if someone proposed shipping only
the methods or only the documentation model as the product.

**Facts**

- At L27238 the owner called the separation between methodological and
  project knowledge very important for explaining what we ship and why.
- At Q17 (L27729) they answered "I think yes" to treating the two together
  as a defining purpose.
- The adopted text states it in the introduction, with a table. No goal
  carries it, although goals exist for each half.
- The owner accepted the later inventory at Q59 (L28697) without a separate
  goal for it, and then read the whole draft at L39392.

**Assessment.** This is weak ground for adding a goal. The omission passed
two readings by the owner. The open point is narrower. Nothing says whether
the introduction of `docs/goals.md` binds a designer as a goal does. The
same question applies to the paragraph on priorities, which rests on an
explicit ruling at Q61 (L28697) but has no identifier to cite.

**For discussion.** Ask the owner one concrete case. If an adopter wanted
the methods without the documentation model, would supporting that be a
welcome extension or a different product? The answer would settle whether
the introduction only explains or also commits.

## Later statements that refine design and leave the goals alone

| Later statement | Goal it touches | Why the goal can stand |
| --- | --- | --- |
| Participation matters most when a change affects how goals are fundamentally delivered. A small question needs no discussion. Q1362, L100597 | `goal@owner-participation-in-design` | It explains what "consequential" means. The Design method now opens its discussion of scope with this, following L100660. |
| Whether capability outranks migration effort at stability is reserved. L51238 | None | No goal claims it. The 0.x ranking is in the migration principle, and `issue@knowledge-architect@migration-cost-at-stability` holds the open question. |
| A default procedure that projects can override is fine. Q929, L75979 | `goal@common-development-workflow` | "Rely on common ways" could be read as uniformity. The project-specific goal and the handbook's replaceable parts prevent that reading. |
| Failure under adversarial conditions is sometimes acceptable. L42360 | `goal@the-workflow-leads-to-better-code` | The goal asks for software that behaves as intended and sets no level of robustness. |
| A large record can be acceptable if readers can navigate it. Q661, L63281 | `goal@lifetime-economy` | The goal already protects understanding against savings. |

There is one tension worth knowing about. Extensive assistance "with limited
supervision" and active participation can look opposed. The discussion
separated supervising execution, which should shrink, from taking part in
design, which should be encouraged (L32111). The goals preserve both ideas
in separate entries. The priorities paragraph does not mention
participation. Someone optimising for fewer interactions could therefore
cite the first goal and miss the second. I found no case where this has
happened, so I would treat it as a reading to test in review.

## Rulings I checked and found represented

- Rust as a priority that leaves room for other languages. Q18 at L27729
  and L27238. See `goal@rust-projects`.
- Small teams and large projects separated from Rust. L39392 and L39541.
- Economy that never undermines quality. Q16, L27729.
- Exploration by people kept apart from publication. L27238 and Q38, L27860.
- Adoption while knowledge is still missing, with recovery left to the
  adopter. Q20, L27729. The limit on our help lives in design.
- Voluntary contribution of experience. Q37, L27860.
- Knowledge reused across projects for better software. Q36, L27860.
- Participation as a purpose of its own. L32088 and Q101–102, L32118.
- Independent use of gates, mutation and history tools.
- Git and linear history kept out of the goals. Q19 at L27729 and Q240 at
  L39668.

## Weak grounds for reopening a goal

These arguments may come up. None of them alone shows a problem.

- **There are 27 goals.** The number says nothing about whether two of them
  conflict or one is missing.
- **A goal is rarely cited.** The analysis at L27710 concluded that citation
  counts say little about importance. Few citations are a reason to look at
  delivery and use.
- **Several designs would satisfy it.** That is the freedom a goal should
  leave. Agreed at Q41, L27936.
- **It is not implemented yet.** The introduction says some capabilities
  are still to be built.
- **The owner only approved an agent's wording.** Approval settles the
  commitment. It does matter when someone claims to know the owner's reason.
- **The sentence could be tighter.** Tightening is how the previous set
  went wrong.
- **Changing it would need much documentation work.** The owner ruled that
  this cost can affect timing but cannot justify dropping a better idea.
  Q50, L28035.
- **The owner expressed a doubt.** A doubt is a good reason to ask.

# Part 2. What changed the outcome

Each case gives what happened, why it worked and where it stops working.

## Ask what the owner would still want

**What happened.** At L27231 the agent proposed imagining a better way to
reach every other outcome without the disputed property. Would the owner
still want the property? The owner adopted it at L27238 and applied it
to Rust. They hold it as a personal choice even though arguments exist too.

**Why it worked.** The owner had first described a goal as something that
cannot really be defended (L27209). Taken literally, that would remove any
goal someone could explain. The test moved attention from whether a reason
exists to whether the commitment depends on winning the argument. The owner
later confirmed that goals can have reasons (Q39, L27936).

**Where it failed.** Asked about storing records in the repository, the
owner called the experiment "kinda flawed" (Q64, L28758). The alternative
was described as having all the benefits, but running a second service was
the very cost that bothered them. The agent recognised at L28809 that the
question can silently erase the cost that matters.

**Current reference.** It includes the operating cost and the separate
service. It does not say that the perfect alternative is itself the trap.
A reader sees an instruction to add a cost and may miss why the owner's
answer could be meaningless without it.

## Ask whether an outside contribution would be welcome

**What happened.** The owner supplied this test at Q19 (L27729). They would
merge a contribution supporting something other than Git or linear history
if it did not conflict with the rest. The restriction existed so that
designs would not be judged wrong for failing outside those conditions.

**What it changed.** Git and linear history left the goals and became
operating assumptions. The agent then distinguished required support, cases
outside the promise and cases positively excluded (L27929).

**A valuable next step.** The team checked a decision that had relied on the
old scope goal. Refusing to rewrite a range containing a merge still stood,
because replaying a merge as an ordinary commit would lose ancestry
(L28596). Reclassifying a goal therefore meant asking which dependent
decisions had an independent argument. The reference tells readers to follow
incoming references. This case would show them what to ask on arrival.

**Limit.** The contributor in the test brings free work that burdens nobody.
Real support often has a continuing cost.

## Separate a purpose from its current form

**What happened.** An old goal asked for a rendered site with links. Asked
about it, the owner said they had never clarified that goal well enough
(L27238). They now imagined an interactive viewer and wanted user
documentation too. Two purposes emerged, exploration by people and
publication for independent readers.

**Why it worked.** The question was whether the goal was still wanted, not
whether it was well worded. A wording review could have perfected
the site requirement.

**Current reference.** It teaches this case well.

## Trace the history of a disputed goal

**What happened.** The owner objected to a goal against restating knowledge
and suggested looking at its history (L27805). The investigation (L27853)
found a real problem. About ten restatements had contained nine
inconsistencies. It also found that independent review had made the goal
steadily more specific until the owner intervened.

**What it changed.** The absolute prohibition was dropped, while the
evidence of drift was worth keeping. The history also showed that running
the existing goal review on the new goals could reproduce the failure. The
method was therefore redesigned first.

**Limit.** History explains why a goal arose. It cannot say whether the
owner still wants it.

## Notice when review rewards specification

**What happened.** Successive reviews of two draft goals gave 9, 13 and 6
findings. Each repair added conditions, and each condition gave the next
reader something to question (L27929). The method already told
authors to keep design out of goals, and the drafts passed its test. The
owner recognised the shape of a specification given to a contractor
(L27936).

**What it changed.** A reviewer now has to show a material consequence
(Q41, L27936). Removing a claim, relocating it, finding the answer
elsewhere or accepting discretion came before adding words.

**Current reference.** It asks for a concrete case and lists several
responses. It omits the pattern itself, so a caller who receives a third
round of reasonable findings has no warning that the review may be causing
them. The design record explains this in
`design@methodology@review-goals-as-a-set`, which adopters do not receive.

## Compare the finished draft with the original exchange

**What happened.** The owner read the whole draft, judged it fairly good and
still wondered whether an argument had been forgotten. They asked for
independent readers to compare the draft with the discussion (L39392).
Two readers did so and their findings were checked at source (L39541).

| What they recovered | Why it mattered |
| --- | --- |
| Agents make thorough documentation affordable, as well as necessary | Both readers found it. It explains much of the project's identity. |
| Contributors should be told of constraints they had no reason to suspect | An agreed commitment had faded into ordinary search. |
| Adopters can build their own tools on the knowledge model | An agreed commitment had shrunk to custom checks. |

An earlier reader had caught another weakening. Giving owners an
"opportunity" to participate would have allowed a workflow that left them
out unless they intervened (L39364).

**Why it worked.** A weakened sentence usually reads well. Only the exchange
shows that something stronger was agreed.

**Limits**

- Readers can revive or challenge settled matters. One questioned
  programmatic composition, which the owner had just confirmed at Q227.
- The agent stated that the wording revised after the first reading had no
  second independent reading (L39385).
- This requires the exchange to survive. A project with only a summary can
  check the draft against the summary.

**Current reference.** It asks for examination against the owner's
statements. It does not name what tends to go missing. Useful leads would be
a motivation that explains the project, a verb that became weaker, and two
capabilities merged into one.

## Expect some purposes to arrive late

**What happened.** On 17 December the owner saw nothing missing from the
inventory (Q59, L28697). The next day they returned with a deeper reason
for discussing design (L32088). An agent could obtain missing facts through
a form, yet the owner wanted to understand the project by taking part.

**What made it a goal.** The agent asked whether participation would still
matter if explanations afterwards were excellent. It would (Q101, L32118).
A follow-up on depth separated interfaces, data and testing from the detail
of each function (Q102).

**Lesson.** The questionnaire had ended honestly and was still incomplete.
Distance and ordinary work produced the missing purpose. A project
benefits from an easy way to reopen its foundations soon after first
writing them.

## Ask which decisions would fall together

**What happened.** Several expectations about owners were being retired one
by one. The agent asked what would need reconsidering if the shared
expectation failed. The owner then told the story behind it (Q239, L39668).
Early agents had filled the methods with precautions against an owner who
refuses, forgets or changes the subject.

**What it changed.** One assumption about good faith survived with its
reason. It tells designers which difficulties not to design around.

**A related distinction.** The owner was confused by an example about
discussions fitting in one session (Q48, L28006). Separating a measurement,
a report, an expectation, the decision to rely on it and the resulting
design resolved the confusion (L28028, accepted at Q49, L28035).

**Risk.** An assumption can become a wish about how the owner ought to
behave. The project then adapts the owner to the design. Asking what
happens when the expectation fails helps expose this.

## Ask whether the goal can be reached at all

**What happened.** In another of the owner's projects, a goal said that
loading a saved state should reject impossible states (L42360). As the
domain grew, deciding what was reachable became impractical. Agents and
adversarial reviewers kept adding validation. The owner's rough
estimate was about 15,000 lines, possibly including tests. They eventually
found the capability unnecessary and removed it.

**Lesson.** Each addition served the goal. Repeated findings of the same
kind, together with growing cost, were evidence about the goal. The
reference tells readers to raise an unachievable goal. It does not
describe how one looks from inside the work.

## Check what later decisions claim from a goal

**What happened.** The owner observed that decisions often cited the goal on
owner authority when they merely recorded something the owner had decided
(Q97, L29141). That goal explains how the methods should treat owners. It
does not justify every choice an owner makes.

**Related evidence.** An earlier audit, reported at L27710, found that about
two in five of the owner citations it examined were approvals of an agent's
position. Many were batch approvals, presented so that the position could
appear to come from the owner. I did not recover the audit itself.

**Lesson.** The meaning of a goal includes what readers do with it. Sampling
a few decisions that claim its authority can expose a misreading that no
review of its wording would show.

# Part 3. What seems to transfer

| Likely to help other projects | Specific to this project |
| --- | --- |
| Testing what the owner independently wants | Rust, multiple harnesses and small teams |
| Distinguishing unsupported from unwelcome | Git and linear history as the conditions we chose |
| Recovering the need behind a required form | A viewer, and publication for independent readers |
| Comparing the draft with the original exchange | Keeping 27 goals in one document |
| Looking at decisions that rely on a goal | Repository storage for records |
| Reopening after some real use | Participation as a purpose in its own right |

The last row needs care. This owner wants to understand how their software
works. Another owner may want only the result. The shared Design method
teaches participation to every adopter, which is a choice this project has
made. A foundations discussion elsewhere can ask what the owner wants to
understand, without assuming the answer.

The transfer itself is a hypothesis. The evidence comes from one owner, one
project about methodology and capable agents. That owner enjoys long
discussion and reads the whole goal document every time (Q43, L27977). An
owner with less time may give shorter answers that carry less evidence of
intent.

# Part 4. Points to discuss

None of these needs to become a required step. I put first those that
address an observed failure missing from the shipped text.

1. **Explain how the main test can mislead.** The storage case could show
   that an alternative with every benefit may hide the owner's real
   objection. One or two sentences might be enough.
2. **Describe the review spiral where a caller would meet it.** The useful
   signal is that new findings concern wording added by the last repair.
   Should this sit in the reference, in the reviewer role or in both?
3. **Teach the comparison with the original exchange.** Could the role
   suggest looking for weakened verbs, missing motivations and merged
   capabilities? It already asks for missing purposes and accidental
   exclusions.
4. **Show a review of a goal through its uses.** A reviewer could follow
   two or three decisions that rely on a goal and ask whether it supports
   them. The merge example shows that a decision can survive the goal it
   cited.
5. **Say what a late doubt means.** Finding 1 is a live example. The
   commitment stays in force, the doubt deserves a durable place and nobody
   should present it as a reversal.
6. **Give an unachievable goal a recognisable shape.** Repeated defects of
   one kind and rising cost can prompt the question before the owner has to
   notice it.
7. **Make origin visible when it matters.** A contributor reconsidering a
   goal can benefit from knowing whether the owner volunteered a reason or
   accepted one. Recording this everywhere would be wasteful.

I would leave out a fixed list of discovery questions, a required number of
readers, a limit on goals and any target for clean review rounds. The
archive contains direct evidence against treating the last as completion.

## What an independent foundations reviewer needs

- The exchange, including the answers and what happened afterwards. A list
  of rulings hides hesitation and later qualification.
- The whole set of goals, because gaps and conflicts lie between entries.
- Permission to conclude that nothing should change.
- A clear distinction between an owner's ruling, an approval, a preference
  and a doubt.
- A few decisions that rely on the goals.

A reviewer who receives the caller's list of suspected problems will tend to
examine that list. This is a judgement about method. The archive does not
test it.

# Coverage and limits

**Read in full.** All 612 owner messages in the main archive, all goals, the
foundations reference and role, and the design subjects on goal authority
and on setting and reviewing goals.

**Read with the surrounding agent messages.** The goal discussion around
L27090–28132 and L28596–28847, the participation exchange around L32088, the
goal and assumption drafts around L38706–39822, the workflow goal around
L75721–75982 and the closing discussion around L100398–100660. Some long
messages were cut in my reading at L62754–62764, L63203–63274 and near
L100660. Elsewhere I read agent messages only through searches or the
owner's replies.

**Gaps**

- The archive omits tool calls and results. I cannot confirm what
  readers received, only what the agent reported.
- I did not retrieve the draft documents the readers compared. I rely on the
  account at L39541 for what was missing from them.
- I did not measure how the goals affect current work. My claims about
  possible misreadings are inferences unless I cite a case.
- I ran no project commands and changed no tracked file.

I read an earlier review of the assumptions and principles in the plan's
material after forming most of the conclusions above. Its three leading
findings on irreversible loss, cooperation and migration ranking are
addressed in the current text. I did not read the reports of the other
investigators working on this assignment.
