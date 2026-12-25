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

## A rule is applied where it was never meant to go `subject:applies-a-rule-too-far`

### Seen. Reviews without end and tests nobody needed

The rule says always, so the agent does it, whether or not it helps here. We required a review of everything that
reached main, and repairs of repairs were reviewed. We required a mutation for each
claim, and a package manifest got one.

This is the entry that speaks against a new instruction. Read the others with it, since each of
them seems to call for one more rule. `design@knowledge@agents-stretch-rigid-rules` has the cases and what we concluded.

### What helps

Teaching what a step is for and when it stops helping. For a rule that has to stay, saying what is enough.

## An outdated statement is updated though nobody needs it `subject:updates-a-useless-statement`

### Seen. The owner reports it as a tendency, and nobody counted

The agent finds a sentence that is no longer true and corrects its facts. The repair feels complete, so it never asks
what a reader would learn from the sentence. Accounts of how the code once worked and counts of tests survive this way.

### What helps

Asking what the sentence teaches as if one were writing it now. Asking only whether a reader could find it out from the
code goes too far the other way and removes useful explanations. See `design@knowledge@preserving-understanding`.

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
