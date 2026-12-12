---
name: knowledge-architect-decision-recording
description: MUST use before writing into a design home, the principles home or a rejected home, whatever the activity — a decision about how the project or one of its Components is built, including anything its intended consumers may depend on — in order to decide whether it earns durable text at all (most implementation choices do not) and where that text lands. Covers when recording happens, the reversal check that comes before everything else, which Component owns it, the split between the design home, the rejected designs and history, what earns a head, what a head holds and how it is shaped, where a head is written and how a slug is renamed, and how a premortem's causes become tripwires.
---

# Recording a decision

Scope: turning a decision about **what we build** into durable text. Whether it earns durable text
at all, when it is written, which Component owns it, what goes in the design home, what stays in
history, and which of a premortem's causes become tripwires, and when.

Not covered here: **having** the discussion (`skill@knowledge-architect-design`);
**writing the spec or the milestone document** that carries a decision until its work lands
(`skill@knowledge-architect-planning`); **parking something undecided**, and writing a tripwire's
entry (`skill@knowledge-architect-issue-tracking`). A decision about the agent configuration itself
is both this and `skill@knowledge-architect-agent-configuration`: that skill owns how to write the
configuration, this one owns where the argument lands.

## When recording happens `##when-recording-happens`

**A decision is recorded when the work that implements it lands, not when it is decided.** A
design home holds built intent: the design as built and its reasons, against which the code is
checked. A head written before the code exists would report a defect in code nobody has written.
While the work is open, the decision is unbuilt intent, and the spec or the milestone document is
the only place it exists, on the main branch or on the work's, except on the bounded path of
`skill@knowledge-architect-design`, which builds it in the change that decided it and records it in
that change's commit message. Writing it into the design homes from there is
the **harvest**, and it happens in the change that lands the work.

A decision that no work implements, such as a policy, and that is not part of any spec, is
recorded when it is made: there is no implementing change to wait for. The second entry test of
`skill@knowledge-architect-decision-recording@what-earns-a-head` admits it, as a decision that no code and no text of the project states.

**A default awaiting the owner is built as written, per
`skill@knowledge-architect-plan-execution@working-a-slice`, and recorded at the harvest like any other
decision**: a head's text does not depend on the owner's ruling, since an approval is no ground. A
ruling that picks another shape is a repair, landed as
`skill@knowledge-architect-review@what-review-leaves` says.

## Does it reverse something already recorded? `##reversal-check`

**Ask this first, because the answer decides everything else the recording does.** A decision routed by what it
_is_ lands in the Component that fits its subject. A decision that reverses a recorded one lands
there too, and the incumbent leaves its home in the same change. Get the order wrong, routing the
new decision before searching for the one it replaces, and the tree ends with two homes for one
question, the old one still asserting what the new one denies.

**Search for the statement you are about to replace, not for a slug.** The slug you would look for
is the one you have not written yet, and the incumbent's own name is rarely the words you are
thinking in. Grep the subject's terms across every document that carries decisions (the design homes, the
`rejected` homes, the scoped `CLAUDE.md` files) and the comments of the code the subject
touches, then `git log -G'<term>'` for the argument behind them. Say in the commit message what you
searched and what it returned. A search that returned nothing is a finding worth one line there.

**If nothing holds it, carry on to the entry tests of
`skill@knowledge-architect-decision-recording@what-earns-a-head`.** If something does, do all of the following, in the same
change, which for a decision a plan document carries is its harvest, per
`skill@knowledge-architect-decision-recording@when-recording-happens`:

- **The Component is the one `skill@knowledge-architect-decision-recording@owning-component` gives
  the successor**, whether or not it is the incumbent's. Where it is another Component, the
  successor is written there as a new head, and the incumbent's head is removed from its home in
  this change, so no commit holds two homes for one question.
- **It earns durable text whatever the entry tests of
  `skill@knowledge-architect-decision-recording@what-earns-a-head` say.** The
  incumbent's head now states something false, so the minimum is rewriting it, or replacing it by
  the successor's head where the successor goes to another Component; a rewrite keeps no statement
  whose premise the successor defeats, each kept statement argued again as a dependant's argument
  is. The entry tests
  decide whether a _new_ decision earns an entry, not whether a false one may stand.
- **Rewrite the head in place** where the Component is the incumbent's (`skill@knowledge-architect-decision-recording@current-design`), and give the new statement its own slug when it is a new
  statement. Keep the old slug only where it still names the same decision. The slug and the
  title do not mislead about the decision, per `skill@knowledge-architect-decision-recording@head-shape`. A rename is
  cheap, and the checker lists every reference it leaves dangling in the files it reads, per
  `primer@where-knowledge-goes`.
- **Move the incumbent into the `register@*@rejected` of the successor's Component** (`skill@knowledge-architect-decision-recording@losing-alternatives`) with its reason and a
  validity marker, stated as strongly as it was originally made, if it meets one of the tests of `skill@knowledge-architect-decision-recording@losing-alternatives`, and cite it from the new head,
  or, where nothing is built in its place, from the head of absence that section's table asks for.
  Where that Component is another, the `rejected` entries the incumbent's head cited move with it
  wherever the successor's argument covers them; one it does not cover, that no other head cites
  and for which no head of absence is written, leaves its home.
- **Argue it under `skill@knowledge-architect-design` first**, if it was not: a reversal contradicts
  a statement of the incumbent, the second case of the backstop of
  `skill@knowledge-architect-decision-recording@what-earns-a-head`.
- **Delete the tripwires guarding the reversed decision.** `skill@knowledge-architect-issue-tracking` owns that movement.
- **Repair every text that points at or describes the old behaviour**: the skills, the subagent
  definitions, the scoped `CLAUDE.md` files, the `README.md` of each Component that exposes it, and
  the generated headers. Grep the behaviour's wording as well as the slug, since a pointer that
  describes the behaviour without naming it is the one a slug grep misses. A sentence about the
  past that named the old slug is rewritten to state the present, or removed, never retargeted and
  never turned into plain text, as `skill@knowledge-architect-issue-tracking` says of a deleted
  entry, a record of a deliberation naming it as `primer@where-knowledge-goes` says; a verbatim quotation of the owner is left as it is, with a reference to the current entry
  beside it. A head or a principle whose `**Relies on:**` list names the incumbent stands on it:
  its argument is argued again against the successor, not only its reference re-pointed.
- **Close the issue entry that asked the question**, in this commit rather than a later one, and
  rewrite whatever half of it survives rather than deleting the whole.

## What earns a head `##what-earns-a-head`

The project's **consumer interface** is what its goals name an **intended consumer** for, such as a
type or a signature that crosses the boundary of a separately built unit (a crate, a package, a
library, a module others import), a file format, a document grammar or a command line that an
intended consumer uses. Everything else the project exposes is **internal**.

**A change keeps a Component's function** when every statement of its **purpose head**, the head of
the root's design home that argues why the Component exists, stays true, and the change needs no new
statement there. Where the Component has no purpose head, read its function from its README and its
code, and state that reading for the owner to contest.

**A change keeps the contract** when no other Component and no intended consumer has to adapt, and
none gains a new kind of thing to rely on. Ask of each one: after the change, can it no longer do
something it did, or must it decide something? If neither, it does not adapt.

- It **adapts** when the change takes away something it could do, or leaves it a choice to make: how
  to handle a new kind of thing it must act on, such as an event kind its exhaustive `match` must
  handle, or what to do instead of what it can no longer do.
- It makes a **mechanical migration**, and does not adapt, when every edit it must make follows from
  the change alone and leaves it no choice, even where the change breaks its build: a function, a
  file, a skill or a section moved or renamed; a signature reordered with the same meaning; an enum
  variant that a wildcard arm absorbs or that falls into an existing path.
- It meets **a change of surface**, and does not adapt, when every capability stays and it has
  nothing to decide: a button moved or recoloured, a message reworded, an instruction it only
  installs again.
- A new member of a kind that the Component's README or design home already lists is no new kind: an
  option of an existing command, a supported platform, a displayed field.

Most implementation choices earn no head. A unit of work produces dozens of them, and a design home that
records dozens per unit of work stops being readable and stops being ranked.

**A decision earns an entry in a design home only if at least one of these holds:**

1. reversing it would not keep a Component's **function**, or would not keep the **contract**, as
   defined above these tests. A mechanical migration and a change of surface earn no head by this
   test; test 2 may still admit them;
2. **the same reason must be respected at more than one site, or at none.** A reason is an argument
   against a rival someone could plausibly propose; a name, a path or a value repeated for
   consistency is not one, since nothing argues for changing it and a stale copy is found by a
   search. At more than one site, the reason needs a home each site can cite, and a comment cannot
   be cited. At none: a feature or a practice the project does not build ("we do not do X"), or a
   policy that no code and no text of the project states. An instruction that forbids an act is a
   text that states it, and is counted as a site like any other. For a decision about agent-facing
   text, a skill, an agent or a `CLAUDE.md`, each text that states the instruction is one site,
   other than the decision's own head: a decision stated by one text has one site, and its reason
   lives in that text, beside the instruction. Another design head or principle is a site only where
   its argument stands on the decision, since a reversal makes that argument be argued again; its
   `**Relies on:**` list marks the reliance, and a reliance its body argues that the list leaves out
   counts too, and gains its item. A head that restates the decision's rule is no site, and a
   reference alone makes none. A text that a plan document will write is no site until it is
   written;
3. **its argument turns on the behaviour of something outside the project**: an external
   specification the project implements (a standard, a protocol, a rule set), or an external tool's
   behaviour, read in its documentation or measured; or
4. **its nearest rival was refuted by evidence that cost work to obtain**, such as a measurement,
   a prototype, a survey of other projects or a failure observed in real use. Evidence costs work to
   obtain when a session cannot obtain it again from the present tree by one command: a count or a
   search over the tree is no such evidence; a measurement over runs or over a corpus the tree does
   not hold, a prototype built for it, a survey, or a failure seen in real use is. The evidence that
   an instruction is needed at all, which every instruction about how an agent behaves carries,
   earns no head by itself, and neither does a rewording of an instruction, whatever its evidence.

**A head that passes none of these leaves its home**: its reason moves to a comment at the code or
beside the instruction it explains, and the removal is listed in the turn's "Decided" section. The
owner rules the removal of a head that carries a ranking or a report it attributes to the owner. A
removal loses no text: the entry stays in the history, where `git log -G'<slug>'` finds it.

**The owner's intent earns no head of its own.** A decision that would earn a head only as the
owner's intent is drafted as a goal under `skill@knowledge-architect-goal-setting` where it states
a purpose of the project, a scope that bounds one or a ranking between two, and is otherwise an
argument or a choice at a fork, which lands as the table of what the owner brings, in
`skill@knowledge-architect-decision-recording@head-shape`, says; an argument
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
argument covers is recorded directly, routed by the rule on a new member of a head; where the owner approved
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
design skill, `skill@knowledge-architect-design`, before its text is written.

## Where the consumer interface is recorded `##consumer-interface-record`

**A project records its consumer interface, as the section on what earns a head defines it, in
design heads, each argued from its goals.**

- The root's design home holds one head listing the Components in the consumer interface, and in a
  Rust project the crates, each argued from the goals that name its intended consumers and their use.
- A Component only part of which is in the consumer interface holds a head saying which part. A
  ruling by scope, such as "every item of this module", is admitted.
- An item a crate in the consumer interface re-exports is in the consumer interface at the
  re-exporting path, the one its consumer uses, with every method a consumer can call on it
  there, whatever crate holds the method's code, except, on a type that is no trait object and
  dereferences to none, the methods of a trait only an internal crate makes nameable.
- Each crate states its status in one line that cites the head, as
  `skill@knowledge-architect-development` says.

## Which Component owns it `##owning-component`

The project is partitioned into Components, which its manifest declares. The project's root is a
Component too.

1. Does the decision shape the layout of the project: which Components exist, how they depend on
   each other, constraining more than one of them, or how several of them are shaped or packaged? One Component depending on another constrains
   both: the second gains a dependent and cannot depend on the first. Then it
   belongs in the root Component's design home.
2. Does it shape how every Component is implemented, or every Component of a kind: a rule each of
   them follows? Then it belongs in the root Component's design home. A kind is a
   property a Component has whatever part of the project it belongs to, and can gain or lose
   without moving, such as being published or holding a binary.
3. Does it shape how the code of each of several Components is written, and not every one: a rule
   they follow, neither stated for a kind nor about their shape, packaging or layout? Then
   it belongs in the design home of the lowest intermediate Component enclosing them all, a
   Component whose own files hold no Rust code, or in the root Component's where none encloses them
   all.
4. Does it shape how a single Component is implemented, or its own interface, a rule that it does
   not depend on another Component included? Then it belongs in that Component's design home.

**A decision the principle standard of `skill@knowledge-architect-decision-recording@principle-standard`
admits** goes to none of these homes: it is a principle, in the principles home of the project's
root, its `**Constrains:**` list naming the Components whose design it constrains. A decision about
which Components exist and how they depend on each other stays a head, placed by point 1.

If it is a statement about what the project is _for_ rather than about how it is built, it is a
goal, not a decision. Goals are a register of their own, in the goals home of the project's root,
each entry a level-two heading carrying a slug. A decision that leans on one names it as
`goal@<slug>`. What one Component is for is a decision, the statement of the head that
argues the Component's existence, which point 1 places.

If none of these fits, **ask the owner before writing it anywhere.**

## A principle, and the standard it meets `##principle-standard`

**A principle** is a design decision whose argument states why every future design decision on its
subject must follow it, for a goal of the project or another criterion the argument names. It binds
those decisions as a presumption stronger than a head's, as `primer@goals-bind` says. It is an entry of the principles home of the project's root,
a level-three heading like a head, and stands on its argument like a head: each design it did not
keep is a `rejected` entry it cites, in the root's `rejected` home, or, where a head of a Component
cites it as its own rival too, in that Component's home, cited by both.

**The test reads the argument, not the reach of the rule.** Any decision constrains some later
work, so a test of reach admits nearly every head under a wide reading and almost none under a
narrow one. A head whose argument says only why this shape was chosen is no principle, however
often its rule applies elsewhere.

**The deletion test.** Delete from the head its comparison with its rivals, its measurements and
any fork's choice. Where what remains, the goal or the named criterion and the constraint drawn
from it, still entails the rule for every future decision on the subject, the decision is a
principle; otherwise it is a head. A fork's choice is never a principle.

**A principle describes no single built shape.** A head of its own states that shape and cites the
principle. Where a principle and the shape that applies it are written as one head, they are split.

**What fails the test, and where it goes instead:**

- a decision on one built shape, whose argument defeats its rivals for that shape: a head;
- a rule that recurs across heads without an argument for its future obligation: those heads stay
  heads; making the rule a principle is a new decision with its own argument, under
  `skill@knowledge-architect-design`, never a reclassification during an audit;
- a purpose of the project, a scope that bounds one or a ranking between two: a goal, under
  `skill@knowledge-architect-goal-setting`;
- a convention kept for consistency alone: no head at all, by the second entry test of
  `skill@knowledge-architect-decision-recording@what-earns-a-head`;
- a list of members, the heads that apply one rule: no principle by itself; the rule it collects
  may be one, where its argument holds.

**Scope.** A principle may constrain one Component. A rule that recurs in the heads of several
Components is a hint that a principle may exist, never a requirement.
The standard is no entry test: it places a decision the entry tests of
`skill@knowledge-architect-decision-recording@what-earns-a-head` already admit, and a decision already built may be a principle.

**The `**Constrains:**` list.** A principle's body carries a line holding `**Constrains:**` alone,
followed by a bullet list: the name, in backticks, of each Component whose design its argument
constrains, or the one item `*`, in backticks, for every Component. `cargo klarch check` reports a
principle with no list, a list with no item, and an item that names no Component.

## A decision approved with no argument `##unargued-approval`

**A decision approved with no argument is argued before it is recorded.** Before a head is written
from a decision that no argument for it, no rival and no cost stand behind, such as a default
approved in a batch, search for the arguments for and against it, its costs and its rivals,
and record what the search finds. When the search leaves the rivals equal, put the fork to the
owner as a tie. The owner's choice is then recorded as the owner's ranking, in the weak form of a
fork's choice, per `skill@knowledge-architect-decision-recording@head-shape`.

## Three homes, split by function `##three-homes`

| what | where | why there |
| --- | --- | --- |
| the current design, and its **standing argument** | the Component's design home | it is rewritten in place, so it cannot go stale |
| a design not kept, and why | the Component's `register@*@rejected`, each entry cited by the heads whose argument covers it | a reader about to propose it must meet it without knowing to look, and a reader of the head meets its citation |
| the **deliberation**: what was weighed, in which order, what evidence was built, who ruled what | the `deliberation.md` of the spec or the milestone while it exists, a slice's until its milestone leaves, then history; the commit message when there was no spec | failing to find it costs a re-derivation, not a wrong decision |

**The standing argument**, and what stays out of the head, are `skill@knowledge-architect-decision-recording@head-shape`.

**The deliberation is not copied into the head**, and, where a plan document carries it, not into
the harvest's commit message either.
A spec or a milestone is deleted when its work lands, and a slice's spec is moved under its
milestone's `harvested/`, which leaves with the milestone, per
`skill@knowledge-architect-plan-execution@plan-document-leaves`;
the commit that deletes or moves it cites it by its kind. A reader who needs the deliberation finds
it there:

```sh
git log --diff-filter=D --name-only -- docs/plans/         # every deleted plan document's files, with their commit
git log -G'<slug>'                                         # every commit whose diff touches the slug
git show <commit>^:<path of the file>                      # a file as it stood before deletion
```

**`-G` matches any commit whose diff touches the slug. `-S` matches only a change in how many times
it occurs, so it misses every revision.**

**The record of the bounded path** goes in the message of the commit that writes the decision's
design entry, or, for a decision that earns none, of the commit that implements it, or, where
neither exists, where `skill@knowledge-architect-review@what-review-leaves` puts a record carried by
a message. It holds:

- every thread with its proposer, its final state and the ground of its closure: its argument, or
  the owner's word recorded by what it brings, per
  `skill@knowledge-architect-decision-recording@head-shape`;
- the arguments on each side, and the owner's rulings, attributed;
- each decision the threads gave, partitioned and recorded in its line, with the mapping of each
  thread to its entries, per `skill@knowledge-architect-decision-recording@head-writing`;
- the rivals that lost, with their reasons;
- every premortem cause with its outcome, and the acceptance criteria;
- the class of `skill@knowledge-architect-design@bounded-work`: for each change a user or a
  dependent can observe, the sentence that admits it, each migration instruction, and each reading
  of a contract or a function stated as the session's own;
- the lines of `generated-lines.md` that the grounding's record search wrote, which the review
  before the merge reads.

## What a head holds and how it is shaped `##head-shape`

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
| an approval of the session's default, threshold or weighing, whatever its words ("approved", "agreed", "all defaults approved", "accepted the cost") | no ground of a head: the session's decision, kept in a plan document's items and the commit message; at a fork, the session's ranking, in the weak form. It is still the owner's word on what the owner was shown, for a text that reserves a question to the owner or protects a ruling of the owner from a later change |
| a reading of a source | the source |
| a choice the argument leaves open, made by the owner against the session's default or with none offered: a pick at a fork, a threshold the owner sets, a local cost the owner accepts | first, ask whether the choice shows a ranking between two purposes that holds across decisions, which is then a goal to draft; otherwise, the weak form: "X over Y: the owner ranked <cost> above <cost>, which no goal ranks" |

A preference about a mechanism, or an intent that is none of those three, is no case of its own:
it is an argument, or a choice at a fork.

**A head whose ground cites the owner's words is read by the same table**: a ground that cites the owner's pick
at a fork is a fork's choice in the weak form, an approval cited as a ground is no ground, a ground
that cites the owner's argument is an argument, recorded on its merits, and an intent that states a
purpose, a scope or a ranking is a goal to draft.

**The weak form.** A fork's choice names the rivals, the costs weighed, and whose ranking it was,
and reopens without the owner on an argument or a fact that ranks the shapes,
since the question is then no longer a fork. An argument or a fact that the fork's record
already holds reopens nothing: this guards a choice from reversals back and forth.

**What the ground means to a later session.** A head that stands on its argument is reversed by a
better argument, which the owner approves where the reversal is a fork, per
`primer@question-authority`. A fork's choice reopens as the weak form says, through
`skill@knowledge-architect-design`, the reopening reported under "Decided". A premise the owner
reported gives way to a measurement, as `primer@owner-word-premise` says, and a goal changes only
through the owner.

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

### What else a head holds, and how it is shaped

**The deliberation is not copied into the head.** Where it is kept, and how a reader finds it,
is `skill@knowledge-architect-decision-recording@three-homes`.

A head is written **as if the design had always been so**. Present tense, no dates, no "formerly", no
account of the change. If you find yourself writing "we used to…", that sentence belongs in the
commit, and so does an opening that motivates a decision by describing the state before it.

Never list what cites a head: `cargo klarch show design@<component>@<slug>` computes it.

A decision that relies on the checker of this workflow states that it relies on the checker
working as intended. It cannot reference the checker's own decisions: a reference resolves only
against the project that holds it.

Give the decision a **slug anchor**: a short hyphenated name in backticks, prefixed with `##`. It
goes at the **end of a level-three heading**, the level the design register declares, so that the
outline reads as decisions under level-two subjects. **Every level-three heading in a design home
is an entry** and carries a slug: one without is a finding, so a heading that is section text sits
at level two or four. Nowhere else: a slug at another heading level, in a table cell, at the head
of a plain line, in the middle of a line or in a file that is not the design home defines nothing.
Outside a fenced block, `cargo klarch check` reports it as a misplaced definition; a reference to it
resolves to nothing.
The slug is an id, unique in the design home.

**A list item is not a definition site either**, so a decision written as one bullet among several
carries no anchor and cannot be cited or found by `git log -G`. This is a constraint on the
document rather than a gap in the checker: **a decision worth a slug is worth its own level-three
heading**. When a section of bulleted arguments produces one, break it out of the list.

The statement comes first and the slug last, with no bold and no em dash between them, so that a
document outline reads as a list of decisions rather than a list of identifiers. The body follows as
ordinary prose.

**A title false of the nearest rival it beat tells the reader most.** A title that the losing
alternative would make true names a subject, not a decision: "The configuration is read once, at
start-up" is false of a configuration read again on every request, and "The configuration is read
with care" is true of nearly any rival. This binds no one: a title true of its rival is vague, and
vagueness alone does not mislead.

**A title states the rule that decided, not the list of what it admits today.** When a decision
admits members (fixes, kinds, verbs, sections, consumers), or picks a mechanism to meet a
requirement, the title states the property that admits a member, in the argument's own terms, and
the body names the members built as what the rule admits today. A count or a list in a title goes
stale at the next member, and every later member then reads as a change of the decision. A set
closed on purpose keeps its list in the title, with the sentence that argues the closure in the
body.

**A title must not mislead.** A title misleads when a session acting on the title alone would do
what the body excludes: add a member the body does not admit, or take a scope its argument does not
argue. A title that leaves something out misleads only where what it leaves out narrows what the
title admits, as an exception or a limit does. A title states the core of the decision, and the
conditions that do not narrow it are in the body.

**A head holds one decision**, by the test of one decision of the partition step. A title joined by
"and" over two decisions shows a bundle. Rewording the title to state both does not make them one. A
member of a set the title's rule admits is no decision, so a member missing from a title is no
finding.

**The head that argues a Component's existence reasons over each default criterion and over the
signals against a split**, for a Component the default criteria of
`skill@knowledge-architect-component-creation@component-criteria` cover, whether it follows each
criterion or departs from it: for a criterion followed, why it pays here; for one departed from, the
argument against it here, or the cost accepted; for the signals of
`skill@knowledge-architect-component-creation@split-signals`, which were weighed against cutting it
out as a Component of its own, or against the split that made it, and why none prevails. A
criterion named with no reason, or a fact stated with no reason it pays, is not reasoned over. A
later session that weighs a split or a merge of the Component then meets the argument it has to
defeat.

**The title and the body state the position the owner was shown**, as the owner saw it, in a plan
document's thread or in the discussion of the bounded path. The position is read by its direction: a
clause that relaxes it, drops part of it or turns it can still meet every title test, and is still
not the position the owner was shown: it goes to the owner, as a change of the decision. A
refinement within its direction, stricter, more detailed or reworded, is the head's to state.

**The slug and the title do not mislead about the decision**: the slug is often the only part a
reader sees, in a citing document or in code, and the title is what a document outline shows. A
slug names the decision and need not carry its exceptions: it misleads only where it names the
rival, or a decision the head does not take. A slug or a title that misleads misinforms every
reader, or undermines the decision it names, so rename it even when that means rewriting every
reference in the project.

**A head or a principle may end with a list of what it stands on**, labelled `**Relies on:**`: the
design heads and principles whose reversal would force it to be argued again. The list is the
entry's last block, a line holding `**Relies on:**` alone and then one bullet per entry, its
reference in backticks and nothing else. Each item is also cited in the body above the label, in the
sentence of the argument that says why the entry stands on it: the reason lives in the argument, and
the list only marks which of the body's citations are premises. Every other citation still claims a
revisit when its entry changes. The list is optional, and no other entry carries one.
`cargo klarch check` reports an item that is not one reference to a design head or a principle, an
item the body does not cite, a list with no item, a list that is not the entry's last block, and a
list on any other entry.

## How a head is written `##head-writing`

**The partition step.** Before a head is written, or judged to hold one decision, each choice of its
decision is given its nearest rival, a rival argued in a discussion where there was one, otherwise
one named then, so that one reading finds every decision the head bundles, not one per review; for a
decision that comes from a design discussion, this runs before the first head of its decisions is
written, and the record of its deliberation states its groups:
the plan document's assembly on the full path, the draft of the commit message on the bounded path. A choice is a sentence that
states what is built or excluded; a sentence that argues for one is no choice. The choices are then
grouped into decisions by the test of one decision. A rule's exception (a case the rule does not
cover), its parameter (a value the rule takes) and its delivery (where the rule is stated or
applied) belong to its head, since none means anything without the rule. Any other choice belongs to
the head when the argument that defeats its nearest rival uses only premises the head's argument
states; a choice whose rival's defeat needs a premise the head's argument does not state is a
decision of its own. Each group is then given its entry verdict, the entry test it passes or "a
comment at its code", by the entry tests of
`skill@knowledge-architect-decision-recording@what-earns-a-head`: a group takes a head of its own
when it passes an entry test, and a comment at its code when it passes none.

**The partition step comes first, at the moment it states**; for a decision that comes from a
design discussion, the writer of the head applies the groups that the record of its deliberation
states. Write one head for
each group the step gives a head.

**A new entry's slug is checked with `cargo klarch id <slug>...` before it is used.** It lists every
entity the project defines under each candidate, and a design or a `rejected` entry of the Component
refuses the slug: an entry moves between the two homes, as a reversal moves a head into the
`rejected` home, per `skill@knowledge-architect-decision-recording@reversal-check`, and `git log -G`
on a slug both hold would mix the history of a design kept with that of one not kept.

**When the decision comes from a thread of a design discussion, its entry takes its slug by the rule
that opens "Give the decision a slug anchor" and the check of a new slug**, and the text that keeps
the deliberation states the mapping from the thread to each entry it gave, in the plan document's
harvest row, or in the commit message on the bounded path: `#<thread> →` followed by each entry's
reference, or by its bare slug in backticks while the tree does not hold the entry yet, as
`primer@where-knowledge-goes` says. `git log --grep` on any of the names then finds a commit
message that states the mapping, and `git log -G` a plan document's diff that does.

**Each head is written to the rules on what a head stands on and on what else a head holds and how
it is shaped.**

The writer of a split applies each group's entry verdict, and does the partition step again for
every head the split leaves, the original head included, before the repair goes back to review.

**A head that a change touches is brought to the rules on design heads**, its title to the rule it
argues, each decision it bundles to a head of its own, its ground to its argument, in one of three
cases:

- **In work a plan document plans**, a head its work or its harvest will touch without reversing or
  rewriting its decision is listed in the plan and brought to the rules before the change that
  touches it, a head the harvest writes into by a step before the harvest, as the section
  `skill@knowledge-architect-planning@cutting-steps-and-slices` of the planning skill says.
- **A head that list missed** owes what the third case says, in the change that touches it, a
  step's or the harvest's, and is named in that change's commit message as missed by the list.
- **In every change no plan document plans**, the bounded path of `skill@knowledge-architect-design`
  included, a head the change touches owes only the statements the change writes, moves or makes
  false. Each **older debt** of the head, a defect the change neither wrote, moved nor made false,
  is opened, by whoever meets it, in the change that meets it as an **older-debt issue** under
  `skill@knowledge-architect-issue-tracking`: of kind `deferred`, naming the head and the defect,
  its trigger the next pass of the design-record axis of
  `skill@knowledge-architect-project-audit`, which acts on it. Whoever meets the head finds its
  older debts, the session or a reviewer; no auditor is dispatched for them.

Re-pointing a reference in a head, to a renamed entry or a migrated form, does not touch it; adding
or removing one does, and that touch owes what the case it falls in owes. Adding a
`**Relies on:**` list of references the head's body already cites does not touch it either, since
the list changes no decision and no argument. Where bringing it to the rule would relax or turn a ranking or a report the head
attributes to the owner, as a title moved from the members the owner named to a rule that admits others, the change goes to the owner as one proposal,
as a new member does.

**The record of the decisions.** Outside a plan document's decided design and a bounded path's
commit message, a decision with a head takes no line in the commit that writes it: the head holds
its nearest rival and the fact that defeated it. Those two records keep their line per decision, its
choices, its nearest rival and the fact that defeated it, and owe no other. A decision with no head
keeps its line in the commit that implements it. The mapping of a thread to its entries is
kept, as the rule on the slug of a thread's decision says.

**The final check.** Before the commit that writes a head, run every binding rule on what a head
stands on and on what else a head holds and how it is shaped on each head as committed; the advice
on a title false of the nearest rival it beat binds no one, and is not run. Then check each factual
claim of the commit's message against the tree the commit holds, as `primer@verify-before-relying`
says.

## The current design `##current-design`

In the Component's design home, `register@*@design`: one file, or a directory once the file is too
long for a session to read whole in one pass. The directory shape changes no cluster of the record
search, which a split of subjects below changes. In the directory shape the decision goes in the
subdocument owning its subject, never in the directory's `README.md`, which is the head and the
index. A new subdocument is linked from that index, `[title](file.md)`, the target relative to the
README, conventionally one bullet per subdocument.

A level-two subject of a design home holds the heads a piece of work reads together: one part of the
Component, such as a command, a register or an activity. The record search reads the heads it
selects of each subject together, with the `rejected` entries they cite and the issues and tripwires
that cite them, each of the same Component or declared location, as one cluster that one agent reads
whole; a search whose seeds reach a whole subject reads it whole. A subject is split into subjects
read apart when:

- `cargo klarch worklist --out <dir>` names its cluster in a notice, as the subject's own entries,
  counted whole whatever the search selects of them, exceed the bound the work leaves of the words
  one agent is given; or
- its heads answer questions about parts of the Component that change apart.

A split moves headings and decides nothing. One that the planning of a piece of work finds is a step
before the harvest that writes into the subject, as
`skill@knowledge-architect-planning@cutting-steps-and-slices` says; one met otherwise, outside planning
or while the work is built, is a fix in a commit of its own, as `primer@met-outside-the-task` says. To see the notices, run `cargo klarch worklist --out <dir>` with
`<dir>` a new directory of your scratch space outside the project and `--seed` one head of each
subject to judge, since the command weighs a subject's notice only where its selection holds one of
the subject's heads.

**What a head holds and how it is shaped is `skill@knowledge-architect-decision-recording@head-shape`.** The template:

```markdown
### <The decision, stated as a sentence> `##<slug>`

<The shape, present tense. Then the standing argument, per `skill@knowledge-architect-decision-recording@head-shape`.>

<Optionally, where the head stands on other heads or principles, its `**Relies on:**` list, per `skill@knowledge-architect-decision-recording@head-shape`.>
```

The slug is an identifier. Code comments, tripwires, other documents and `git log -G` all cite it,
so **renaming one means rewriting every reference in the same change.** Grep before you rename.

## Rejected designs `##losing-alternatives`

In the Component's `register@*@rejected`: a heading register, one level-three heading per entry,
cited `rejected@<anchor>@<id>`.

**Most designs not kept earn no entry.** An entry is read by someone reasoning from first
principles who was not there, and it is reached by grep from anywhere in the tree, so it is a
description of a rejected design that must never be read as the current one.

**Which threads of a discussion are candidates.** A thread's final state does not decide it. The
question is whether **a shape lost to an argument**.

| the thread | what happens to it |
| --- | --- |
| ruled-out | judged by the tests below |
| withdrawn with a defeating reason | the same as a `ruled-out` thread: its own proposer gave it up on an argument |
| withdrawn with no defeating reason | the deliberation only. It carries no argument a later reader could test. |
| superseded, when the absorbing thread carries its shape whole | the deliberation only |
| superseded, when a distinct shape lost | judged by the tests below, as a ruled-out thread |
| a shape rejected with nothing built in its place | judged by the tests below; the decision not to build it is a head of absence, "we do not do X", which entry test 2 of `skill@knowledge-architect-decision-recording@what-earns-a-head` admits where no instruction states it, and which cites the entry; where one instruction forbids it, the line beside that instruction names the design and its reason instead |
| a shape that lost while the question it answers stays open | the deliberation only, and the question is an issue under `skill@knowledge-architect-issue-tracking` |

**A design earns an entry only if at least one of these holds:**

1. its reason rests on a reading of an external specification the project implements;
2. it was refuted by **evidence that cost work to obtain**, as the entry tests above define it, such
   as a measurement, a prototype, a survey of other projects or a failure observed in real use;
3. there is still some doubt that the design kept will achieve every goal of the project.

Test 2 is the load-bearing one. Proposing something again costs one discussion round, and that is
healthy. What decides an entry by test 2 is whether the refutation can be derived again inside that
round; tests 1 and 3 stand alone.
Reasoning derives again for free, so a design refuted by an argument any competent reader
reconstructs needs no entry, whatever interface, contract or function it would change: the head
that kept the other shape states the argument, and a feature not provided has its head of absence.
Evidence does not, so a design refuted by evidence earns its entry, even where that head cites the
evidence, since the entry is where a reader about to propose the design meets it.

Test 3 gives future design sessions the designs that were not kept, so they can start from
somewhere when the one kept proves insufficient.

A design meeting none of those stays in the deliberation, where
`skill@knowledge-architect-decision-recording@three-homes` keeps it, and nowhere else.

**Write the entry so that it cannot be read as the current design.** Name the design and the reason
it was not kept. Do not describe how it would work: an entry detailed enough to build from is the
one a grep turns into a specification.

One entry per design, keyed by **the design**, not by date. Flat, unordered, and **edited in
place**.

```markdown
### <The design not kept, named in a few words> `##<slug>`

`live`. <The reason it was not kept, checkable without leaving the entry.>
```

Each entry carries: what the design was, a **validity marker** opening its body, and the reason.
It names no winner as such, and its reason may name a head where the reason needs one: **each
design head whose argument covers the design cites the entry**, inside the sentence where
its argument meets that design, or in a closing sentence of its body. Writing the entry and its
citation is one act: `cargo klarch check` reports an entry that no design head and no principle
cites.

- `live`: the reason still holds.
- `void`: the reason no longer holds. **Mark it; never delete it.** The design may still be wrong,
  but _this_ argument no longer supports that: proposing the design again needs no new argument
  against this reason, and the marker keeps a later session from ruling the design out again on
  the dead argument.

**A reason defeated in part**, as when a design the entry never weighed solves the problem its
reason called unsolved, is narrowed to what still holds, and the entry stays `live` for its own
design, since `void` would say its reason no longer holds while the design is still not wanted; the
head of that other design cites it, where its argument meets the entry's design.

**`live` records that the reason held against the arguments seen, not that the question is shut.**
A new argument or new evidence reopens any entry here at any time, and that is an ordinary move
rather than a transgression.
What counts as new is the record test of `skill@knowledge-architect-design@threads-and-states`.

**Every entry states a reason a reader can check without leaving the entry, or points at where the
reason is.** _"Refuted by measurement"_ satisfies neither: it asserts that a checkable reason exists
somewhere and does not say where.

**A rejected design that is reopened, chosen and implemented moves out of the home.** The home
must not describe as rejected a design the project now has.

**An entry also leaves when it fails every recording test**, removed by the session, which lists
each removal in its "Decided" section. The owner rules the removal of an entry that carries a
ranking or a report its text attributes to the owner, and of one where the only question is whether
the doubt of test 3 still holds. A removal loses no text: the entry stays in the history, where
`git log -G'<slug>'` finds it. **It also leaves when no design head or principle cites it any
longer and no head of absence is written for it**,
as when the heads that cited it leave the design home for a line beside the instruction they state,
or when what it lost to is an instruction that no head states: the line beside that instruction then
names the design and the reason it was not kept, so a session that reopens the instruction still
meets it.

## Recording a premortem's tripwires `##ruled-tripwires`


A premortem names causes. **At the end of the work that implements the
decision**, the session judges each surviving cause by the standard below, on the wording the cause
has then: on the full path of `skill@knowledge-architect-design`, at the harvest; on its bounded
path, in the commit that records the decision. A parked thread's tripwire is judged the same way, and so is a tripwire anything else names, such
as a recurring acceptance criterion, written in the change that records its decision or in a later
one.
**It writes each cause that passes with the decision it guards**, in the tripwires home of the
Component that owns that decision, so the decision's head exists before the tripwire that names it,
and **lists every cause with its outcome**, a dropped one with the condition it fails, in its turn's
"Decided" section and in the record of the work: the harvest's commit message, or the bounded
path's commit message. No cause is put to the owner, who reads the work and contests any outcome with a
goal, a fact or an argument.

**A recorded tripwire's wording, scope and removal are the session's**, judged by the standard
below and listed under "Decided": it is reworded while it watches the same cause, and removed when a
condition excludes it, the commit naming the condition. A removal on the doubt's weight alone is the
owner's, since it rests on the owner's own weighing of what the owner would see. A parked thread
whose question the owner deferred records no decision: its cause is the trigger of a `deferred`
issue instead. The entry's lifecycle is `skill@knowledge-architect-issue-tracking`.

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

## Before you finish `##before-you-finish`

```sh
cargo klarch check
```

Every reference you wrote must resolve.

Then run the final check of `skill@knowledge-architect-decision-recording@head-writing` on each head you wrote.

Then, for each attribution of the owner the change writes, in a head or in any other record, read the owner's words beside it, from
the plan document's committed transcript or the session's, and check that it keeps their scope and every hedge, as
`skill@knowledge-architect-decision-recording@head-shape` asks.

Then apply the tests of `skill@knowledge-architect-decision-recording@what-earns-a-head` again to each decision of the change, and to each
head it writes or extends, now that every text of it is written: a site the change itself wrote counts, a skill of the project's own or a head whose
`**Relies on:**` list names the decision included. A decision judged while its texts were still being written misses the second site the
same change adds.

Then, for each head the change edits, whatever the edit, run `cargo klarch show` on it and read
every text that cites it, and re-read the head's whole body, its argument included, against the
change; repair in the change each text it leaves false. A reference is a claim that its text is
revisited when the entry changes, and an edit that keeps the slug dangles no reference, so no check
reports a citing text it made false.

Then re-read what you wrote against the head you replaced: **rewriting argued text is where
fidelity gets lost.** If you cannot restate a rejected design as strongly as it was written, you
have not understood it well enough to move it.
