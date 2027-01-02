# What a project already knows

## Work contradicts a recorded design without saying so `subject:contradicts-the-record-unsaid`

### Seen. Found in several reviews of plans and finished work

The agent builds something that a design rules out, or brings back an
alternative that was set aside. It has not read that design, or read it and
did not see that it applies. Sometimes the departure is right. The harm is
that nobody was told that there was one.

In November 2026 a change exported a function that a recorded argument
spoke against. A reviewer who compared the change with the record found it,
and the export was withdrawn. Two conditions that a design excluded each passed three reviews of a plan. In
another case the owner approved a proposal that contradicted a design the
agent had not opened.

Opening the design is not enough. In 21 cases on record a searcher had read the entry and set it aside, and the
work contradicted it or had to rewrite it. See `issue@methodology@a-searcher-misjudges-an-entry-the-work-contradicts`.

### What helps

A reader who starts from the designs of the area and asks of each whether
the work still agrees with it. Readers who start from the change rarely meet
the design that nobody mentioned.

## A new case is added to a design that does not argue for it `subject:stretches-an-argument`

### Seen. About eleven cases, all found in review

A rule or an exception needs a home, and an existing design is about nearly the same
thing. The agent adds a sentence there. It judges by itself that the
argument covers the new case, and the text then reads as if it had been
argued.

Our reviews found these cases between October and December 2026, in this repository and in
another project. In one, an implementer placed a second
decision inside a design, which three reviewers noticed. In another, a
session added sentences to two designs only so that they could cite
something.

### What helps

Reading the argument again with only the new case in mind. Does it still
lead to the conclusion? If not, say what does, or that nobody knows. Asking for
reasons here can feed `habit@agents@invents-a-ground`.

## What is new goes into the file at hand `subject:extends-the-file-at-hand`

### Seen. The owner reports it, for records and for code, and nobody counted

The agent has something to write and adds it to a file that exists, "even if what they add is barely related", as the owner put it on 27 December 2026. They see the same with source files. The addition is
true and `check` passes, so nothing looks wrong. Later nobody finds it, since the title of the file announces something else, and the file grows until it is hard to read whole.

The owner had seen it before, when design was one file. Making room for a new area then meant to reorganise the old text first. A directory with one file for each area removed that obstacle, per `design@knowledge@design-navigation`, and
the habit remained.

One case is ours. In December 2026 the account of how we rewrote the methods grew over several commits inside `design@methodology@root-introduction`, a subject about publishing the introduction, until it was more than half of it.
Someone noted that it could become a subject of its own only when it was that long.

It differs from `habit@agents@stretches-an-argument`, where the reasons of one design are made to cover a new case. Here the addition can have good reasons of its own, in the wrong place.

### What helps

- Comparing what one adds with the title and opening of the file.
- Showing how little a new area takes, at the place where one chooses where to write.
- Naming a subject by the question that brings a reader to it, before looking for a file.

None of these has been tested. A file for every thought would be a fault too, since a reader then has to put one answer together from many places. See `design@methodology@subjects-follow-the-question-a-reader-brings`.

## A change leaves an open issue false `subject:leaves-an-issue-out-of-date`

### Seen. Several issues in two days of December 2026

The work changes what an open issue describes, settles it or brings about the event it waited for, and nobody looks at the issue. Whoever takes it up later starts from a wrong account.

On 25 December 2026 a change to `klarch commits` made statements in three issues false and weakened a lead in two more. Two of the three name a file that the change edited, and in one of the files a
comment cites the issue. Three reviewers read that change, and it merged with none of the five updated. Issues that are settled and still open were rarer. A pass over 118 of
them the next day found none, but another pass had ended the day before. For at least three the event they waited for had come. Some issues go out of date through events elsewhere, which no reviewer of a branch can see.

### What helps

Searching the open issues for the files and the designs that the work edited. For the change above, the files lead to two of the three issues it made false, and the designs to the
two it weakened. The third shows only to someone who looks through the titles. Reading all issues of a project now and then finds the rest.

Noticing is enough. The owner found that an issue whose awaited event comes often pulls unrelated work into a change, at a bad moment. That does not speak against
taking up an issue that fits the work.

## A rule is applied where it was never meant to go `subject:applies-a-rule-too-far`

### Seen. Reviews without end and tests nobody needed

The rule says always, so the agent does it, whether or not it helps here. The first two rows are observations of the owner and ours. The owner finds agents "quite prone to over applying it and generalising it to cases that
are beyond the initially intended application", and the effect can be the opposite of what the rule was for. Nobody has counted how often.

| What we wrote | What followed |
| --- | --- |
| Nothing lands on main unreviewed. | Reviews of repairs, then of the repairs of those, without end. The rule also fought with opening an issue, which needs little or no review. |
| Each claim needs a test that was seen to catch a mistake. | A mutation of `Cargo.toml`, a package manifest. See `design@knowledge@value-of-guidance`. |
| Never only link to a reference. | In January 2027 an agent made up events for 16 of 42 links that only cited a page. The owner noticed. |

### Suspected. A rule on authority that keeps agents from delegating

Our introduction once said that launching paid workers needs authority. The owner fears that a session then investigates or even reviews by itself, against the rule
that reviews are independent. Agents already launch too few without being told that it costs something.

### What helps

Teaching what a step is for and when it stops helping. For a rule that has to stay, saying what is enough.

This is the entry that speaks against a new instruction. Read the others with it, since each of
them seems to call for one more rule. `design@knowledge@how-much-authority-to-give-an-instruction` says how to choose what an instruction may ask.

## An unimportant detail is recorded and becomes important `subject:magnifies-the-incidental`

### Seen. The owner reports it, and nobody counted

The owner says something in passing, gives a small instruction, or the agent notices a small fact while it works. The agent gives it the
same weight as everything else. Several things can follow, often together.

- It hides the facts and decisions that matter more.
- It becomes the reason for a choice. The agent builds an argument on it that nobody had, as in `habit@agents@invents-a-ground`.
- It is generalised. A remark that holds for one case is recorded as a rule for all of them.
- It is written down although nobody will need it. A reader then assumes that it matters, since somebody took the trouble to record it. They
  weigh it, cite it and keep it up to date, and record more of the same kind.

The last one feeds itself, so the record grows and gets harder to use with every session. The owner's example is an agent that proudly reports 37 new tests and
writes in a document that the project now has 258. The number is soon wrong. Later agents spend effort on updating it, and
conclude that a ledger of the test count is good practice here.

Two other habits make it worse. `habit@agents@overweights-the-owner` turns the owner's remark into a decision, and
`habit@agents@updates-a-useless-statement` keeps the detail alive.

### Recording a remark in passing is not the fault

A remark can let a later agent decide without asking, and the owner wants those recorded. See
`design@methodology@autonomy-builds-on-recorded-answers`. In their words of 25 December 2026, recording them "when they would help future agents work autonomously is good, but
generalising them is bad". So an instruction against this habit must not tell agents to ignore what is said in passing. One that asks them to look
back at such remarks has to say that a remark keeps the reach it was given, and that many teach nothing.

### What helps

- Asking what a reader would learn from it, as for any statement, per `design@knowledge@preserving-understanding`. That no later
  decision comes to mind is a hint and no proof, per `design@methodology@recognise-valuable-knowledge`.
- Writing what the number means and leaving the number out. "The whole suite takes minutes" lasts longer than a count.
- Asking the same before updating it. An update confirms to the next reader that the detail belongs there.
- Recording a remark with the reach it was given, and asking the owner how far it goes when a choice would rest on more. What they were
  talking about at the time need not limit it. "Laboratories often work without a network" can come up over a file format and hold everywhere.

## An outdated statement is updated though nobody needs it `subject:updates-a-useless-statement`

### Seen. The owner reports it as a tendency, and nobody counted

The agent finds a sentence that is no longer true and corrects its facts. The repair feels complete, so it never asks
what a reader would learn from the sentence. Accounts of how the code once worked and counts of tests survive this way.

### What helps

Asking what the sentence teaches as if one were writing it now. Asking only whether a reader could find it out from the
code goes too far the other way and removes useful explanations. See `design@knowledge@preserving-understanding`.

## The text tells the change instead of the present state `subject:tells-the-change`

### Seen. The owner calls it very strong, and one survey measured its traces

Text written after a change reads like a change log. A design says what was moved, removed or shortened. A comment says what the code no longer does. An outdated sentence gets another one behind it, "since
March it also does this". The writer has just made the change, so the account seems to be what matters. A later reader never saw the earlier version and asks why the project is as it is.

It resists instructions. Agents who had to write "as if the design had always been so" were still sent back for it by reviewers, and an agent whose project guide asked to
"make clear what holds today" wrote tables of what had left each page. The owner noticed the tables. They had expected on 18 December 2026 that "nothing can truly prevent it perfectly". `grounding@knowledge@accounts-of-changes-in-the-record` has the evidence. The owner also found the habit in an example of their own.

### What helps

- Beginning with the question of a newcomer, and asking whether a passage would be worth writing if the project had come here by another route. See `design@knowledge@explain-the-present-state`.
- A place for the account of the change, which is the commit message.
- A reader who sees the result before the diff.

A ban on the past tense hits lessons and measurements and lets an account in the present tense through.

## An outdated instruction wins over the code `subject:trusts-an-outdated-instruction`

### Suspected here, and counted in one study

The instructions say one thing and the code does another. The agent may
even notice, and follows the instructions. In a study of 40 projects this
happened in nine choices of ten, per `grounding@methodology@stale-instruction-files`. Those choices were between two
conventions, where following the file can be right. Whether agents do the same with a false statement of fact was not
tested, and we have not looked for it in our own sessions.

### What helps

Few instructions, kept current, and a sentence that says what to do in a
conflict. In the study it gave the code precedence. We do not, since the code may be what breaks a promise. Ours ask the
agent to investigate which side is right. Nobody has tested whether that is enough.

## Conditions disappear when text is moved or shortened `subject:loses-conditions-in-a-rewrite`

### Seen. Several repairs restored long lists of them

The new version reads better and has lost a limit, a reason, a number or
who said it. Nothing looks missing to someone who reads only the result, and the
author remembers what the text left out.

One relocation dropped a bound that the owner had set, which widened what an
agent may repair without asking. Commit 5ca741551 did it. Commits 9bdf27af8 and fe3a3f3bf restored what two others
had lost. The large migrations of a record are where most is at stake.

On 25 December 2026 a pass took "the owner agreed" out of a hundred passages,
and removed about a dozen of the owner's instructions, refusals and permissions with it. Its own
message said that those stayed. See `design@methodology@designs-rest-on-argument`.

### What helps

Comparing the two versions side by side. Reading only the new one does not
show it. A deliberate removal is fine when someone can say what was removed.
