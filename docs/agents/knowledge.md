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
reasons here can feed `habit@agents@invents-a-ground`. Agents also stretch rules in this way, per
`design@knowledge@agents-stretch-rigid-rules`.

## An outdated instruction wins over the code `subject:trusts-an-outdated-instruction`

### Suspected here, and counted in one study

The instructions say one thing and the code does another. The agent may
even notice, and follows the instructions. In a study of 40 projects this
happened in nine choices of ten, per `grounding@methodology@stale-instruction-files`. We have not
looked for it in our own sessions.

### What helps

Few instructions, kept current, and a sentence that says what wins in a
conflict. Ours ask the agent to investigate which side is right when the record and the code disagree. Nobody has
tested whether that is enough.

## Conditions disappear when text is moved or shortened `subject:loses-conditions-in-a-rewrite`

### Seen. Several repairs restored long lists of them

The new version reads better and has lost a limit, a reason, a number or
who said it. Nothing looks missing to someone who reads only the result, and the
author remembers what the text left out.

One relocation dropped a bound that the owner had set, which widened what an
agent may repair without asking. Commits 9bdf27af8 and fe3a3f3bf restored what two others
had lost. The large migrations of a record are where most is at stake.

On 25 December 2026 a pass took "the owner agreed" out of a hundred passages,
and removed an instruction of the owner and a permission with it. Its own
message said that those stayed. See `design@methodology@designs-rest-on-argument`.

### What helps

Comparing the two versions side by side. Reading only the new one does not
show it. A deliberate removal is fine when someone can say what was removed.
