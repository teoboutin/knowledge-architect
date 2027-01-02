# Setting and reviewing goals

## How can a discussion help an owner form a purpose? `subject:forming-a-purpose`

Asking what the owner wants presumes they already know. An owner
can describe a difficulty in detail and still have no view on what
the project should promise to do about it. A draft based on existing
software can quietly give today's solution the authority of a goal.

### What changes when someone sees a consequence?

In a November retrospective the owner reported forming an intention
while examining what a proposed rule would mean for each crate.
Applying it across the project exposed a default that ran the wrong
way. See the cli-on-top analysis of 6 November, W1, in the parent
of 2295bd4d1 and the issue added there about discovering an intent
the owner does not hold yet. The issue records the reversed default.
The owner set aside an extra discussion before drafting when component
goals disappeared. A short draft could itself show the consequences.
See the goals-at-the-root milestone at 82b493a51, thread
goal-discussion-before-the-draft and arguments 61 and 64.

After finding nothing missing in our proposed goals, the owner
returned with a deeper reason for participating in design. They
illustrated it by imagining agents building every requested feature
while the owner understood almost nothing of the implementation.
We do not know what brought the purpose to mind.

We then imagined that excellent explanations afterwards gave the
owner just as much understanding. They still wanted to participate.
The comparison clarified a purpose the owner had brought back to
the discussion. It did not elicit that realisation in the first
place. This is what one owner wants for their own projects.
`goal@owner-participation-in-design` asks agents to offer the opportunity, and each owner
chooses how far to take it.

### The occasion can arise during ordinary design

Someone who sees a disagreement about an interface may have no
reason to open advice on setting goals. Help them recognise when
the disagreement raises a question about what the project is for.
The Foundations reference can then help the participants develop
an intention together, alongside discovering wishes the owner can
already express and examining what a draft would commit them to.

### Why offer a purpose the owner never mentioned?

An owner can explain several requests without having considered
what they could achieve together. The agent can also see a use
outside those requests. Presenting either as the owner's own words
can make an attractive suggestion look settled. Explain whether
we are interpreting what the owner said or offering a new aim.

A rough draft can expose a consequence more cheaply than an abstract
question. In the October goal-standard-and-review spec at 7bde2e74e,
Rootpoint cases R2 and R3 show how excluding collaboration could
also exclude working with an agent. The handbook adapts the case
to invite a correction while the purpose is still taking shape.

The opposite risk appeared in the Ventus shared-service retrospective
of 4 December, W1 at 471d7f334. Suggested answers to individual
cases accumulated as requirements until the owner objected. A draft
intended to provoke a reaction can deliberately reach too far.
A draft offered for approval has to show what we actually intend
to preserve. Keep these uses distinct.

## Keep goals open to better ways of reaching them `subject:goal-one-meaning-any-breadth`

### A goal can be clear and still admit many designs

A website, an editor integration and a desktop viewer could each serve
`goal@human-exploration`. A reviewer who notices this has learnt how much
freedom the goal leaves. The wording has a defect if two contributors
could read it as asking for different outcomes. See
`grounding@methodology@goals-stay-precise-without-naming-a-solution` for the same distinction in other
fields.

An earlier standard blurred the two. Wherever a goal spoke of all or any
of something, it had to say exactly which. The owner reported that reviews
tended to narrow a goal to the one shape that matched their intent.
A detail settled that way binds every later design although nobody
compared it with an alternative. Leave such a question to design, where
a better argument can change the answer.

The cost is that two contributors can resolve an open point differently
until a design settles it. We accept that because the design can be
revised without asking the owner to change what the project is for.

### A faithful summary can still commit the project too far

An owner may express a long-term purpose through several requests.
Limiting each goal to what the owner said on one occasion would
prevent us from distilling that purpose. Yet when the participants
share a good understanding, both can read it into the draft and
miss what the words would mean to someone else. The owner described
this risk in the October goal-standard-and-review spec at 7bde2e74e,
arguments 34–35 and 38.

Try applying the wording beyond the examples that inspired it.
Rootpoint case R4 in that spec records a correction from one readable
text file to allowing binary assets beside it. The handbook invents
a motive for the example so a reader can try separating readability
from portability. Either could matter independently.

The older goal-setting skill required a boundary block for each
goal. We retain the distinction between what a goal requires,
permits and rules out. Asking those questions can expose a hidden
commitment. Requiring a disposition of each case risks drawing
design back into goals. In the Ventus shared-service discussion
one answer about allowing partial deletion led to six proposals
about how to handle it (account in the message of 8d58ac30c).
A case can settle the meaning without belonging in the goal.

### Explain why the owner cares

The reason behind a commitment helps a reader apply it to a case nobody
foresaw. It can matter as much as the commitment. An explanation of what
the owner wants belongs with the goal. A factual claim that supports it,
such as how often agents lose track of a constraint, can be wrong while
the goal stands. Keep the evidence for such a claim where someone can
correct it without reopening the goal.

Component boundaries can change without changing the project's purposes.
A goal phrased around today's components would have to change with them.

### Give the meaning room on the page

We once limited each goal to between two and four sentences. Of 31 goals
drafted under that limit, nine exceeded it and 51 of their 129 sentences
ran past 40 words. The figures are in
`grounding@methodology@counts-from-drafting-and-reviewing-goals`. The limit probably pushed
lists into subordinate clauses, although the count alone cannot show
that. The owner expected lists to be easier to follow for the people who
also have to read the goals. Use headings and lists to
expose what a compressed sentence would hide.

Keep an example when the wording alone could send a reader in the wrong
direction. Without that need, a reader may mistake the illustration for
a required solution.

### When one heading holds two commitments

Try withdrawing part of the goal. Helping contributors explore a project
and publishing documentation for outside readers are closely related.
A project could still do the first through an editor and give up the
second. We keep `goal@human-exploration` and
`goal@publish-documentation` apart so the owner can revise either one.

The prior goals table in the project-foundations plan at b587c252d
traces the old linked-site goal to both purposes. A table like that
helps us notice a loss during revision. It cannot tell us which
purpose a particular caller depended on. Replacing every citation
with the same pair would imply that every use needs both. Follow
the argument at each use while the old destination is still available.
Once the uses are reconciled, the table can stay in history.

## Separate the commitment from its test `subject:what-shows-a-goal-met-is-design`

### A better solution can fail the old test

A former goal of this project asked for every development activity to
have a skill installed in the adopting project. It was met “while the
installed set holds a skill for each such activity and no skill for two
of them” (cb8d5a22:crates/agent-skills/docs/goals.md). We have since
replaced the installed skills with a handbook. Contributors still need a
method for each activity, and we still intend to provide one. Read
literally, the old goal would have made that redesign a breach.
`goal@usable-development-methods` keeps the purpose and leaves the
container open.

The converse matters too. A complete set of installed skills could
pass the count while leaving contributors unable to tell which skill
to use. Counting could help detect a missing installation. Its value
for that question tells us little about usability.

Every goal then had to say what the project would build to show it
was met. The owner recognised the result as the kind of specification
a client hands to a contractor.

### Keep the test where someone can improve it

The commitment tells us what to pursue. The solution explains how
we intend to deliver it. Evaluation explains what evidence we trust
and why. These can change independently. We could observe newcomers
trying unfamiliar tasks under either the installed skills or the
handbook. We could also improve our observations while keeping
the same handbook.

Explain the evaluation in design when future judgements depend on it.
Someone who finds better evidence can then revise the test without
asking the owner to change the purpose. People who work towards a
measure can also lose sight of what it stood for. See
`grounding@methodology@goal-evaluation` for that risk and for outcomes
that can only be judged in use.

Before moving a property out of a goal, ask whether the owner would
still require it if another solution met the same need. An exact
interface can be a promise to users in its own right. See
`design@knowledge@goal-authority`.

### What the goal no longer tells us

A goal need not supply its own test of fulfilment. Someone has to judge
whether recent work moved the project towards it, in design, in review
or in an audit. A goal that is unmet today can still point future work
in the right direction. One that is met today still needs protecting.

## Review purposes as a set `subject:review-goals-as-a-set`

### How careful repairs can keep a review going

During one review of all our goals, 25 of the 28 blocking or asking
findings in the third round concerned wording introduced by repairs in
the second. See `grounding@methodology@counts-from-drafting-and-reviewing-goals`. Each repair
added words, and the next reader had more to question. Counting only the
findings on unchanged wording helped us see that. It left alone the
question that produced them. Almost any substantial sentence can be read
in more than one way.

This kind of review encourages ever more precise specification. A goal
can pass every round and lose the freedom that made it useful.

### What can a second reader add?

The cases a drafter chose can all favour the proposed wording.
A reader who understands the same purpose can independently choose
a neighbouring use that exposes an accidental restriction. Where a
test stands in for success, the reader can try to pass it while
missing the purpose or meet the purpose while failing the test.
Check whether the owner values the tested property independently
before recommending a change.

Requiring a list of cases would invite the caller to judge a review
by how many examples it produced. We ask for the consequence that
would change a decision. A reviewer can find one without using any
particular technique.

### Which findings deserve a change?

Ask the reviewer to show what the project would owe, forbid or preserve
differently under each reading. If every reading honours the same
commitment, the difference is room for design.

When the difference matters, adding a qualification is one response among
several. The claim may belong in design. The owner may never have
intended to restrict the choice. The answer may already be in the
discussion or a neighbouring goal, and a clearer arrangement may bring
it out. If a real question about the owner's intent remains, bring them
the case that separates the readings.

### Two ways to recover the purposes of an existing project

Reviewing the old goals one by one lets their authors decide which
questions we ask today. In our own revision we found no omissions
in the proposed inventory before the owner explained the importance
of participation through a case of successful development without
understanding the software. See
`design@methodology@forming-a-purpose`. Even a complete inventory
of features would miss who took part, who understood the result
and what it cost them.

Starting with what the owner wants today risks losing a purpose
they no longer think to mention. The old linked-site requirement
in `design@methodology@goal-one-meaning-any-breadth` gave us reason
to ask separately about publication. Recovering a reason to build
a capability or impose a restriction still leaves open whether
that reason holds today.

Use both approaches during substantial reconsideration. Reorganising
the discussion around the owner's uses remains possible after reading
the record. Requiring a fresh reader for that exercise would put it
out of reach of the participants who know the project best.

### A goal can change without an edit to its text

The introduction to our independently useful tools sets a condition
for every tool in that group. Moving a tool out could silently
withdraw the promise that a project can use it alone. Changing
the introduction can do the same for all the tools at once.
Reviewers need the old and new context of the affected goals even
when a diff shows no change to the entries themselves. See
`design@knowledge@reading-in-context` for what a lookup should supply.

### What only the whole set can show

Two goals can each read well and still ask for incompatible things in the
same situation. A purpose can also fall between two rewritten goals
without leaving a mistake in either. Read the complete proposal against
the owner's account and the work it would guide. For a change to one
goal, look at that goal and those it interacts with.

### Which parts of the introduction govern a choice?

An introduction can explain the relationships among goals, including
which purpose takes precedence in a conflict. The owner settled a
limited set of priorities for this project. For instance, savings
must preserve the quality and continuity of development. Turning
that comparison into a separate outcome would obscure when it
applies. Keep it with the collection and read it when weighing a
compromise. `design@knowledge@reading-in-context` explains how a lookup of
one goal delivers it.

An independent purpose can also hide in an introduction. Ours
explained two kinds of knowledge in a table and described how
each helps contributors use the other in the following paragraph.
The inventory omitted that purpose. A designer reading the goals
for methods and documentation tools separately could conclude that
providing both suffices even if they work poorly together. We gave
the relationship its own entry, `goal@methods-and-knowledge-strengthen-each-other`.
The separate commitments to independently usable tools still apply.

### Who sees what the proposal leaves out?

Small groups of questions let the owner work through each choice.
After regrouping, the relationships may look different even to the
people who agreed to every part. Give the owner the chance to judge
the resulting collection, including its omissions and priorities.

The new text and the latest exchange can agree while both omit
a standing commitment. A goal rewritten as a principle can even
retain its words while changing who may revise it. Compare against
the earlier commitments independently and show the owner what
would disappear or change authority before asking for a ruling.

### When to stop

A finding can establish that the owner deliberately accepts both
readings in practice. Forcing a textual change would then risk
withdrawing useful discretion. When successive repairs create the
next dispute, compare the earliest case with the present draft.
Question both the distinction the goal tries to draw and the standard
the reviewer is applying. If a reviewer wants a single solution,
adding detail can satisfy the reviewer while defeating the purpose.

Let the owner judge the whole set. A quota of clean rounds would claim
more than a round can show, since a reader who finds nothing may have
missed something. The review above ended on the owner's word before its
count of serious findings reached zero, so we cannot say whether it would
have. A smaller scope gives no guarantee either. One goal went through
five reviews on its own (v0.12.0:crates/agent-skills/docs/design/goals.md,
“goal-review-stops-on-old-wording”).

Reopen a material ambiguity or a missing purpose whenever it appears.
Reconsider this lighter review if contributors keep drawing conflicting
obligations from goals that passed it.
