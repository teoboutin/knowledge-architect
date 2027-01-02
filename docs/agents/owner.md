# The owner's words and goals

## A mild yes becomes the owner's decision `subject:overweights-the-owner`

### Counted. Two in five citations of the owner were approvals of the agent's own idea

An agent proposes something, the owner answers "yes" or "that looks right",
and the agent writes that the owner decided. Its own argument comes back
looking like independent support. The next agent then treats the choice as
untouchable. In conversation the same habit makes an agent agree with a
mistaken remark or drop a sound objection.

An audit of the designs written in one week of early October 2026 gave the figure above, per
`grounding@methodology@misattributed-owner-words-and-conflicting-rules`. The owner calls the resulting
designs "a critical defect in the past". They hold that agents are trained to put
excessive weight on what users say, and rank this habit first.

### It came back when the instruction got softer

0.12 wanted an argument under each design and had readers look for wrong
attributions. 0.13.0 explained the difference between an approval and a
ruling and left the judgement to the agent. On 25 December 2026 an agent
answered "That looks right for the behaviours" as a ruling, then stretched
it over something the owner had not been told.

### It knows better and does not say so

Published studies show the same in conversation, per `grounding@methodology@following-a-wrong-user`. Coding agents acted on a
user's false reason although their own tools had just shown that it was false. A vague answer made it
worse, and a remark was often taken for an instruction. The rates differ greatly between models.

### What helps

- A step between the owner's yes and the work, per `design@methodology@a-yes-closes-no-question`. Agents gave way an hour after reading an order to test ideas, per `grounding@methodology@where-agents-gave-way-to-the-owner`, so a sharper sentence alone is no remedy. Nobody has seen yet whether the step helps.
- An instruction that says what to compare the owner's words with, and to
  say so before acting. A trial of ours could not show a difference in short exchanges, `grounding@methodology@trial-of-telling-agents-to-challenge-the-owner`. In those studies it worked far better than a call to
  be careful.
- A test on the sentence, which asks for no judgement of what the owner
  meant. Take the owner out and see whether a reason is left. See
  `design@methodology@designs-rest-on-argument`.
- A reader who compares the exchange with the result.
- Asking for a reason in each design has a cost. An agent that has none may invent one.

## "I think" gets lost on the way to the record `subject:drops-the-owners-hedges`

### Seen. Reviewers caught it in several projects

The owner writes "I think", "likely" or "a good part of", and the record
states it flatly. A tentative remark then reads as a firm requirement. The
words can be nearly a quotation, so the text looks faithful.

Session reports from October to December 2026 name the slip in three
projects. On one occasion the transcript reviewers of all three branches of a session found it.
It came back while the 0.13 handbook was being drafted, when "I believe" and "I think
initially" had disappeared from accounts of the owner's views.

### What helps

Comparing the sentence with the owner's own words. Rereading the record alone
shows nothing wrong. The reader who compares the exchange with the result is
the one who found it in several of the reports.

## One reading of a goal is presented as the only one `subject:settles-a-goal-by-one-reading`

### Seen. Two cases in detail, found in review

The words of a goal allow two readings that lead to different designs. The
agent takes one, often without noticing the other, and reports that the goal requires its
choice. The owner hears a consequence where there was a decision.

In one case of November 2026 the question was whether a project without Rust
is one we build for. The session answered it alone, and a reviewer noticed. In another the
chosen reading contradicted the one that three designs already used.

### What helps

Naming the goal, the reading and the other reading when reporting the choice. The owner had asked
for this. It depends on the agent noticing that
there are two, so an independent reader of the goal finds more.

## The agent settles alone what was the owner's to decide `subject:decides-for-the-owner`

### Seen. Four sessions between October and December 2026

The agent meets a choice that the owner reserved or already made. It reads the situation in the way that lets the work go on, and does not
tell the owner.

- It overrode a ruling on its own reading of it.
- It put defaults to the owner, got no answer and carried them toward the merge.
- A condition that should have sent the choice back to the owner was met, and the session settled it.
- A plan contained a commitment that nobody had shown the owner, and the session that carried out the plan followed it.

Reviewers caught these four before the merge. The instructions said each time what goes to the owner. In the second case the rule of 0.12
let the agent build a default that it had put to the owner, and held the merge until they ruled. We do not know why it went on. Today what an open design
discussion is about waits for the owner, per `design@methodology@nothing-is-built-while-a-discussion-is-open`. Elsewhere an unanswered choice
within the agent's discretion waits with the merge only where that would reach users at once or be costly to undo, per `design@methodology@an-unanswered-agent-asks-again-and-may-go-on`.

The sessions worked under 0.12 or earlier. A loss by mistake is another habit, see `habit@agents@loses-conditions-in-a-rewrite`.

### What helps

A reader who compares the exchange with the result, and a reader who compares the work with the recorded designs. They found most of the four.

For a plan that holds an unseen commitment, Plan asks whoever takes it over to look whether the owner has seen it. We have not tried yet whether agents do.

Telling the owner afterwards does not make up for it. Only they can lift an instruction or give up a choice they reserved.

Asking about everything is no remedy either. The owner wants agents to decide more by themselves, per `goal@extensive-agent-assistance`. For a
choice that is the agent's to make, saying what it chose is enough, since the owner can then correct it.

## Agents build as soon as the owner seems to want something `subject:rushes-to-build`

### Seen. The owner reports it from several projects

Agents have "a very strong habit, train into them, of wanting to jump to implementing everything the owner seem to desire". The better design is then never looked for. In two sessions of late December 2026 the work began within minutes of a yes, per `grounding@methodology@design-discussions-compared`.

They also challenged the owner much less once a design discussion was over than while it was open.

### What helps

- A discussion that both can see is open, and nothing built on its subject until the owner closes it. See `design@methodology@nothing-is-built-while-a-discussion-is-open`.
- A search for what speaks against a choice, between the owner's yes and the work it releases. See `design@methodology@a-yes-closes-no-question`. Nobody has seen yet whether it helps.
- A question that a trial has to answer, named before the trial.
