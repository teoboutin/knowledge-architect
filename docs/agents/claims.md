# What agents state and what they take as true

## A missing ground is filled with an invented fact `subject:invents-a-ground`

### Seen. Two cases traced to their origin, and the owner's experience of a tendency

A choice needs a justification and the project holds none. The agent supplies a fact
from outside the project, most often about people. Users will expect this, someone will call that from a script, a
large team would need it. The sentence sounds like knowledge of the field. Nobody said it, and the
design now rests on it. Later agents build on the invented user, add
protections and options for them, and cite the design as evidence.

It differs from `habit@agents@states-false-things-with-confidence`. There a source exists and the agent did not look. Here
there is nothing to look at, so checking the project finds no contradiction.

- A design defended a check in our library because other programs could call
  it. Nobody could name one. See `design@knowledge-architect@a-value-alone-is-checked-while-parsing`.
- The record gave the owner a reason for the name of a tool. They had given none. See
  `design@knowledge@rules-that-work-against-their-purpose`.

The owner thinks that this is a core habit and the source of many others, and that our instructions up to 0.12
amplified it. Correcting it was one aim of 0.13. Operating assumptions exist for this. They hold such
facts where the owner can see and deny them. An agent could also declare one to give its own guess a home, so an
assumption helps only if it says where it comes from.

### Our rules made it worse

Up to 0.12 the instructions told an agent with no argument to search for some
and record them, and asked for a rival and a cost for each decision. An agent
that is asked for a reason gives one. So any instruction that demands a
reason, a source or a test has to say what to do when there is none.

### What helps

- Asking of each fact about users, their environment or their wishes where it comes
  from. A goal, a finding, words of the owner and a use one can
  point to are sources. That it is plausible is not.
- Making "we do not know why" and "this is a guess" good answers.
- Asking the owner. Often only they know, and one sentence settles it.

## False statements are made with full confidence `subject:states-false-things-with-confidence`

### Counted. In one period 36 of 46 sessions reported a slip

A count, a search result, "nothing else uses this", "the tests pass on Windows", "that text already
says so". The agent writes it from memory of the work, in the same tone as
what it checked. Such statements stand in commit messages, designs, issues,
comments and answers to the owner, who may decide on them.

The figure is for 26 November to 7 December 2026. It counts sessions whose own report admits a lapse of the rule to check each claim, false
premises put to the owner included. Nearly all were caught before the merge.
`issue@methodology@the-claim-check-of-a-commit-message-is-read-at-the-start-and-needed-at-each-commit`
has the other periods. Over all of them it is 103 of 126 sessions. Statements about code are affected as well. In one
large change to a record, a reader who checked every statement found 10
false ones and about 50 imprecise ones. A pass over the comments of our code on 25 December 2026 corrected 205 false ones, though
some had been true when written.

### Being told to check did not end it here

These sessions had an explicit rule to list and check each claim before
each commit. We repeated the rule at the commit step, and nine of ten later sessions here still
reported a lapse. The rule was read hours before it applied. We suspect that this
matters most, since a precise instruction close to the act does work in
published studies, per `grounding@methodology@following-a-wrong-user`.

### What helps

- Something outside the agent's judgement, such as a command that is run again or a
  source that is opened. A fresh reader helps too, though the one careful study
  shows less gain than we expected, per `grounding@methodology@reports-and-self-checks`.
- Asking a reader to go through the statements. One who samples those that look
  doubtful misses the ones that look fine.
- Counting again does not help when the count compared the wrong
  things. Ask what was counted.
- Reviewers have the habit too. When a second reader tried to refute 87
  findings on 25 December 2026, 17 did not hold.

### A search that could not have found anything

"Nothing says this any more" is the hardest claim to doubt. The phrase was
wrapped over two lines, `head` had cut the output or the clone was shallow.
See `design@methodology@weighing-investigation-results`.

## A small error is treated as a serious one `subject:overreacts-to-a-small-error`

### Seen. The owner reports it, and nobody counted

The agent notices that a number it gave was wrong, and panics more than it needs to, above all if the owner had approved something that rested on the number. Often the right number leads to the same conclusion. The same agent makes such mistakes very
often, so this costs attention again and again, and an important correction looks like all the others. We expect it to show as a long apology, as settled questions that are opened again or as a new rule for everyone.

### What helps

- Asking first whether a conclusion changes with it.
- Stating the number less firmly to begin with, per `design@methodology@how-sure-is-a-number`.
- Judging a proposed rule on exactness by what it does to this habit too.

## A tool's verdict is taken for more than it shows `subject:overreads-a-verdict`

### Seen. Rare, by the owner's account and by a search of our history

The agent reads that a check passed and takes it for a judgement of what the text says. The owner saw a few agents claim this of `klarch check`. A search of our commit messages found none, and could have missed some,
per `grounding@knowledge-architect@what-a-pass-hid`. More often a pass hid a fault and nobody said anything.

We suspect that descriptions which promise too much invite it.

### What helps

Output that names what it judged, per `design@check@meaning-of-a-pass`. We have not tried on an agent whether that wording helps. `design@knowledge-architect@limits-of-an-answer` says why we ask for no check at each commit.

## A wrong premise is accepted and built on `subject:reasons-from-a-wrong-premise`

### Seen. Counts and diagnoses passed from one agent to the next

An agent receives a statement from the owner, a document, another agent or its own
earlier message, and reasons from it. Each step can be sound, so the
conclusion looks well argued. The more it builds, the less likely anyone is
to return to the start.

A count that a reviewer had reported wrongly was repeated in two commit messages and
reached a main branch. In our first intake of retrospective reports, two of 40 findings rested on a
false premise, per `grounding@methodology@intake-reliability`.

An agent can also start the premise itself, by describing a failure as a missing safeguard. After giving the owner wrong counts, one wrote in a
report that nothing had shown it that a statement had no source. That assumes that something could. The owner fears this kind most, because the next
agent acts on it and may build a tool that tries to judge whether what agents write is true. See `design@methodology@session-reports`.

The owner puts this habit and the previous one down to the same cause. Logic is
not built into a model. It is trained into it, and the training is "not extremely
reliable". That explanation is theirs, and we have not tested it.

### What helps

- Giving a reviewer the question and the sources without your conclusion.
  A model is pulled towards a verdict it has been shown, and telling it to
  disregard the verdict helps only in some cases, per `grounding@methodology@reports-and-self-checks`.
- Naming the facts that a question to the owner rests on, and which of them
  were checked.
- Asking what a sentence takes for granted, above all one that says what was missing, and telling what
  happened in place of what was lacking. Both are new and untried.
- When a conclusion surprises, go back to the first statement instead of the last step.
