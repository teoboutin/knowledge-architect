%% The split of the rules on heads by act: `design@agent-skills@one-home-for-head-rules`.
Most implementation choices earn no head. A unit of work produces dozens of them, and a design home that
records dozens per unit of work stops being readable and stops being ranked.

**A decision earns an entry in a design home only if at least one of these holds:**

%% Test 1 reads what a reversal does, not what the project exposes:
%% `design@agent-skills@entry-test-1-reads-function-and-contract`.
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
%% In this repository, the place beside an instruction of the installed text is a `%%` line:
%% `design@agent-skills@shipped-text-line-comments`. A fragment is one site, its file, whatever the
%% number of its hosts: `design@agent-skills@entry-test-2-counts-each-instruction-text-as-a-site`.
%% Test 3 counts a tool's behaviour measured as well as documented: either way the fact lies outside
%% the project, where a session assumes it rather than derives it, however cheaply it reads or
%% measures it; the nearest rival, a documented-only test 3, fails where the documentation is silent.
3. **its argument turns on the behaviour of something outside the project**: an external
   specification the project implements (a standard, a protocol, a rule set), or an external tool's
   behaviour, read in its documentation or measured; or
%% Test 4 reads what the argument rests on, never how the head is written; the definition of the
%% cost serves the recording tests of a `rejected` entry too:
%% `design@agent-skills@entry-test-4-admits-evidence-that-cost-work`.
4. **its nearest rival was refuted by evidence that cost work to obtain**, such as a measurement,
   a prototype, a survey of other projects or a failure observed in real use. Evidence costs work to
   obtain when a session cannot obtain it again from the present tree by one command: a count or a
   search over the tree is no such evidence; a measurement over runs or over a corpus the tree does
   not hold, a prototype built for it, a survey, or a failure seen in real use is. The evidence that
   an instruction is needed at all, which every instruction about how an agent behaves carries,
   earns no head by itself, and neither does a rewording of an instruction, whatever its evidence.

%% A session removes what fails every test:
%% `design@agent-skills@session-removes-an-entry-that-fails-its-tests`.
**A head that passes none of these leaves its home**: its reason moves to a comment at the code or
beside the instruction it explains, and the removal is listed in the turn's "Decided" section. The
owner rules the removal of a head that carries a ranking or a report it attributes to the owner. A
removal loses no text: the entry stays in the history, where `git log -G'<slug>'` finds it.

%% The owner's intent lands in a goal where it is one of the three kinds, and never in a head as
%% intent alone: `design@agent-skills@owner-intent-earns-no-head`.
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

%% The purpose of the project is its goals home's, per the knowledge table of the primer; the
%% former sentence, "What the project is for … belongs here", sent the owner's statement of a goal
%% into a head in the session that built `klarch init`.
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
