# Agent skills design: Intent and the owner's ground

## Intent and the owner's ground

### Every item the owner rules on by name and that carries no slug gets a label, of a prefix of its own kind where the label reaches a committed document and of the common `Q` where it does not `##ruled-items-labelled`

Every item the owner is asked to rule on by name, and which carries no slug when it is put to the
owner, gets a label: a prefix of capital letters naming its kind, and a number. Numbers run from 1
within each prefix, in order of appearance, and are never reused within the record the label
reaches: the committed document, a milestone's documents counting as one; a
file; or the commit messages of one branch, counting as one. A label that reaches none is numbered
within the message that puts it to the owner. An item that gains a
slug later keeps its label beside it. A label that reaches a committed document, even one that
leaves later, such as a plan document, takes a prefix of its own kind, distinct across the
installed workflow. A label used only in the conversation reuses the common prefix `Q`. A label
numbers what was put to the owner; it never names what decided, and an answer keeps the authority
that answered it, per `design@agent-skills@answer-keeps-its-authority`. Every distinct prefix is
listed here, and an edit that adds one checks it against the list:

| prefix | items | the committed document it reaches |
| --- | --- | --- |
| `D` | a plan document's defaults awaiting the owner | its "Defaults awaiting the owner", and, once ruled, the item of the thread it bears on in its `deliberation.md` |
| `W` | the findings on the installed workflow: a retrospective's, and a project audit's sent upstream | the workflow's file of the retrospective, whose shape an audit's upstream file takes |
| `C`, `P` | a retrospective's other findings | the retrospective's files |
| `F` | a project audit's findings put to the owner | the audit report file of the pass |
| `G` | the questions of a goal-setting batch or of a review of the whole goal set put to the owner | the record of the batch under docs/goal-reviews/ |
| `Q` | every label that stays in the conversation | none |

The owner reported, of a premortem message that mixed causes, tripwires and findings, finding it
often quite hard to rule on tripwires, from never being certain how many there are and what each is
about. A ruling given in words then matches items by guess. A label for everything the owner rules
on by name, over a label for some kinds of item alone, which no goal ranks: the owner's ranking. A
label that reaches no document reuses `Q`, since searching for unique letters would in the end need
more letters than exist. The structure passes `design@agent-skills@capabilities-not-structure`,
since the owner reported the lack and the label's scope follows the record that carries it. The
numbering is stated once, in `primer@labelled-items`, since labels are given in sessions of every
activity and a range stated per skill drifted: three skills gave `T`, `AC` and `F` three different
ranges. Each installed skill that asks for such rulings restates its own prefix where it asks. A
project audit's findings sent upstream reuse `W`: its upstream file takes the shape of the
retrospective's workflow file and reaches the same receiver, which cites each finding by its id and
its file's stem, so one prefix names one kind of finding in one kind of file. An `F` item is
numbered within the audit report file of its pass, which holds the item and the owner's ruling on
it, per `design@agent-skills@committed-audit-report`.

### A design home holds built intent, and a plan document holds unbuilt intent, except on the bounded path, which builds it in the change that decided it `##design-home-is-built-intent`

A design home holds the design as built and its reasons, and the code is checked against it. A plan
document holds decided design that is not built yet, and each decision moves into the design home at
the landing of the work that builds it, not when the spec is written. While the work is open, the
spec or the milestone document, on the main branch or on the work's, is the only place the
decision exists. The bounded path is the exception: it builds the decision in the change that
decided it, right after convergence, and records it in that change's commit message, per
`design@agent-skills@bounded-path-records-in-the-commit-message`, so no decided design waits for
its work across a branch. A decision that no work implements, such as a policy, and that is not part of
any spec, counts as built intent, since nothing waits to be built, and is recorded when it is made.
A slice's spec kept under its milestone's `harvested/` holds design that is built, and is no design
home: it is frozen and out of the walk, per `design@model@a-harvested-slice-is-frozen`, its decisions
are in the design homes since its harvest, and a design home wins over it where they disagree.
The principles home of the project's root, `register@principle`, is a design home for every rule
that names one: it holds the principles as built and their reasons, per
`design@model@design-principles`.
The rival, a design home holding intent built or not, needs a marker on every entry to tell the two apart, and checking the code against an unbuilt entry reports
a defect in code nobody has written. Unbuilt intent has a checked home because plan documents are a
structure the checker reads, per `design@model@plan-register`. This serves
`goal@documentation-stays-consistent`: reviews and audits judge whether the code departs from what
the documents state, which a design home lets them judge only where every entry it holds is built.

**Relies on:**

- `design@model@plan-register`

### A head prevails over diverging code until the divergence closes, never by following the code `##head-prevails-over-diverging-code`

A head can be wrong, and while it
diverges from the code it still prevails: the divergence closes when the code meets the head or when
the head is reversed, never by following the code, and work that goes on meanwhile builds on the
head. Without that, a session that must keep working would build on whichever
side it met first, and a divergence would close silently in the code's favour, against
`goal@agents-work-without-drift`.

### A divergence between a head and the code goes to the owner only where reversing the head is a fork `##divergence-routed-by-its-authority`

`primer@intent-and-claims` routes a divergence by the authority that settles it, per
`design@agent-skills@questions-go-to-their-authority`. Where the head stands, its argument
undefeated, the code is the defect: the session fixes it or opens an issue, and the work builds on
the head. Where the session finds the head's argument defeated, the head's reversal goes to the
design skill, and to the owner where it is a fork; the part of the task that rests on the point
waits for that answer. A head that records a fork's choice reopens as
`design@agent-skills@fork-choice-in-weak-form` says.

It serves `goal@the-owner-decides`, which gives the session what the argument
from the record settles. The nearest rival, every divergence holding its part of the task until the
owner's word, sends the owner a question the record answers wherever the head stands, since a design
home is built intent the code is checked against.

**Relies on:**

- `design@agent-skills@questions-go-to-their-authority`

### A reason recorded at the code binds as intent at its scale, below the design home `##local-intent-binds`

`primer@intent-and-claims` has two classes, and `primer@verify-before-relying` a third. A
design home is authority. A reason recorded
at the code, an inline comment saying why the code is shaped so or the message of the commit that
argued it, is intent at the scale of that code: it binds as a presumption, a change that defeats it
argues against that reason in its own message, and where it conflicts with a design home, the design
home prevails, as in any divergence, per `design@agent-skills@head-prevails-over-diverging-code`. Between
a comment and a commit message, the comment is the current statement. A claim about the code as it
stands goes stale and is verified. Before code is removed or reshaped as unneeded, its comment and
the message of the commit that introduced it are read: absence from the design home is not evidence
that code is superfluous. The decision-record reviewer reports a diff that defeats such a reason
without arguing against it.

Since the workflow instructs that the code follows the design, code whose reason no design record
argues could be judged superfluous and deleted by an agent without the owner. Fewer heads, per `design@agent-skills@a-head-is-owed-by-an-entry-test`, leaves more intent in comments, and in
commit messages for a reason that fails the record gate of `design@agent-skills@record-gate`.
Without a class of its own, an inline comment reads as a claim about the code, to verify and
discard; and `skill@knowledge-architect-design@incumbent-evaluation`'s rule on an implementation coincidence applies only while an incumbent
design is evaluated. A comment is part of the code, so the head prevails over it. The order serves
`goal@agents-work-without-drift`. In a project whose comments the checker does
not read, a reference in a comment is not checked, which weakens this record there:
`issue@model@references-are-read-in-markdown-and-rust-only`.

**Relies on:**

- `design@agent-skills@head-prevails-over-diverging-code`
- `design@agent-skills@a-head-is-owed-by-an-entry-test`

### A design head carries the standing argument, and history carries the deliberation `##standing-argument-in-head`

A design head carries the decision and its standing argument: every premise whose failure would
reopen it, which is, where it derives a constraint from a goal, that goal, as a reference with
that constraint stated in one sentence beside it, a decision of another Component it depends on,
as a reference,
the measurement it rests on, with the command that takes it again, and
the fact that defeated its nearest rival. The deliberation, which is what was weighed, in which
order, what evidence was built and who ruled what, stays in the `deliberation.md` of the plan
document while it exists, a slice's until its milestone leaves, and in history after that. What the owner brought lands in the head by its kind, per
`design@agent-skills@heads-stand-on-argument`. A decision taken with no spec carries its deliberation in its commit
message.

`goal@design-is-recorded-with-its-arguments` requires that a later session can
tell what a change costs without deriving the argument again, so the premises a reversal must
defeat are in the head. The deliberation is not, because every session reads the design homes
before it changes code, and a head that carried its whole deliberation would make that read cost
the length of every discussion ever held. History serves the reader who needs it, because a spec
or a milestone leaves when its work lands, per
`design@agent-skills@spec-or-milestone-leaves-at-landing`: a deleted plan document is listed by
`git log --diff-filter=D` on the plans directory, and its last state is one `git show` away; a
landed slice's spec stays under its milestone's `harvested/` until then, per
`design@agent-skills@harvested-slice-kept`.

The constraint is stated beside the reference to the goal because a goal states a direction and
leaves a question of when, how much or by what means to design, per
`design@agent-skills@goal-one-meaning-any-breadth`, so the reading a head takes of it is a premise
of the head, which a reversal must defeat. Two recorded cases are of a reading held in a head and
not found from the goal: `issue@model@a-reference-to-an-anchor-s-own-directory-breaks-when-the-anchor-moves`
and `design@transcript@transcript-labels-in-code`. The rival, a register of goal interpretations,
records an interpretation apart from a decision, where it is argued against no rival. No review
compares the constraints that several heads state from one goal:
`issue@agent-skills@no-review-compares-the-readings-heads-take-of-one-goal`.

That agents take the route through history is measured, not assumed: a scan of a project's session logs for
a `git show` or `git log` command naming a deleted plan document re-takes it, and a scan that finds
none in a project whose specs are deleted reopens this decision. The cost is accepted: a reader
without a clone of the repository cannot reach a deliberation.

**Relies on:**

- `design@agent-skills@spec-or-milestone-leaves-at-landing`
- `design@agent-skills@goal-one-meaning-any-breadth`

### A design head stands on its argument, and what the owner brings lands by its kind `##heads-stand-on-argument`

A head records a decision that was proposed, argued over its costs and rivals and approved, on that
argument, with its costs and rivals in its body or in the `rejected` entries it cites. What the
owner brings lands by its kind, as the head-ground fragment's table states:

- a fact only the owner holds, a doubt included, and a judgement of what is plausible or of
  expected use, are a premise, attributed as the owner's report and open to challenge;
- an intent that states a purpose of the project, a scope that bounds one or a ranking between
  two, per `design@agent-skills@a-goal-is-a-purpose-the-project-exists-for`, and that no goal and no
  recorded decision already serves against every rival it is cited to defeat, is a goal, drafted under `skill@knowledge-architect-goal-setting`, which the head
  cites;
- an argument, one that weighs a cost included, is argued and recorded on its merits;
- an approval of the session's default, threshold or weighing is no ground, and leaves no mark in
  the head;
- a reading of a source is the source;
- a choice the argument leaves open is first asked whether it shows a ranking between two purposes
  that holds across decisions, which is then a goal to draft, and is otherwise a fork's choice,
  recorded per `design@agent-skills@fork-choice-names-whose-ranking-it-was`. That first question over a pick at
  a fork always recorded in the weak form, which no goal ranks: the session's ranking. The first
  question keeps a route to a ranking, and no goal is proposed to settle one fork, per
  `design@agent-skills@a-goal-is-a-purpose-the-project-exists-for`.

A preference about a mechanism, or an intent that is none of the three kinds, is no case of its
own: it is an argument, or a choice at a fork. A head whose ground cites the owner's words is read
by the same table: a ground that cites the owner's argument is an argument, recorded on its merits.
A head names no one as the source of an argument or of an approval, and attributes only what a
session could not derive from inside the project, per
`design@agent-skills@only-underivable-premise-attributed`.

An intent that is a goal and an argument are told apart by two things a session can establish: the
statement's kind, a purpose of the project, a scope that bounds one or a ranking between two, or a
reason for one shape over its rival, and whether a goal or a recorded decision already serves it
against each rival it is cited to defeat. Both
follow from the decision and the record, per `design@agent-skills@questions-go-to-their-authority`.
The rival, putting each doubtful reading to the owner, costs one question per reading that the
record answers. The intent row drafts no goal for an outcome a recorded decision already serves
against every rival it is cited to defeat, against the rival that such an outcome is then left with
no goal, since goals bind strongly: what a goal states is never questioned and so never improves,
where a reversal can improve a head, so goals are kept few, above all for what can rest on argument.

A head stands on the arguments discussed, not on the ground that the owner ruled: the owner reported
that what a head stands on matters a lot to agents that weigh any change or addition to the
design. Going through challenge and discussion makes the decision likely to have been selected from
argument, so nothing or nearly nothing in a head stands on the owner's word, and what does is a
premise a session could not derive or a wider intent, which probably belongs in a goal. It serves `goal@the-owner-decides`,
under which the owner decides only what the argument leaves open, so a decision the owner approved
stands on its argument.

The nearest rival, the owner's words as a ground wherever the decision came from the owner, admits
an approval of a default put at a fork as the owner's choice, which
`design@agent-skills@fork-choice-names-whose-ranking-it-was` records as the session's ranking on the owner's report. Its
wider form, citing every ruling of the owner, is `rejected@agent-skills@head-cites-every-owner-ruling`,
which an audit measured.

**Relies on:**

- `design@agent-skills@a-goal-is-a-purpose-the-project-exists-for`
- `design@agent-skills@fork-choice-names-whose-ranking-it-was`
- `design@agent-skills@questions-go-to-their-authority`

### A choice at a fork is recorded in a weak form, which names the rivals and the costs weighed and reopens without the owner on an argument or a fact the fork's record does not hold `##fork-choice-in-weak-form`

A fork's choice names the rivals and the costs that were weighed. It reopens without the owner on an argument or a fact that ranks the shapes, since the
question is then no fork, through the design skill and reported under "Decided"; an argument or a
fact the fork's record already holds reopens nothing. A goal changes only through the owner. The
rivals and the costs are named because the reopening test reads them: a record that names no costs
leaves that test nothing to read.

The weak form rests on the argument that an intent about a mechanism is always settled by an argument
or is a fork, whose free choice is stated with no strong ruling, so that a new argument found later
can reopen it freely. The guard against reversals back and forth is the design skill's test of a
material finding, applied to a fork's choice: two sessions could otherwise flip a choice on
arguments of equal weight, each costing a rebuild. It serves `goal@the-owner-decides`, under which
the owner rules only on what the argument leaves open.

The nearest rival, a fork's choice reversed by the owner alone, protects a weighing the owner made
and did not state; a weighing the owner states is an argument or a goal, which the record keeps.
The design this decision did not keep: `rejected@agent-skills@fork-choice-reversed-only-by-the-owner`.

### A fork's choice names whose ranking it was, the owner's where the owner picked and the session's where the owner approved its default `##fork-choice-names-whose-ranking-it-was`

A fork's choice, recorded in the weak form of `design@agent-skills@fork-choice-in-weak-form`, names
whose ranking it was: "X over Y:
the owner ranked <cost> above <cost>, which no goal ranks", or "the session ranked". The ranking is
the owner's where the owner picked, against the session's default or with none offered, and the
session's where the owner approved the session's default. Where the record of the fork names no
costs, a conversion of an older attribution writes "X over Y, which no goal ranks: the owner's
ranking", or "the session's", after reading the head's history and the plan document that carried
the fork, never costs it has to invent.

An approval at a fork leaves the ranking the session's, on the owner's report that an approval of a
default is given without analysing the proposal deeply. The ranking keeps its source because two
later moves depend on it: a new member is routed by whose choice the fork was, per
`design@agent-skills@extension-follows-the-ground`, and a defeated premise by its source, per
`primer@owner-word-premise`, an owner's ranking whose premise proves false going back to the owner
as `goal@the-owner-decides` asks.

The nearest rival, an approval at a fork recorded as the owner's choice, attributes to the owner a
weighing the owner did not make. A choice stated with no source, "X over Y: <cost> weighed against
<cost>", leaves a later session finding who chose only in the commits and the plan documents, which
is `rejected@agent-skills@member-routed-by-approval-scope`.

**Relies on:**

- `design@agent-skills@fork-choice-in-weak-form`
- `design@agent-skills@extension-follows-the-ground`

### A head, a rejected entry, a tripwire and an issue entry name no one as the source of an argument or of an approval, and attribute only what a session could not derive, to where it first came from `##only-underivable-premise-attributed`

`skill@knowledge-architect-decision-recording@head-shape` states it: a design head, a `rejected` entry, a tripwire and an issue entry
name no one as the source of an argument or of an approval, and attribute, to the owner or to the
session, only what a session could not derive from inside the project, from its goals, its record,
its code, its measurements and the sources it follows, by where it first came from and not by who
approved it: a fact, or a judgement of what is plausible or of expected use; the ranking of a cost
no goal ranks, which a fork's choice is, per `design@agent-skills@fork-choice-names-whose-ranking-it-was`; a
choice among the readings a source permits, per `design@agent-skills@answer-keeps-its-authority`;
and an act a goal reserves to the owner. A plan document's items and a commit message attribute the
owner's rulings and arguments.

It serves `goal@design-is-recorded-with-its-arguments`, whose text asks a recorded decision for
its intent, its argument and the alternatives that lost, and names no provenance: an argument is
recorded on its merits, whoever made it. Provenance is kept where a later move depends on it. A
defeated premise is routed by its source, per `primer@owner-word-premise`: the owner's gives way to
its source and the owner is told, a ranking of intent defeated is a contradiction put to the owner,
and the session's is corrected and listed under "Decided". A new member is routed by whose choice
the fork was, per `design@agent-skills@extension-follows-the-ground`. An approval changes no later
move, since the weak form reopens alike whoever chose, so the approval is kept in a plan document's
items and the commit message, where the transcript reviewer matches it against the transcript. The
rival, the approval kept in heads, records what no later move reads.

**Relies on:**

- `design@agent-skills@extension-follows-the-ground`

### The owner's words verbatim stay only in a record that leaves once its work is done, and every other record attributes the owner without quoting `##attribution-replaces-quotation`

`skill@knowledge-architect-decision-recording@head-shape` states it: a design head, a `rejected` entry, a tripwire, an issue entry, a
plan document's items and a commit message attribute what
`design@agent-skills@only-underivable-premise-attributed` says they attribute, and none of them
quotes the owner, but an issue entry on the owner's request. The verbatim words of a design
discussion, up to the owner's word on its last convergence checkpoint, stay in the plan document's
committed transcript of it, per `design@agent-skills@committed-transcript` and
`design@agent-skills@transcript-ends-at-the-last-checkpoint`; a ruling given after that checkpoint,
at a plan review or at the review before the merge, is attributed only. The owner's words verbatim
also stay in a committed file that leaves once its outcomes are carried out, per
`design@agent-skills@committed-audit-report`, and in an issue entry where the owner asks it to keep
them, per `design@agent-skills@owner-words-kept-in-an-issue-on-request`. A discussion on the bounded
path commits no transcript, per `design@agent-skills@transcript-of-a-design-discussion-alone`, so
its commit message's attributions are the owner's only record of it. An attribution keeps the scope
and the hedges of the owner's words, and is checked against the question it answered, per
`design@agent-skills@attribution-keeps-the-hedges-and-is-checked`. A quotation already in a head is
converted when a plan document lists the head as one its work touches, or where any other change
writes that statement, per `design@agent-skills@existing-heads-on-touch`; the reference a rename
sets beside a quotation does not count, per `design@agent-skills@a-past-sentence-is-rewritten`.

It serves `goal@design-is-recorded-with-its-arguments`, whose text asks a recorded decision for its
intent, its argument and the alternatives that lost, which an attribution keeps. The owner reported
judging verbatim quotations of little value most of the time, as long as the attribution is correct,
and, as a hedged view, out of place in design heads. A verbatim quotation also costs the checker's
syntax: two sessions bent one to get it past the checker, one by writing spans of reference kinds
still to come as placeholders, in the agent-configuration-entities milestone, and one by writing the
owner's words naming a skill's reference form bare, in the session that wrote the spec of the path
quick fixes, which `principle@plain-text-is-no-repair` does not admit. The nearest rival, keeping
the quotation in a head whose ground is the owner's words, keeps that cost where the ground is most
read. Its cost is that an attribution can lose a scope or a hedge the words showed, which
`design@agent-skills@attribution-keeps-the-hedges-and-is-checked` meets. In a plan document's items,
the rival kept the verbatim words where the items are read, and lost on the owner's report and on
the slips the intake counted where the two regimes met:
`rejected@agent-skills@owner-words-verbatim-in-plan-items`.

The design this decision did not keep: `rejected@agent-skills@owner-words-quoted-in-head`.


**Relies on:**

- `design@agent-skills@committed-transcript`
- `principle@plain-text-is-no-repair`
- `design@agent-skills@attribution-keeps-the-hedges-and-is-checked`

### An attribution of the owner keeps the scope and the hedges of the owner's words, checked against the question they answered as a quotation is `##attribution-keeps-the-hedges-and-is-checked`

An attribution of the owner, in each record that attributes rather than quotes, per
`design@agent-skills@attribution-replaces-quotation`, keeps the scope and the hedges of the owner's
words: a hedge dropped records a firmer ruling than the owner gave, which the reading of a ruling by
its direction, `design@agent-skills@ruling-read-by-its-direction`, does not excuse. It is checked
against the question it answered, as a quotation is: by its writer, with the owner's words beside
it, at the close of the decision-recording skill,
`skill@knowledge-architect-decision-recording@before-you-finish`, and by the transcript reviewer,
the decision-record reviewer and the auditors' verifiers, the transcript reviewer reading the words
against the record.

The nearest rival holds an attribution to the direction of the ruling alone, checked by its writer
only. It lost on the risk an attribution adds over a quotation, that it loses a scope or a hedge
the words showed: in this repository, a paraphrase of the owner in
`design@agent-skills@transcript-reviewer-agent` once misstated the owner's request, and a quotation
replaced it, in the commit "[review] The last transcript review of the small-fixes branch: no ruling
misstated, three items given a durable outcome, one paraphrase replaced by the owner's words".

**Relies on:**

- `design@agent-skills@attribution-replaces-quotation`

### An issue entry keeps the owner's words verbatim where the owner asks it to, and only there, marked as quoted and never as the ground of a ruling `##owner-words-kept-in-an-issue-on-request`

An issue entry holds the owner's words verbatim only where the owner asks it to keep them, marked
as quoted on the owner's request, as input to a later discussion and never as the ground of a
ruling; the rest of the entry attributes, per `design@agent-skills@attribution-replaces-quotation`.
An issue entry leaves when it closes, as the committed files that leave once their outcomes are
carried out do, per `design@agent-skills@committed-audit-report`. The exception is chosen over an
issue entry that never quotes the owner, which no goal ranks: the session's ranking.

**Relies on:**

- `design@agent-skills@attribution-replaces-quotation`

### A fork closes on the owner's word, and a thread with one shape standing closes on its argument `##owner-rules-at-a-fork`

`skill@knowledge-architect-design@threads-and-states` closes a thread in the state `argued` when
one shape stands, each rival out by a named fact or binding constraint, and the session closes the
rivals `ruled-out`, naming the fact. Both show in the next delta and in the checkpoint, where the
owner contests them with a goal, a fact or an argument, and the turn lists them under "Decided", per
`design@agent-skills@decisions-reported-to-the-owner`. A fork, two or more shapes that meet every
binding constraint with no fact defeating either, closes on the owner's word, as every question
`design@agent-skills@questions-go-to-their-authority` reserves to the owner does. A cost alone makes no fork.
Either closure waits for the design skill's record search, per
`design@agent-skills@no-thread-closes-before-the-search`: before it, the owner's word leaves the
thread `presumed-settled` and a closure on the argument waits, and once it has run the thread closes
as that head says.
The discussion stays an exchange: the owner proposes designs, the agent fills and argues them, and
either side's shape can win. A reopening of a closed fork decides nothing: a new pick at the same
fork needs a goal, a fact or an argument, a new weighing the owner states included, since the owner
changes a decision through one of those, per `design@agent-skills@intent-through-goals-not-overrule`.

It serves `goal@the-owner-decides`, under which the owner does not answer what
the record already answers and which keeps a fork with the owner, and `goal@design-with-agents-as-counterparts`, whose
exchange this is. The discussion form rests on a fact the owner reported: most of the time, the
owner's rough designs end up a better direction than the agent's proposals, the agent mostly
refining them, arguing the smaller items under them and measuring their cost, though not always,
the better design coming at times from the agent or from a fusion of both; and the owner reported
truly thinking that the discussion format drives the improvement and the quality of a design. The
nearest
rival, every thread closing on its argument, gives up that exchange where it matters, at a fork. A
second rival, the owner closing any thread whose choice weighs a cost, closes every thread on the
owner's word, since nearly every choice has a cost or can be made to have one. The rule is the
design skill's tie for the owner at loop step 5 and its rule that no fork remains where no rival
stands, joined to closure. The
risk, a session judging a rival defeated on a weak argument, is what the checkpoint's contest
watches.

The design this decision did not keep: `rejected@agent-skills@every-thread-closed-by-argument`.

**Relies on:**

- `design@agent-skills@decisions-reported-to-the-owner`
- `design@agent-skills@questions-go-to-their-authority`
- `design@agent-skills@intent-through-goals-not-overrule`

### The owner changes a decision through a goal, a fact or an argument, and gives no word that decides against an argument without one `##intent-through-goals-not-overrule`

The owner decides what `primer@question-authority` reserves to the owner, a fork among it, and
contests any closure, any default and any recorded decision with a goal, a fact or an argument,
which the session weighs like any other. No word of the owner decides against an argument without
one: "Stop" ends a discussion and decides nothing, a reopening decides nothing until a goal, a fact
or an argument backs a new pick, and a bounded default is stopped, or redirected with a reason. The
design skill's decision authority, its reopening rule and "Who moves what", the expectation set of
`skill@knowledge-architect-retrospective@expectation-sets` and its restatement in the README, the
decision-recording skill and the project-audit skill each state it, so the reason has several
sites. What stays the owner's beside it is what `primer@question-authority` lists: a goal, a fact
only the owner holds, a contradiction, a fork and an action that cannot be undone.

Under `goal@the-owner-decides`, agents decide by argument what the goals, the
record, the code and the sources settle, and the owner decides what survives the argument; under
`goal@design-with-agents-as-counterparts`, the owner challenges a proposal, adds
an argument or a fact, or changes the direction of the design. A word that decides against an
argument without one would decide what the argument settled, so the head names the means by which
the owner changes a direction: a goal, which the owner sets and changes, read as a goal of the three
kinds of `design@agent-skills@a-goal-is-a-purpose-the-project-exists-for`; a fact; or an argument, a
cost the owner weighs included. Its argument: the overrule weakens the agent's challenge of the
owner's arguments, and lets the owner's preference pass as argument without being recorded as a
goal, a fact or an argument; the owner reported judging it of little use, and probably problematic,
and thinking the path was never used. Asked for a reason, an
overrule always yields a fact, an intent or an argument, each of which lands by
`design@agent-skills@heads-stand-on-argument`, an intent being a goal only where it states a
purpose, a scope or a ranking, and three cases, a doubt the owner cannot yet state, a wish to stop,
and a goal that answers one case wrongly, need none: a doubt is a fact the discussion builds
evidence on, "Stop" ends a discussion, and a goal changes through
`skill@knowledge-architect-goal-setting`. The nearest rival, the owner able to
overrule any decision for any reason, keeps that path for a case none of the three shows.

**Relies on:**

- `design@agent-skills@heads-stand-on-argument`

### A default that holds no fork, on the bounded path or settled by the record, is built without waiting for the owner's word `##derived-decision-proceeds-on-default`

Where after the record search no thread has a surviving rival, the bounded path's one message names
its default, which the session builds: the owner stops it, or redirects it with a goal, a fact or an
argument, and a part that cannot be undone waits for the owner's word, per
`skill@knowledge-architect-design@bounded-work`, and the turn lists it under "Decided", per
`design@agent-skills@decisions-reported-to-the-owner`. A default whose every premise comes from
the record, a measurement or a source is the session's decision in the same way: in a plan
review's findings, written into the plan document with its ground and no label, per
`skill@knowledge-architect-planning@plan-reviews`; in a review's items, per
`skill@knowledge-architect-review@what-review-leaves`; in an audit's rule read two ways that a
record states, per `skill@knowledge-architect-project-audit@finding-outcomes`; and in an intake's
outcomes, per `design@agent-skills@intake-outcome-authority`.

It serves `goal@the-owner-decides`, under which the record settles what such a
default decides, since it holds no fork, while the owner, told of it in the bounded path's one
message or in the turn's "Decided" section, contests it at any time with a goal, a fact or an
argument. The nearest rival, the wait
for the owner's word, sends the owner the defaults that, by the owner's report recorded in
`design@agent-skills@questions-go-to-their-authority`, the recorded design heads should answer. It
is a delivery of
`design@agent-skills@questions-go-to-their-authority` where a skill writes a default, and a head
of its own because its rival, the wait, is another than that head's.

**Relies on:**

- `design@agent-skills@decisions-reported-to-the-owner`
- `design@agent-skills@questions-go-to-their-authority`

### A default put to the owner is built, and the branch that builds it merges once the owner has ruled on it `##default-ruled-before-merge`

`primer@question-authority` states it. A question the primer gives the owner, put with a default
the session judges sensible, lets the work go on with that default, as row 1 of
`primer@met-outside-the-task` and `skill@knowledge-architect-plan-execution@working-a-slice` build it.
The owner's ruling is needed before the branch that builds the default merges, so the session
puts every default still open to the owner by the merge at the latest. A question with no default
the work can build on, a contradiction or an action that cannot be undone, holds its part instead,
per `design@agent-skills@owner-word-holds-as-far-as-its-premise` and
`goal@the-owner-s-word-is-verified`.

Such a question, with its built default and the merge waiting on the owner's ruling, is the
exchange `goal@design-with-agents-as-counterparts` asks the owner to meet a
decision the goals and the record leave open in: the owner reads the proposal, its rival and its
consequences, and can challenge it, add an argument or a fact, or change its direction before it
reaches the main branch, where a report alone, read after the merge, gives no such point.

Two rivals lost. The work waiting for each answer of the owner interrupts the work, against
`goal@agents-work-without-drift`, under which agents carry the work with less supervision, and
makes a default no default. A branch
merging with a default unruled puts on the main branch a choice the owner has not made, against
`goal@the-owner-decides`; the check of a plan document's deletion in
`skill@knowledge-architect-plan-execution@plan-document-leaves` catches it only when the document
leaves, which for a milestone is its last slice.

### A head that records a default awaiting the owner is written at the harvest like any other, and a ruling that picks another shape is a repair `##unruled-default-recorded-at-the-harvest`

A default put to the owner is built as written, per `design@agent-skills@default-ruled-before-merge`,
and the harvest records it in a design head with the work's other decisions, whether or not the
owner has ruled on it. The head's text does not depend on the ruling: an approval is no ground,
per `design@agent-skills@heads-stand-on-argument`, and a ranking of the session that the owner
approves stays the session's, per `design@agent-skills@fork-choice-names-whose-ranking-it-was`. A ruling that
picks another shape reverses the head, or the part of it that records the default, so it is a
repair after the harvest, reviewed again per `design@agent-skills@only-a-head-changing-repair-is-reviewed-again`. The
decision-recording skill states it at the moment of recording, the rules on a head's shape read a
head against the position the owner was shown, and the plan-execution skill's check before a plan
document leaves keeps the condition that every default is ruled, since the branch merges only once
the owner has ruled on each.

The head lands in the branch of its code, as `design@agent-skills@design-home-is-built-intent`
asks, and the review before the merge judges it in the text it has when the review runs, per
`design@agent-skills@review-timing`. The nearest rival, a head deferred until the owner rules,
keeps nothing out of the record, since a head's text does not depend on the owner's words, and
costs a head that lands after its code and a review that either does not see it or judges it as
unruled: a branch's record stays incomplete until the ruling, against
`goal@agents-work-without-drift`, under which what agents build stays within the design the project
has recorded. The deferral was also not followed in three pieces of work of this repository, each
lapse found by a review, while the condition was delivered at both acts, since
`primer@installed-skills` loads the decision-recording skill before writing into a design home and
the harvest of `skill@knowledge-architect-plan-execution@working-a-slice` loads it too, so the lapses show no gap in its
delivery: a default of a decision met during a change, written into a head in its implementing commit,
removed by the decision-record re-review and written back after the ruling; in the slice that built
the `model` crate, the content of its default D4 written into a head before the ruling; and in
slice 1 of the milestone on split guidelines and plan directories, a head that stated its default
D2 while D2 awaited the owner. The issue that recorded them is read with
`git log --diff-filter=D -- crates/agent-skills/docs/open-issues/a-built-default-awaiting-the-owner-enters-a-head-only-once-the-owner-rules.md`.


**Relies on:**

- `design@agent-skills@default-ruled-before-merge`
- `design@agent-skills@heads-stand-on-argument`
- `design@agent-skills@fork-choice-names-whose-ranking-it-was`
- `design@agent-skills@design-home-is-built-intent`
- `design@agent-skills@review-timing`
