%% The split of the rules on heads by act: `design@agent-skills@one-home-for-head-rules`.
Most implementation choices earn no head. A unit of work produces dozens of them, and a design home that
records dozens per unit of work stops being readable and stops being ranked.

**A decision earns an entry in a design home only if at least one of these holds:**

%% Test 1 reads the consumer interface, `design@agent-skills@entry-test-1-reads-the-consumer-interface`,
%% which `design@agent-skills@consumer-interface-argued-from-goals` argues from the goals.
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
%% In this repository, the place beside an instruction of the installed text is a `%%` line:
%% `design@agent-skills@shipped-text-line-comments`.
3. **its argument turns on the behaviour of something outside the project**: an external
   specification the project implements (a standard, a protocol, a rule set), or an external tool's
   behaviour, read in its documentation or measured.

%% The owner's intent lands in a goal where it is one of the three kinds, and never in a head as
%% intent alone: `design@agent-skills@owner-intent-earns-no-head`.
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
