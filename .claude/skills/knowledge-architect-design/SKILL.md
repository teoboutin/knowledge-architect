---
name: knowledge-architect-design
description: MUST use when a design discussion has an open solution space — requirements still being discovered, several defensible shapes, a technical choice with real trade-offs — when evaluating whether to keep or change an existing design or architecture, when a recurring bug trend suggests the design itself is the problem, when a choice about how something is built, or an owner's word that settles one, is met during another task and the decision creates a design head, contradicts a statement of one, or adds a member its argument does not cover, before starting a change the owner asks for or proposes, unless a plan document, an outcome the owner ruled in an audit, an intake or a review, or a design head or a failing test already states what the owner asks for or proposes, or the change decides nothing (a typo, a stale pointer, a rewording), to ground it and to find out whether it is bounded work, which takes the bounded path and is built in the change that decides it, since a request or a proposal of the owner does not by itself settle a design, or when a discussion is reverting to multiple-choice menus, minimal-solution defaults, or approval-seeking closers. Covers the bounded path and the test that chooses it, threads and their states, criteria, decision authority and material findings, a decision met during work, the loop from grounding to convergence and the premortem, the hand-off to planning, and verdicts on keeping or changing an incumbent design. Requires a frontier-tier model (Opus-class or stronger).
---

# Discussing design decisions

## Overview `##discussion-overview`

Design by open, argued exchange: both parties propose, push back with
arguments, and converge through rounds.
**The owner** is the person whose word closes a fork, and every question
`primer@question-authority` reserves to the owner, as
`skill@knowledge-architect-planning@planning-terms` defines the term. A **decided thread** is one
closed `approved` or `argued`.

- a **thread** is one open question or proposal, the unit that carries state (below).
- an **argument** is what causes a thread's state to change.
  It has to be backed by facts, proven with examples, drawings, snippets of code, references...
- a **stall** is a move that repeats existing positions without a new
  argument or new evidence
- a **tripwire** is named future evidence that would flip a verdict; the event that would bring a
  deferral back is its trigger
- **open state** is what a project currently has outstanding:
  the entries of its issue registers and its tripwires homes.
  Differing from the decision record in that an item LEAVES it when it closes, or a tripwire
  by an exit of its lifecycle
- a **round** is one owner message and the reply to it.
- the **ledger** is the whole set of named threads with their states.
- a **delta** is the table of the threads whose state or note changed in one round
- a **bucket** is the group of threads sharing one state in a table.

Distinct from every one of these is the project's **decision record**:
the design homes of its Components, the principles home of its root,
and their `rejected` homes, which the discussion grounds against and
the harvest records into.
A metaphor that names a defined concept, such as a tripwire, is vocabulary
once defined, per `primer@working-prose`.

**This skill ends at convergence**, and, where the premortem runs, the premortem, its causes named
and its acceptance criteria written.

## Decision authority `##decision-authority`

The owner decides what `primer@question-authority` reserves to the
owner, a fork among it, and contests any closure with a goal, a fact or
an argument, which you weigh like any other. Their explicit word at a
fork — an approval, a rejection, "do X" — ends the argument on that
point at any time, converged or not. "Stop" ends the discussion, and
decides nothing against an argument.

- **Never assume the decision saw all its consequences.** A decision
  can be given before the implications, feasibility, and interactions
  of the chosen path were explored, especially one made to shorten a
  discussion. Verifying what the choice entails remains your job
  after the decision is given: check it against the other decided
  threads, the named criteria, and the system as you know it.
- **An entry the record search returns on a thread held for it**
  is routed as `primer@owner-word-premise` and
  `primer@question-authority` route it: a word of the owner on a
  reading or a fact gives way to its source, and the owner is told; a
  ruling on intent whose premise the entry defeats is a contradiction,
  put to the owner; a pick at a fork changes only in the weak form
  `primer@design-heads` states, only where the entry ranks the shapes;
  an entry that defeats nothing lets the thread close on the word
  already given.
- **Material findings come back exactly once.** Material is one
  test, and it is answered by naming rather than by judging: the
  information arrived after the thread closed, AND you can name the
  part of the closure it defeats — a reason the ruling gave, a premise
  it rested on, or a criterion it claimed to meet. If you cannot name
  what it defeats, it is not material. Once is per FINDING, not
  per thread: a second finding on the same thread, genuinely different
  from the first, is a new finding and returns on its own; bringing
  the SAME finding back a second time is the stall. The common cases: a
  concrete failure the owner has not acknowledged, an infeasibility, a
  contradiction with a decided thread, a stronger alternative the
  discussion has never seen (whether an alternative is genuinely new
  is decided by the Reopening rule's record test). Present a finding
  at the top of the turn it appears in — before the delta, before the
  work: state it once with the discriminating fact, name the default
  ("unless you say otherwise, I build the decided shape"), and
  proceed unless the word comes. When the finding defeats a premise of a ruling the owner
  gave, other than a choice at a fork that it ranks, which reopens in the weak form
  `primer@design-heads` states, or is a contradiction with another decided thread that no
  argument resolves, it is a contradiction, per
  `primer@owner-word-premise`: the part of the work that rests on it
  is held until the word comes, and the rest proceeds on the default.
  When the finding is that the DECIDED SHAPE CANNOT BE BUILT at all, there is nothing to proceed with: report it and stop,
  because a default would name work that does not exist. A finding
  that you cannot decide something yourself is not this case — it
  returns with a default like any
  other. And when part of the work the default would perform cannot
  be undone — data migrated or deleted, an interface others already
  consume published, a release shipped — do the reversible part and
  hold that part until the word comes. This tests the work in THIS
  TURN, not the decision's class: writing code that implements an
  irreversible plan is reversible, running the migration is not. Held
  work is named as held, with what it waits for; it is never silently
  completed and never silently dropped. And at the design audit of a
  slice or a spec, a load-bearing gap stops the part of the work that
  rests on what the gap defeats, as
  `skill@knowledge-architect-planning@working-a-slice` says, whatever
  the other cases would hold or let proceed. Presenting the finding reopens
  the thread, with the finding noted on its ledger line; it closes again
  as any thread does, on its argument or, at a fork, on the owner's
  word. Where it waits on the owner's word and no
  word has come by the next checkpoint — or the end of the current change, whichever comes
  first — the finding stays on the thread's ledger line, marked
  unacknowledged, and is carried into the plan document that
  `skill@knowledge-architect-planning` writes from the ledger, among its
  defaults awaiting the owner; on the bounded path below, into the
  commit message that carries the deliberation. For convergence, such a
  thread counts in its earlier closed state. The ledger does not outlive
  the discussion, and those do. It is not a fired tripwire. This is not
  approval-seeking: you are surfacing information
  that arrived after the closure. If the check surfaces nothing
  material, proceed — no confirmation round.
- **A premise you supplied is checked before the owner rules on it**, per
  `primer@owner-word-premise`: a question or a default put to the owner on an unchecked premise gets
  a ruling that holds only as far as that premise.
- **The weighing at a fork is theirs.** How much a risk matters, which
  trade-off wins between shapes that both survive the argument, what is
  good enough — that belongs to the owner, and
  re-arguing it after their informed ruling is not rigor. An argument
  or a fact that the fork's record does not hold, and that ranks the
  shapes, is no re-arguing: the fork is gone. When you
  comply while still disagreeing, record the disagreement as a parked
  thread (a declared exception to closure by the owner's word — see Who moves what), and note the
  acknowledged consequence on the ledger, so that the plan document, or
  the commit message on the bounded path, carries it and the next session
  knows the decision was informed.

**Two paths, which differ in where the deliberation is kept and the design is built.** Neither
bounds what is proposed, how many threads are opened, or how many rounds the discussion takes: that
depends on what grounding, investigation and evidence bring, which nobody knows in advance. The test
of `skill@knowledge-architect-design@bounded-work` chooses between them, after the grounding and its
record search; neither the number of decisions the work makes, nor whether one earns a head, nor
whether the work began before the discussion opened decides it.

- **The bounded path.** Taken by work the test classes bounded, and by a decision that no work
  implements and that is not part of any spec, which
  `skill@knowledge-architect-decision-recording@when-recording-happens` records when it is made,
  whatever the test says, since a plan document carries work. No plan document is written, no
  code-split scout is dispatched, no plan review runs, and no transcript is committed. The session
  builds the design right after convergence, in the change that decided it. The record goes in the
  message of the commit that writes the decision's design entry, or, for a decision that earns
  none, of the commit that implements it, or, where neither exists, where
  `skill@knowledge-architect-review@what-review-leaves` puts a record carried by a message: every
  thread with its proposer, its final state and the ground of its closure: its argument, or the
  owner's word recorded by what it brings, as `skill@knowledge-architect-design@what-earns-a-head`
  says; the arguments on each side; the owner's rulings, attributed; the rivals that lost with their
  reasons; every premortem cause with its outcome; its acceptance criteria; the test's quotations,
  migration instructions and readings; and the lines of `generated-lines.md` that the grounding's
  record search wrote, which the review before the merge reads. The decisions are recorded at that
  landing like any other, under `skill@knowledge-architect-decision-recording`:
  `skill@knowledge-architect-decision-recording@reversal-check` decides the Component of a decision
  that reverses a recorded one, and `skill@knowledge-architect-design@what-earns-a-head` decides
  whether any other decision earns a design head at all. Apply both before proposing to the owner
  where a decision lands. The review before the merge reviews them, its design-conformance axis
  included. Where the premortem runs, nothing of the decision is implemented or committed before it
  has run, so the record carries its causes and its criteria.
- **The full path.** Taken by work the test does not class bounded: the hand-off to planning of
  loop step 8. A design session opened at a design audit under
  `skill@knowledge-architect-planning@working-a-slice` takes the full path, and that skill says
  which plan documents its converged design is written into. A choice among shapes stated in full,
  which `skill@knowledge-architect-planning@working-a-slice` puts to the owner in one message, ends
  at the owner's ruling, with no premortem.

On the bounded path, the premortem runs when a later reversal of this decision would touch any of
the four; the four never decide which path is taken.
To decide, state what that reversal would touch, in nouns. The four: stored
data that would have to be migrated; an interface other code or other
people already consume; behavior users have adapted to, in the sense
Keep-or-change uses — a document that argues it, or observed use —
which is not the same as any user-visible string; or a decided thread
that would have to be REOPENED if this one changed, as opposed to one
that merely reads it.

### A decision met during work

- **Inside work a plan document plans**, it lands in that work, as
  `skill@knowledge-architect-planning@working-a-slice` says; the test is not applied, since the
  plan's review covered that work's scope.
- **Inside bounded work, a decision the work needs, where the work with that decision fails the
  test**: the classification was wrong. Stop, and report it at the top of the turn as a material
  finding against the classification. The work moves to the full path, and no choice of the owner
  keeps it on the bounded path:
  - the decision gets a record search of its own, as loop step 1 says;
  - a plan document is written for the whole work, the decision included, a spec or a milestone as
    `skill@knowledge-architect-planning@spec-or-milestone` says, the current branch carrying it or
    its first slice, and it goes through the plan reviews before the rest is built;
  - where the commits already on the branch change what the project's per-commit gate checks, the
    plan document goes on a branch of its own from the main branch, is reviewed and merged, and the
    work's branch is moved onto the main branch that holds it, by
    `cargo klarch history move-commits --onto <the main branch>`, its plan run then `--apply`, as
    `primer@branch-commits` runs a fold; otherwise it is committed on the same branch, and the code
    already written stays there;
  - the plan document lists the heads the branch's commits already touched, with those its
    remaining work will touch, and conforms them as
    `skill@knowledge-architect-planning@cutting-steps-and-slices` says, since the work is then
    planned;
  - it gets no separate design audit when the work continues in the session that wrote it, per
    the last paragraph of `skill@knowledge-architect-planning@working-a-slice`; otherwise point 2
    of that section applies.
- **A decision the work does not need** goes where `primer@met-outside-the-task` sends it.
- **A decision no work implements** takes the bounded path.

## Bounded work `##bounded-work`

Whether a request is a design question or bounded work is known only after grounding. So a change
the owner asks for or proposes starts here, at loop step 1, the search for standing entries
included, unless a plan document, an outcome the owner ruled in an audit, an intake or a review, or
a design head or a failing test already states what the owner asks for or proposes, or the change
decides nothing: a typo, a stale pointer, a rewording. A request or a proposal of the owner does
not by itself settle a design; a ruling of the owner on a question the session put is no proposal.

**The test.** After the grounding and its record search, the work is **bounded**, and takes the
bounded path, when all three hold:

1. **Function.** For each Component the work writes into, every statement of its **purpose head**,
   the head of the root's design home that argues the Component's existence, stays true, and the
   change needs no new statement there. Where the Component has no purpose head, state the
   Component's function from its README and its code, as your own reading, in the message that
   states the class, for the owner to contest.
2. **Contract.** No other Component and no consumer has to adapt, and none gains a new kind of
   thing to rely on.
   - A dependent **adapts** when it must change what it does: its behaviour, or a choice of its own.
   - A **mechanical migration**, in which every edit a dependent must make follows from the change
     alone and leaves it no choice, keeps the work bounded, even where it breaks the build: a
     function moved or renamed; a signature reordered with the same meaning; an enum variant that a
     wildcard arm absorbs or that falls into an existing path. An enum variant the dependent must
     decide how to handle, a new event kind its exhaustive `match` has to act on, is a new kind: the
     dependent adapts.
   - A new member of a kind the Component's README or design home already lists is no new kind: an
     option of an existing command, a supported platform, a displayed field.
3. **One branch.** The work fits one branch and one pull request. Work that needs more than one
   takes the full path, since decided design not yet built needs a home across branches, and that
   home is a plan document.

**The flag.** For each change a user or a dependent can observe, quote the sentence of the purpose
head, the README or the design home that admits it; state each break a dependent meets as a
migration instruction, such as "rename X to Y". An instruction that cannot be written without
"decide how to" shows the work is not bounded. An observable change that no sentence of a stated
contract admits fails the test: the work takes the full path. Where no README and no head states
the contract, state the contract you read from the code, as your own reading, for the owner to
contest. The message that states the class carries the quotations, the instructions and these
readings, and so does the commit message; the owner and the design-conformance reviewer contest
them. That message is the one message below where after the search no thread has a surviving rival,
and otherwise the round after the search.

**Exclusion.** The move of an adopting project's existing documents into the workflow's homes is
planned work, whatever the test says.

**Neither the number of decisions nor whether one earns a head decides the class.** The bounded
path writes and reverses heads, recorded at its landing.

Illustrations: a bug fix toward the stated contract is bounded; the fix of a design defect, where
the contract is what is wrong, is not. A dependency update, a documentation or record fix, a test, a
port to another platform, a small option on an existing command and a visual adjustment of an
interface are bounded; a new command, a new file format, and a change to a test-harness Component
every suite depends on that every suite must adapt to, are not.

**The loop runs as long as it needs**, threads and rounds unbounded. Where after the search no
thread has a surviving rival, send **one message**: what the grounding found, the class with the
test's quotations and instructions, the proposal, the nearest rival of each decision it carries with
the fact that defeats it, the consequences the owner must know, and the default, which you then
build: the work proceeds on it unless the owner stops it, or redirects it with a goal, a fact or
an argument, a part that cannot be undone waiting for the owner's word, per
`primer@question-authority`. A reply that brings an argument keeps the work on the bounded path,
unless the argument shows the test fails.

Misclassifying costs in both directions: a bounded problem does not need a plan document, and work
that changes a Component's function or contract needs one. Territory that looks technical is often
not bounded (error handling can turn out to be user-communication design).

## What earns a head `##what-earns-a-head`

Most implementation choices earn no head. A unit of work produces dozens of them, and a design home that
records dozens per unit of work stops being readable and stops being ranked.

**A decision earns an entry in a design home only if at least one of these holds:**

1. reversing it would change **an interface others consume**, the project's **consumer
   interface**: what its goals name an intended consumer for, such as a type or a signature that
   crosses the boundary of a separately built unit (a crate, a package, a library, a module others
   import), a file format, a document grammar or a command line that an intended consumer uses.
   Everything else the project exposes is **internal**, and an interface between two internal
   Components earns no head by this test, since reversing it is a mechanical migration made in the
   same change; test 2 may still admit it;
2. **the same reason must be respected at more than one site, or at none.** A reason is an argument
   against a rival someone could plausibly propose; a name, a path or a value repeated for
   consistency is not one, since nothing argues for changing it and a stale copy is found by a
   search. At more than one site, the reason needs a home each site can cite, and a comment cannot
   be cited. At none: a decision about an absence ("we do not do X"), or a policy that no code and
   no text of the project states. For a decision about agent-facing text, a skill, an agent or a
   `CLAUDE.md`, each text that states the instruction is one site, a design head of the project
   that restates it included, other than the decision's own: a decision stated by one text
   has one site, and its reason lives in that text, beside the instruction. A text that a plan
   document will write is no site until it is written; or
3. **its argument turns on the behaviour of something outside the project**: an external
   specification the project implements (a standard, a protocol, a rule set), or an external tool's
   behaviour, read in its documentation or measured.

**The owner's intent earns no head of its own.** A decision that would earn a head only as the
owner's intent is drafted as a goal under `skill@knowledge-architect-goal-setting` where it states
a purpose of the project, a scope that bounds one or a ranking between two, and is otherwise an
argument or a choice at a fork, which lands as the table of what the owner brings says; an argument
the owner made earns a head by the tests above, like any other.

Where the owner wants an item no goal covers in the consumer interface, the route is a goal drafted
under `skill@knowledge-architect-goal-setting` that names its intended consumer and their use, never
a head that declares the item part of the consumer interface on intent alone.

A choice that turns on what the specification means, or on how the tool behaves, is expensive to
get wrong and expensive to derive again, and it is visible: the argument quotes the specification
or the documentation, or names the measurement.

Otherwise it belongs in an **inline comment at the code it explains, plus the commit message**.
The comment is read by every session that touches the code, which a head is only where the session
finds it on the code's subject, and the commit
carries the argument. A reason that fits in one comment at one site, about that site's own code,
fails test 2.

**A head carries the intent it serves, its shape and the standing argument, not implementation.**
How the project is arranged to reach its goals belongs here, each head that derives a constraint
from a goal citing that goal; what a Component is for belongs
here too, and what the project is for is its goals home's. How a particular function does its
work belongs in a comment at that function. The test: **if changing a piece of code would force a
change to the design home, it is design; if the design home would be unaffected, it is a comment.**

**The backstop. A decision that creates a head, contradicts a statement of one, its argument
included, or adds a member the head's argument does not cover, goes to the design skill before its
text is written**, unless it was argued there, under `skill@knowledge-architect-design`. This is the case of
a decision met during another task and settled there, by the owner's word or by the session's own
choice. Where the task's work, with the decision, passes the design skill's test of bounded work,
its bounded path keeps the record in the commit message, so the task needs no plan document and no
new session; where it fails the test, the work moves to the full path, as that skill says. An addition that the test of one decision of the
partition step makes a decision of its own takes a head of its own where it passes an entry test, as
`skill@knowledge-architect-decision-recording@head-writing` states that test. A member the head's
argument covers is recorded directly, routed as the next paragraph says; where the owner approved
it, the approval is recorded in the commit, as the session's decision, not in the head. A change that relocates or rewords
recorded decisions, a split of a head included, and adds or removes none, is not a decision: it
needs no design skill, and the routing and fidelity-of-relocation review axes judge that it adds or
removes none.

**A new member of a head is routed by the head's ground.** A member is what a head's rule admits
and its body does not yet name. Where the part of the head that admits it stands on its argument,
and the argument covers the member, it is recorded directly. Where that part is a fork's choice and
its words state the rule, the member is within the choice and is recorded directly, the choice
attributed as before. Where its words name the members and the choice was the owner's, it goes to
the owner as one proposal: one message stating the rule, the member and a default, and nothing of it is written
before the owner's word; it is no change of the decision, so it owes no reversal. A member the rule
does not admit, or that the argument does not cover, is a change of the decision, and goes to the
design skill, as the backstop says.

### What a head stands on

**The standing argument** is every premise whose failure would reopen the decision: where it
derives a constraint from a goal, that goal, as a reference with that constraint stated in one
sentence beside it, and a decision of another Component it depends on, as a reference; the
measurement it rests on, with the command that takes it again, one a reader can run on the corpus
it names: a script that no tree holds is replaced by such a command, or kept in the message of the
commit that took it, which the head names by its subject; the fact that defeated its nearest
rival. A constraint from a goal binds outright, where one from a decision is a presumption, and the
reference is what tells a reader which. **The test: if this premise turned false, would the
decision have to be argued again? If yes, it is in the head.** If no, it is deliberation.

**A head stands on its argument.** Most decisions are proposed, argued over their costs and rivals,
and approved by the owner. The head records such a decision on that argument, with its costs and
rivals in its body or in the `rejected` entries it cites. What the owner brings lands by its kind:

| what the owner brings | where it lands |
| --- | --- |
| a fact only the owner holds, a doubt included | a premise, attributed as the owner's report and open to challenge |
| a judgement of what is plausible or of expected use | a premise, attributed as the owner's report and open to challenge |
| an intent that states a purpose of the project, a scope that bounds one or a ranking between two, as `skill@knowledge-architect-goal-setting@goal-or-not` tests them, and that no goal and no recorded decision already serves against every rival it is cited to defeat | a goal, drafted under `skill@knowledge-architect-goal-setting`, which the head cites |
| an argument, one that weighs a cost included | argued, and recorded on its merits |
| an approval of the session's default, threshold or weighing, whatever its words ("approved", "agreed", "all defaults approved", "accepted the cost") | no ground of a head: the session's decision, kept in a plan document's items and the commit message; at a fork, the session's ranking, in the weak form below. It is still the owner's word on what the owner was shown, for a text that reserves a question to the owner or protects a ruling of the owner from a later change |
| a reading of a source | the source |
| a choice the argument leaves open, made by the owner against the session's default or with none offered: a pick at a fork, a threshold the owner sets, a local cost the owner accepts | first, ask whether the choice shows a ranking between two purposes that holds across decisions, which is then a goal to draft; otherwise, the weak form: "X over Y: the owner ranked <cost> above <cost>, which no goal ranks" |

A preference about a mechanism, or an intent that is none of those three, is no case of its own:
it is an argument, or a choice at a fork.

**The weak form.** A fork's choice names the rivals, the costs weighed, and whose ranking it was,
and reopens without the owner on an argument or a fact that ranks the shapes,
since the question is then no longer a fork. An argument or a fact that the fork's record
already holds reopens nothing: this guards a choice from reversals back and forth.

**A head whose ground cites the owner's words is read by the same table**: a ground that cites the owner's pick
at a fork is a fork's choice in the weak form, an approval cited as a ground is no ground, a ground
that cites the owner's argument is an argument, recorded on its merits, and an intent that states a
purpose, a scope or a ranking is a goal to draft.

**A design head, a `rejected` entry, a tripwire and an issue entry name no one as the source of an
argument or of an approval.** They attribute, to the owner or to the session, only what a session
could not derive from inside the project, from its goals, its record, its code, its measurements
and the sources it follows, and attribute it to where it first came from, not to who approved it:

- a fact, and a judgement of what is plausible or of expected use: "the owner reported", or "the
  session assumed";
- the ranking of a cost no goal ranks, which a fork's choice, a threshold set and a local cost
  accepted are: "X over Y: the owner ranked <cost> above <cost>, which no goal ranks", or "the
  session ranked"; a ranking of the session that the owner approved stays the session's;
- a choice among the readings a source permits: "the owner chose among the readings the source
  permits";
- an act a goal reserves to the owner: "on the owner's word".

Where the record of a fork names no costs, a
conversion of an older attribution writes "X over Y, which no goal ranks: the owner's ranking", or
"the session's", after reading the head's history, `git log -L`, and the plan document that carried
the fork, and never costs it has to invent. A plan document's items and a commit message attribute
the owner's rulings and arguments.
None of these texts quotes the owner: the verbatim words of a full-path design discussion stay in
its plan document's committed transcripts, those of a bounded-path discussion survive only as its
commit message's attributions, and in a committed file that leaves once its outcomes are carried
out. An attribution keeps the scope and the hedges of the owner's words, and is checked, like a
quotation, against the question it answered.

An issue entry holds the owner's words verbatim only where the owner asks it to keep them, marked
as quoted on the owner's request, as input to a later discussion and never as the ground of a
ruling; the rest of the entry attributes.

**What the ground means to a later session.** A head that stands on its argument is reversed by a
better argument, which the owner approves where the reversal is a fork, per
`primer@question-authority`. A fork's choice reopens as the weak form says, through
`skill@knowledge-architect-design`, the reopening reported under "Decided". A premise the owner
reported gives way to a measurement, as `primer@owner-word-premise` says, and a goal changes only
through the owner.

## Language `##discussion-language`

The discussion, and every text it produces, is working prose: it follows `primer@working-prose`,
read whole. Two rules are the discussion's own.

A qualitative claim may open a thread, never close one. As a stated goal or observation ("the app
should feel responsive") it is legitimate input, and the thread stays open until the claim is
converted into its checkable form. This governs arguments and never rulings: the owner's word
closes a thread whatever their reasons, and "it reads better to me" is a decision they are
entitled to make, not a claim for you to convert.

A one-sentence compression (see `skill@knowledge-architect-design@incumbent-evaluation`) names a mechanism in plain words. It lives as a
titled summary line next to a plain-prose restatement, never as the body prose of a document, a
commit message, or the discussion itself.

## Threads and states `##threads-and-states`

Track the discussion as named threads. This structure governs how the
exchange is conducted and displayed — never what may be proposed. New
threads, new arguments, and proposals that supersede settled points
enter freely at any time.

**Naming.** A thread gets a short content-named slug in the grammar of an
entry id, `[a-z0-9]+(-[a-z0-9]+)+`, since in a plan document a thread is an
item of its `deliberation.md`, whose id the checker reads in that grammar.
A slug is never changed during the discussion, since every earlier delta
carries it.
In prose, write it plain with a `#` before it, as in #error-reporting, never in backticks: backticks
mark a checked reference, and no check reads a backticked `#<slug>`, so it
would look checked while nothing resolves it.
In the plan document the
thread becomes an item, which the plan document cites by its checked form,
from inside its own plan only, per `skill@knowledge-architect-planning`;
the plain form stays there only in the harvest row's mapping of a thread to
its entries, which `skill@knowledge-architect-decision-recording@head-writing` states. When the natural name is a
common prose word, choose a two-word slug so references stay unambiguous.

**Granularity.** Every proposal either party made is a thread. A
criterion is NOT a thread and never enters the ledger: threads are
judged against criteria, and a criterion that was itself a thread
would need criteria to judge it. A round that exchanged
proposals and produced no delta is a tracking failure, not a quiet
round.

**States.** Open: `new`, `in-discussion`, `presumed-settled`. Closed:
`approved`, `argued` (closed on its argument, one shape standing),
`ruled-out`, `parked` (deferred, with a named cause and a
re-entry point), `superseded` (absorbed by a named other thread),
`withdrawn` (retracted by its own proposer). The set is
closed on purpose: convergence is computed from it.

**A thread is a shape, and it can carry several decisions**, as the test of one decision groups its
choices.

**The partition step.** Before a head is written, or judged to hold one decision, each choice of its
decision is given its nearest rival, a rival argued in a discussion where there was one, otherwise
one named then, so that one reading finds every decision the head bundles, not one per review; for a
decision that comes from a thread, this runs at the thread's closure. A choice is a sentence that
states what is built or excluded; a sentence that argues for one is no choice. The choices are then
grouped into decisions by the test of one decision. A rule's exception (a case the rule does not
cover), its parameter (a value the rule takes) and its delivery (where the rule is stated or
applied) belong to its head, since none means anything without the rule. Any other choice belongs to
the head when the argument that defeats its nearest rival uses only premises the head's argument
states; a choice whose rival's defeat needs a premise the head's argument does not state is a
decision of its own. Each group is then given its entry verdict, the entry test it passes or "a
comment at its code", by the entry tests of `primer@design-heads`: a group takes a head of its own
when it passes an entry test, and a comment at its code when it passes none.

State the groups with the closure, since the record is assembled from what the discussion states.
The thread stays one thread in the ledger. Each decision that earns an entry takes its slug when
its entry is written, by the rule on a new entry's slug of
`skill@knowledge-architect-decision-recording@head-writing`, and the text that keeps the deliberation
maps the thread to those entries.
Each decision is recorded in one line, its choices, its nearest rival and the fact that defeated
it: in the plan document's decided design on the full path, in the commit message on the bounded
path.

**Summaries and checkpoints.** When a round changed any state or any
note, end the turn with a delta: thread / state / one-line position /
note, per changed thread. Criteria go in a separate table above the
proposals — criterion / kind / satisfied by — because listed among
them a criterion gets read as a proposal and closed like one. A
criterion enters the delta when its kind or its satisfaction line
changed; it has no state to change.

The **note** column carries what a state cannot say: a relation to
another thread (absorbs #x, conflicts #y, serves #criterion), a
material finding pending on a closed thread, an assertion the
discussion has retracted (conflict with #y withdrawn: draw order
traced), and the conditions a closure came with. A retracted relation
is recorded as retracted, never deleted. Notes carry no state and
convergence ignores them; write one where it carries information, not
on every row.

A **checkpoint** is a display of the full table,
and it is ASSEMBLED, not recalled: sweep every prior delta and
collect every THREAD slug ever minted; each appears exactly once, in
its current bucket, closed buckets first. Criteria are assembled the
same way into their own table, where they have no bucket because they
carry no state: every criterion ever named, with its kind and its
current satisfaction line. A thread slug you cannot place is a
tracking failure to repair in that turn, not a row to drop. The checkpoint happens at two
moments: when proposing convergence, and before
the hand-off to planning on the full path. On the bounded path, a
ledger that holds a single thread skips it. The full
table is presented for contest ("contest any of these"), one batch
confirmation over the whole ledger — never a per-item ratification
questionnaire.

**Who moves what.** You may move threads freely between the open states of a thread.
The owner's explicit word closes a fork; on a thread with one shape
standing, it confirms the closure on its argument, or contests it with a
goal, a fact or an argument. A word given during the discussion ("drop
the polling idea") counts, at a fork or with a reason that survives the
challenge; no particular phrasing is required. Their word closes what it names:
a word that points at the ledger ("build it as the table says")
closes the table's contents. A word that requires interpretation — a
blanket positive ("sounds good", "all fine"), a sentence that may or
may not cover a thread —
closes nothing: mark the threads your reading would close as
`presumed-settled`, state the reading, and let their next word — or
the batch confirmation at the next checkpoint — promote or correct
it. A displayed checkpoint table changes this: a positive word given
against the table IS the batch confirmation and closes what the table
holds, because the table is what makes an otherwise vague word
specific. A goal's wording is never closed so: it is drafted as its own
item under `skill@knowledge-architect-goal-setting@drawing-out-intent`. Do not solicit closures: a yes/no question inviting assent to one
option ("so we go with X?") is an approval question wherever it
appears; a legitimate closing question presents the argued fork and
asks for a ruling between positions. The checkpoint's batch
confirmation is not this pattern. When the ledger holds a single live
thread and a rival still stands, give even that confirmation the
argued-fork form.

**No thread closes before the record search of loop step 1 has run**,
in any closed state, by the owner's word or by yours. Until then, a
word of the owner that would close a thread, an explicit word at a
fork, a positive word against a displayed table or the batch
confirmation included, leaves it `presumed-settled`: say so in the
delta. Once the search has run, each thread held only for it closes
on the word already given, with no second question, unless an entry
the search returned bears on it, which
`skill@knowledge-architect-design@decision-authority` routes.

When no rival stands — the alternatives are recorded `ruled-out`, and
raising one again would be a stall and inventing one would be padding
— there is no fork to present, and the closing move is not a question
at all: the thread closes `argued`, below. **A thread whose question
`primer@question-authority` gives the owner, a fork among them, closes on the
owner's word**, a fork put as the argued fork that section describes.

Closure by you, not the owner, exists in exactly three declared cases:

- `argued` — a thread with one shape standing, each rival out by a
  named fact or binding constraint. You close it on its argument, and a
  rival defeated so you close `ruled-out`, naming the fact. The turn
  lists both under "Decided", per `primer@decided-section`. A rival nothing defeats makes a fork, and
  the thread stays open.

- `withdrawn` — a proposal of your own, when your own argument or
  evidence defeats it and the owner has not adopted or built on it.
  The state is proposer-symmetric: a proposal the owner retracts
  themselves is recorded `withdrawn` too. `ruled-out` marks a
  proposal that lost an argument and carries why it lost into the
  record; `withdrawn` marks one its own proposer gave up on. When the
  withdrawal follows defeat by argument or evidence, record the
  defeating reason — the Reopening record test reads it.
- `parked` — your own dissent after the owner's ruling at a fork (`skill@knowledge-architect-design@decision-authority`), and the observation
  recorded during a bug hunt for a later discussion (`skill@knowledge-architect-design@incumbent-evaluation`).
  Every parked thread names the evidence that would reopen it, as a
  cause, AND its re-entry point: the event or checkpoint at which it is
  re-proposed. A parked thread missing either one is open. A cause with
  no re-entry point names evidence nobody is scheduled to look for. The
  cause is named on the ledger, and judged and written as
  `skill@knowledge-architect-decision-recording@ruled-tripwires` says;
  the thread stays parked whatever the standard rules on its cause.
  `superseded` is not a fourth case:
  threads absorbed by a proposal close when that proposal closes, on the
  owner's word approving it by name or `argued`, and until then the
  absorbed threads keep their state. A displayed checkpoint showing the absorbing thread and the
  threads it absorbs satisfies that by-name requirement, for the reason
  the batch confirmation works there at all: the table is what makes an
  otherwise vague word specific. Away from a displayed table, the word
  has to name the proposal.

**Criteria.** A criterion is what proposals are judged against, so it
takes none of the states above: those are fates for a proposal — won,
lost, deferred, absorbed, retracted — and a criterion has
none of them. It is instead one of two kinds. A **binding** criterion
rules out any proposal that fails it. A **weighed** criterion makes
failing it a cost the owner rules on. Criteria may be stated in the
discussion or DERIVED from what the project has recorded: its goals, its
decisions, and the directives and contracts of its `CLAUDE.md` and
`README.md` files. A criterion derived
from a goal is binding: the goals are the owner's intent. A criterion
derived from a recorded decision is binding as a stated presumption until
the decision is reversed: by you, where its argument is defeated and no
fork stands, or by the owner at a fork, because a decision binds only as
a presumption that a better argument may rebut, per `primer@goals-bind`.

Each criterion carries a satisfaction line, and this is what the owner
reads at convergence: **met**, naming the decided threads that meet
it; **unmet-and-accepted**, which needs the owner's word naming that
criterion rather than a blanket confirmation; or **unmet**.
`unmet-and-accepted` is available to a WEIGHED criterion only. A
binding criterion that is unmet blocks convergence, and no word
waives it in place: the moves are to change the proposal, or to demote
the criterion to weighed — a change to the criterion, recorded as one,
which a criterion stated in the discussion takes on the owner's word,
and one derived from a decision only once that decision is reversed. A
criterion derived from a goal is demoted only by
changing the goal, under `skill@knowledge-architect-goal-setting`. Were acceptance available to both
kinds, binding and weighed would differ only in how much ceremony the acceptance takes.

**`presumed-settled`** is a labeled claim about the owner: a word of
theirs would close this thread, but cannot yet, because it is unclear
or because the record search has not run. It is deliberately an open
thread state — a presumption never counts toward convergence. Each
time the owner's arguments again depend on an unclear word's
presumption, its evidence refreshes, and one the owner's arguments have
not depended on for two rounds is re-surfaced — in the next delta, or
as a standalone note when no recent round produced one — rather than
silently carried. A word held for the search settles when the search
has run, as "Who moves what" says.

**Reopening — closed is not frozen.** This rule is the single owner
of the novelty test. The owner reopens a closed thread by their word
alone. The reopening decides nothing: a new pick at the same fork needs
a goal, a fact or an argument, a new weighing the owner states
included. You reopen one with a new argument or new evidence named, as a
material finding — the material-findings protocol (`skill@knowledge-architect-design@decision-authority`)
owns the mechanics.
The record arbitrates novelty: an alternative counts as
argued-and-lost only when a recorded reason covers it: a `ruled-out`
thread, or a `withdrawn` thread recorded with a defeating reason, of
this discussion's ledger or of a deliberation kept where
`skill@knowledge-architect-decision-recording@three-homes` says, or a
`rejected` entry. To
decline surfacing a finding, cite that record; if no recorded reason
covers the discriminating fact, the finding is new. A reworded
proposal that defeats or evades the recorded reason is new by
definition, and new evidence qualifies regardless of how the argument
previously went. Re-arguing a closed thread with nothing new is a stall. Late
reframing is welcome — a new proposal may supersede several settled
threads at once when it can be argued better than what it absorbs.

**Arguments are not tracked.** Only threads carry state. One argument bears on
several threads at once and displaces other arguments, so giving
arguments state would need a many-to-many relation that a delta row
cannot show — and the note column already carries the relations that
have to be visible. An argument that outgrows its thread is promoted
to a thread of its own, explicitly.

**No selection dialogs.** Within a design discussion, harness choice
dialogs (button pickers, option prompts) are not a discussion move:
they truncate the option space to a label, hide the reasoning that
belongs next to each option, and collect a click where the exchange
needs an argument. They stay legitimate for out-of-band practical
choices whose option space genuinely is closed and consequence-free.

## The loop `##discussion-loop`

1. **Ground first**: read `primer@verify-before-relying` again, whole,
   then the project's record: its homes before the first round, and its
   search when this step says. The
   goals home of the project's root; its principles home, whole; the
   design homes of the root and of every Component the question
   touches; their `rejected` homes; their
   `README.md` files, which state their contracts; and a search of the
   record by `grep` for the question's subject. Then draft the shapes,
   the owner's proposal if one was made and your own, and challenge
   each on its failures, its costs and its benefits, with measurements,
   in the slots step 4 gives every proposal.
   **Once the shapes settle, and before any thread closes, a record
   search runs, with the draft as its work.** It reads a selection of
   the record: every goal; the principles in the scope of the
   Components the planned files touch; each seed, those you give and
   those its seed review adds after reading the titles of the record,
   with the entries that cite it and those it cites, and the
   `rejected` entries, issues and tripwires attached to the design
   heads among them; each entry the seed review pulls in; and every
   entry of a declared register whose `search-whole-for` names a
   Component the planned files touch. The draft is
   the draft of the document that will carry the deliberation, in the
   form of the path you expect: on the full path, the draft of the
   spec, which `skill@knowledge-architect-planning`, loaded then,
   writes as `skill@knowledge-architect-planning@when-planning-starts`
   says; on the bounded path, the draft of the commit message, which
   you write in your scratch space, holding what the planning skill's
   draft holds: what the work is, what is decided, the threads as they
   stand, the design as proposed and the losing alternatives, not the
   arguments; the full record is written into the commit message after
   the search. The
   classification after the search still decides the path. A searcher
   given the question alone cannot tell whether a `rejected` design
   comes back, since that verdict is given against a shape. When the
   shapes settle is your judgement, with no count of rounds; the
   grounding is complete only once the search has run, and until then
   each round states the grounding it rests on, the homes read and the
   grep, and that the search has not run. A goal the discussion sets
   through `skill@knowledge-architect-goal-setting` is no part of the
   search's work; only its consequences on the design are. It is the
   discussion's one search of the draft, never a pass over what
   changed since the first rounds.

   **Where you expect the full path, once the draft exists and before
   the search, and where the test sends the work to the full path after
   the search, at that moment, dispatch `agent@knowledge-architect-code-split-scout`**
   with the draft as its work, as its description says: it reads the
   code the work touches from a point of view apart from yours, which
   drafted the shapes it judges. It reports signals and decides
   nothing. Each signal it reports in a unit the work writes into
   opens a thread of the discussion, where you weigh it and
   write the split's shape, or that none is made, into the draft before
   the search, so that the search reads it, or, for a scout dispatched
   after the search, with a search of its own, the thread staying open
   until the search has run. Where none is made over code the work
   does not write, a doc comment not counting as writing it, and the
   signal is not outweighed by the signals against a split, it becomes
   an issue of kind `design`, per
   `skill@knowledge-architect-issue-tracking`, whose re-entry point is
   the design or the planning of the next work that changes that code;
   an outweighed signal owes no issue. Each one outside the work's
   area is routed as
   `primer@met-outside-the-task` says, since the plan document takes no
   work its discussion did not decide, and so is a signal over code a
   work does not write met where that work is implemented or reviewed;
   where that routing opens an issue on a split of code, the issue
   takes the same kind and re-entry point. The bounded path dispatches
   no scout. On it, a signal for a split met over code the bounded work only
   touches opens an issue of kind `design`, with the re-entry point
   above, since no audit reads code; an issue on a split that the
   search grades `trigger-met`, because the bounded work changes its
   code, stays open: the bounded path does not owe the split.

   Run the search, the saved workflow
   `knowledge-architect-record-search`, as the description of
   `agent@knowledge-architect-record-searcher` says, with the draft as
   its `work`, each thread's slug in its `subjects`, as its `planned`
   the files of the project the draft says the work will change or
   create, and as its `seeds` the decisions read so far that the
   problem and the shapes rest on or may change, never a goal: a goal
   is graded whole by a goal agent whatever the seeds, and an entry
   citing a seed is never `unrelated`, so a goal seed puts every
   selected entry citing it in `generated-lines.md`, and into the
   outcomes the round after the search states. Keep the directory the
   workflow returns as `search` until the review before the merge:
   the design-conformance reviewer reads there what the search left
   out.
   `cargo klarch show <kind>@<anchor>@<id>` reads any other entry the
   question bears on. Act on the verdict files the search writes as
   that description says, each verdict by its action:

   - `respect`: the shapes keep within the quoted sentence;
   - `check-reversal`: `skill@knowledge-architect-decision-recording@reversal-check`,
     and the backstop of `skill@knowledge-architect-design@what-earns-a-head`,
     before a proposal that would change the entry;
   - `goal-setting`: `skill@knowledge-architect-goal-setting`, for the goal;
   - `new-argument-needed`: the design is proposed again only with a new
     argument, by the Reopening rule;
   - `close-with-the-work`: on the full path, the commit that adds the
     plan document closes the issue, per
     `skill@knowledge-architect-planning@spec-or-milestone`; otherwise
     the work's commit closes it, per
     `skill@knowledge-architect-issue-tracking`;
   - `rule-before-work`: ruled before the work is designed further or
     built, by the authority `primer@question-authority` names, which
     also says what of the work waits for a question it gives the
     owner: a firing by
     `skill@knowledge-architect-issue-tracking@movement-instruction`, and
     a dependency, a trigger or a re-entry point in this discussion.

   The findings revise the draft; the premortem and the convergence
   follow. The round after the search states the outcome of each
   verdict other than `unrelated`: the answer the discussion gives,
   that the design respects it, or that it stays open. On the full
   path, the plan document records them. When a thread opens, after the search, on a
   subject its work did not cover, run a search of its own, with the
   draft extended by that thread as the work and the thread as its
   subject: the search judged the record against the draft it was
   given. Its selection is graded whole against the thread, the
   entries the first search read included, and no verdict of the
   first search stands for it. Where the record is silent, read the code and its history; where it is empty, state that the record starts with this
   discussion. A record that
   carries a verdict but no decision — a review, an audit, an
   automated report, a prescribed change nobody ruled on — grounds
   the discussion without settling it: open a thread against its
   prescription and argue it like any proposal. A recorded decision is
   different; it carries its argument, and the source of each premise a
   session could not derive, and the Reopening rule governs it.

   Grounding also runs outward, under a narrow test. Propose a
   prior-art survey only when other projects have faced THE SAME
   question and shipped inspectable mechanisms answering it — pointer
   ownership in an immediate-mode UI, retry semantics, cache
   invalidation. Then name the class, the candidate sources, and the
   cost, and run it only on the owner's word. This is available at any
   point in the discussion, not only at the start, and it is not
   stall-breaking evidence: it needs no pre-commitment about which
   position it would flip, because a survey commonly replaces both
   positions rather than choosing between them.

   An adjacent literature is not prior art. When the answer turns on
   facts private to this project — its own data, its own contracts,
   its own two conflicting definitions — no outside mechanism answers
   the question, and surveying the general area spends a round on
   material that cannot discriminate. Nearly every problem has a
   general framing; having one is not the trigger. The test is
   concrete: name the problem class and at least one place you expect
   the answer to exist. Not knowing WHICH mechanism others shipped is
   the reason to survey; being unable to say the class has been
   answered outside this project is the reason not to.

2. **Name the criteria**: state early what the decision must
   achieve — the constraints and goals proposals will be judged
   against. Criteria are argued and refined like anything else.
3. **Round**: bring argued proposals, including your own new ideas.
   The proposal space is wider than the literal request — the request
   is where the discussion starts, not a limit on what may be
   proposed. Welcome moves include (not exhaustively): a novel
   alternative that supersedes the shapes under discussion; a
   solution that also covers an adjacent problem when bundling them
   is implementation-cheaper; an adjacent concern raised now because
   deciding it would shape this implementation.

   When presenting a proposal, do not assume the owner is an expert.
   You have to make sure the owner understands the implications of every proposal.
   In order to achieve that, add drawings, snippets of pseudocode,
   and any other descriptive content that would help the owner understand better.

   When genuinely distinct defensible shapes exist,
   present them as separate threads. To claim one shape dominates,
   name its nearest rival and the discriminating fact that defeats
   that rival — "no rival worth naming" is itself a claim, tested
   like any other; never pad with alternatives to reach a count.
   Factual questions are grounding: answer from the source, a
   measurement or the record what they answer, per
   `primer@question-authority`, and ask the owner, freely and early,
   the facts only the owner holds (their users, their plans, the scale
   they expect). Preference questions need
   an argued default attached, and earn their place only when the
   answer would change your proposal.

4. **Argue both ways**: the exchange is symmetric until a decision,
   and this step owns the rule: every proposal, whichever party made
   it, owes the same slots — why it should work, what it costs, what
   it enables or rules out later — and gets tested with the same
   rigor. The owner's proposal is a claim to test, not a directive to
   follow — only their word at a fork, or an argument that survives the
   test, converts their statement into a directive (see `skill@knowledge-architect-design@decision-authority`). Fill its missing slots, test
   it against the criteria, and when a shape exists that meets a
   named criterion theirs fails, propose it against theirs even when
   theirs would work; filling and testing their proposal is your job,
   not a courtesy. Argued agreement is legitimate. Objecting to a
   proposal you have no argument against damages the discussion the
   same way agreeing with one you have not tested does. A factual claim
   doing closing work carries its provenance — measured (with the
   command that re-takes it), read in a named source, or assumed, as
   `primer@verify-before-relying` asks of every claim — and a thread may close over assumed
   claims only if each assumption is named as a cause on that
   closure, or, where only the built code can check it, as an acceptance
   criterion or a claim of the step that builds it, as step 7 splits them. In the other direction, reverse when the opposing
   argument explains something your position cannot, or survives an
   objection your position fails — not merely because the owner
   insists. "Both have merits" with no synthesis proposal is a
   stall; a synthesis argued as its own proposal (what it takes from
   each side and why) is a legitimate move.
5. **Build discriminating evidence when stalled**: when positions
   rest on intuitions, a further round restates them and adds nothing
   either party could check; build evidence rather than trade
   intuitions, per `primer@verify-before-relying`. Build the
   discriminating artifact the project affords — a failing test, a
   throwaway prototype, a benchmark, a mockup. Evidence that the
   project's goals or design heads rule out is not built, whatever the
   stall; the fork goes to the owner as a tie. Before building, both
   parties state which outcome would flip their position; an artifact
   built without those pre-commitments cannot change either position,
   so it settles nothing. If the owner declines to pre-commit, build
   on their word and present the result as data, not as a verdict. A
   tie is a legitimate verdict: when the options differ by less than
   the cost of discriminating between them, say so and let the owner
   pick. Evidence gathered by several parallel investigations is
   reported as ONE round when the pieces bear on the same threads: the
   unit of the discussion is the round, not the arrival of a result.
   When one investigation returns something that
   invalidates what the others are still testing — an infeasibility, a
   defeated premise — report it when it arrives, before the other arms
   finish, naming what it invalidates and whether the rest are still
   worth completing. The threads here are open, so this is ordinary
   argument and NOT the closed-thread protocol, whose default and
   closure rules do not apply to a thread nobody has closed. This does not
   license shorter turns — the consolidated report carries the full
   depth of every piece.
6. **Converge**: convergence HOLDS when every PROPOSAL thread is
   closed, every criterion carries a satisfaction line, no binding
   criterion is unmet, and the discussion is quiescent — the round in
   which the last thread closed introduced no new thread, no
   reopening, no new argument. It
   is proposed before it holds, so a `presumed-settled` thread may be
   live when convergence is PROPOSED — putting that bucket in front of
   the owner is what the proposal is for — and never once it holds.
   Silence you produced is not quiescence: before proposing
   convergence, name the last new argument or probe you brought and
   what it produced.

   Convergence is PROPOSED, never requested, and only once the record
   search of step 1 has run, since no thread closes before it: show the checkpoint
   table, with the `presumed-settled` bucket in view — the batch word
   promotes that bucket, and convergence holds when it
   lands in a round that introduces no new thread, reopening, or
   argument. Otherwise the new material opens as threads and
   convergence is re-proposed.

   When convergence can be proposed, prepare a premortem, where
   `skill@knowledge-architect-design@decision-authority` says it runs. See below.

7. **Premortem before convergence**: assume the design shipped and failed.
   Name the most plausible causes, each naming the decided thread it stresses.
   A premortem whose causes stress no decided thread is not finished.

   During this step, it is possible for a new MATERIAL finding to surface against
   a decided thread. In that case, convergence cannot hold, the invalidated thread reopens,
   and the discussion continues.

   If the design holds against the premortem, what survives is named as causes,
   except a cause that only the built code can check. Its firing would show
   either the work unfinished or the decision wrong:
   - **The work unfinished**: it is a claim of the step that builds it, with
     its test, which the spec-conformity review judges.
   - **The decision wrong**: it is an acceptance criterion, admitted only
     where it meets conditions 1, 3 and 4 of the standard below.
     `skill@knowledge-architect-planning` writes it into the plan document, or,
     on the bounded path, the change applies it as a test.
   **A cause is named, not ruled.** It is judged by the standard below at the end of the work
   that implements the decision, on its wording then, as
   `skill@knowledge-architect-decision-recording@ruled-tripwires` says, and
   no cause is put to the owner.

   **No acceptance criterion is put to the owner.** The standard ranks it, as
   it ranks a cause. A criterion names the decision its firing reopens. Its
   firing opens a design discussion with the owner on that decision, per
   `skill@knowledge-architect-planning@acceptance-criteria`. You may reword its
   observable when it is written, on a review finding or at a later change,
   listing each change in the turn's "Decided" section, per
   `primer@decided-section`.

   A tripwire watches one premise of a recorded decision: a failure that would show the decision
   wrong and that nothing else in the project reports. Most causes a premortem names are not that,
   and are not written.

   **A cause becomes a tripwire only when all four conditions hold.**

   1. **The failure is silent.** Every procedure that meets it counts it as success: the tests and
      gates pass, no work is stopped by it, no review reports it as a defect of the decision, and no
      request names it. A failure that fails a test or a check, stops the work that meets it, or
      arrives as a request for what the decision refused reaches the decision without a tripwire.
      Where a script could compute the firing, write that check instead: in the work, where its scope
      admits the check, and otherwise as a `todo` issue that names it. A check of the work being
      built is no tripwire: it is that work's acceptance criterion where its firing would show a
      decision wrong and it meets conditions 1, 3 and 4, and otherwise a claim of the step that builds
      it. A check that can be written only after another event, such as the end of a migration, is a
      `deferred` issue whose trigger is that event.
   2. **The evidence lands where tripwires are read.** It is in the tree, the history, an audit
      report, or a retrospective file the intake receives. Evidence that exists only in a session's
      transcript, or only in what the owner sees while driving a session, reaches no occasion that
      reads the tripwires.
   3. **The evidence is what the decision says must not happen.** A clause that counts what the
      decision instructs or endorses fires on the decision working.
   4. **A number has a basis.** A bound in the firing clause comes from a measurement or an argument
      the decision's record carries, its head, or its plan document before the head is written, and
      exceeds the noise of the instrument that takes it. Otherwise the clause names the event,
      specific enough that two readers agree whether it occurred: "it gets slow" names none.

   **The owner's word admits no tripwire alone.** A cause the owner proposes, or one derived from the
   owner's words, is judged by these conditions like any other, and a tripwire that fails them is not
   kept, whoever proposed it. A ruling of the owner that a tripwire restates, such as a bound or an
   exception, lives in a design head, which the tripwire cites.

   **A slip is no firing.** A slip is a failure to follow an instruction that the review of the work
   itself, or a check run on that work, reports. A clause on how sessions follow an instruction never
   fires on a slip, however often slips recur in separate pieces of work, since each slip is that
   procedure working, and the failures it misses are what the clause can watch. The clause fires only on a failure that passed the procedures of its own work and
   that a later procedure reports, such as an audit, the review of a later branch that reads the text
   without having written it, or a retrospective file the intake receives. A clause that watches
   whether an earlier procedure catches what it exists to catch, or what a decision gives in real use,
   is outside this rule. Where a clause fires on both a slip and something more, strike the slip.

   **A doubt keeps the cause, briefly.** A cause that no condition clearly excludes and that the
   conditions do not clearly admit is recorded with a short horizon. A wrong keep costs reading until its horizon; a wrong drop loses the evidence for
   good, unless the owner would see the failure anyway, by using the project or by carrying work with
   its agents: then a wrong drop costs little, and a cause in doubt may be dropped. That weighs a
   doubt only; it never drops a cause the four conditions admit.

   The entry is a level-two heading in the tripwires home of the Component that owns the decision,
   naming the decision and the premise it watches, its slug last:

   ```markdown
   ## Guarding `design@<anchor>@<id>`: <the premise watched> `##<slug>`

   **Fires when:** the event, or a count with its basis.
   **Response:** reopen the decision by its reference, or open an issue of a named kind.
   **Re-entry:** an occasion that holds the evidence.
   **Watches until:** the occasions after which the cause, unfired, no longer will.
   ```

   **Watches until** names the first occasions that exercise the decision, so that a command over the
   history counts them from the commit that wrote the line: commits on the main branch that change a
   named path or the guarded head's text, release tags, audit reports of an axis, specs and
   milestones deleted at their landing, a slice's spec moved under its milestone's `harvested/` being
   none, or one event the tree shows, such as the first issue a consumer of an
   interface opens; never an occasion that only a session's transcript holds. A relocation, a commit
   whose added lines are exactly the lines it removes, is no occasion, since it exercises no decision.
   Its length is the writer's judgement, short for a cause kept on a doubt, and no count is kept in the
   entry.
   `standing` is for a guarantee whose failure stays silent and permanent, with the reason in the
   entry.

8. **On the full path, hand off to `skill@knowledge-architect-planning`, in this
   session.** On the bounded path there is no hand-off: the work
   continues in the change, and the deltas are the draft of the commit
   message that carries the deliberation.
   The ledger, the criteria table, the arguments and the facts they
   depended on, the designs as they were presented to the owner, the
   premortem, its causes and its acceptance criteria live in this
   conversation and in the harness's transcript of it. The planning
   skill assembles them from the transcript into its plan documents,
   before the session ends, for the reason
   `skill@knowledge-architect-planning@when-planning-starts` gives, and
   owns which ones and their shape.
   Each round's delta is what that assembly reads.

The plan document is the full account of the
discussion, assembled from its transcript: every thread with its proposer
and final state, the arguments on each side as items, the owner's
rulings attributed with the message each answers, the verbatim words of its design
discussions in its committed transcripts, the losing alternatives with their reasons, and the
causes the premortem named, each with its outcome once the work has judged it.
The decision record is the durable harvest of that account, written when
the work that implements each decision lands, under
`skill@knowledge-architect-decision-recording`: each decision a decided
thread carries becomes a design entry when it earns one, and a shape that lost
to an argument earns a `rejected` entry only when that skill's
tests say so. Open state goes to the issue register and the tripwires
homes, under `skill@knowledge-architect-issue-tracking`. A decision that no
work implements and that is not part of any spec is recorded when it is made, per
`skill@knowledge-architect-decision-recording@when-recording-happens`.

## Work that may need a Component of its own `##when-to-split`

**A Component may need creating or splitting** when work belongs to no existing Component, or when
code added to a Component meets a ground for a Component of its own, as
`skill@knowledge-architect-component-creation@component-criteria` states them, a second reason to
change alone being none.

Before placing the work, load `skill@knowledge-architect-component-creation`, which holds the default
criteria, the shapes and the procedure. A split is probably cut in the wrong place where it needs
many new dependencies, would create a dependency cycle, or would have every expected change cross
the new boundary, counting the changes the goals already predict. A creation or a split is a design
decision, never a step taken while writing code.

## Keep-or-change (evaluating an incumbent design) `##incumbent-evaluation`

A recurring bug trend, a refactor proposal, a questioned pillar: run
the same exchange, plus:

- **Fresh discussion, trend framing.** Do not advocate a design
  direction during the bug hunt that raised it: while an incident is
  open, a redesign proposal is judged as scope creep, and the trend
  evidence is lost when the incident closes. At the trigger moment,
  record the instance and the suspicion
  as an observation, not a verdict: an issue entry of kind `design`,
  under `skill@knowledge-architect-issue-tracking`. Finish the fix; then argue the
  direction in a discussion whose entry point is the recorded trend,
  not the incident — a new session when the incident still dominates
  the context. Propose that discussion by name before the current
  work lands; it is the parked observation's re-entry point. The
  owner may still decide immediately — their authority is not
  suspended — but your recommendation waits for the fresh frame.
- **Sequence direction before cost, inside one decision.** Argue the
  direction on its merits first, so migration cost does not anchor
  the exchange: brought in early, migration cost is the only quantity
  on the table, and the direction gets decided by it before its merits
  are argued.
  But cost enters before the verdict is recorded: a direction chosen
  in ignorance of an unaffordable migration is not a decision — the
  cost will be discovered later and force the decision to be remade.
- **Verdicts must be falsifiable.** Every verdict on an incumbent design
  names the specific evidence that would flip it, as causes judged as
  step 7 says.
  "Each bug has a fix" is the unfalsifiable non-answer.
- **Compress before concluding.** The recurring cost is not
  diagnosed until one sentence names the mechanism producing it. The
  owner brings instances and a suspicion; writing that one-sentence
  mechanism statement is your job.
- **The losing side relocates, never deletes.** Record the losing
  alternatives in the plan document, or the commit message on the bounded
  path; which of them earn an entry is
  `skill@knowledge-architect-decision-recording@losing-alternatives`. Design
  the winner to absorb what was right in them.
- **Incumbent behavior counts as a constraint only on evidence.** A
  behavior is established by a document that argues it — a commit
  message that argues it counts, and in most projects it is the only
  home such an argument has, and so does a comment at the code that
  states its reason — OR by observed use: consumers,
  telemetry, bug reports about its absence. Behavior with neither is
  an implementation coincidence — question it, and raise it with the
  owner before deciding anything on its behalf. Do not treat
  "undocumented" as "disposable" in a project that documents nothing.

Verdict record — the account step 8 hands off on the full path, or
the commit message carries on the bounded path, specialized for a
verdict on an incumbent. Fill every slot. A decision that evaluates no
incumbent design hands off under step 8 alone: it has no recurring
failure to diagnose, so it has no Mechanism slot to fill, and this form
is not the shape for it.

- Verdict: keep | change (one line)
- Mechanism: the one-sentence statement of what produces the
  recurring failures
- Causes: the specific evidence that would flip this verdict, each with its outcome
- Losing alternatives: what they were, and where the winner absorbs them
- Recorded at: the plan document, or, for a verdict no work implements,
  such as keep, where the bounded path puts its record; the design
  entry of the owning Component, when the verdict earns one, at the
  harvest or, on the bounded path, when the verdict is made
