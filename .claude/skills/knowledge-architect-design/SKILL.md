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

**This skill ends at convergence**, and, where the premortem runs, the premortem, its causes and the
acceptance criteria it proposes named.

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
  `skill@knowledge-architect-design@what-a-head-stands-on` states, only where the entry ranks the shapes;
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
  `skill@knowledge-architect-design@what-a-head-stands-on` states, or is a contradiction with another decided thread that no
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
  `skill@knowledge-architect-plan-execution@working-a-slice` says, whatever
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
  re-arguing it after their informed ruling is not rigor; a fork's choice
  reopens only as the weak form `skill@knowledge-architect-design@what-a-head-stands-on`
  states. When you
  comply while still disagreeing, record the disagreement as a parked
  thread (a declared exception to closure by the owner's word — see Who moves what), and note the
  acknowledged consequence on the ledger, so that the plan document, or
  the commit message on the bounded path, carries it and the next session
  knows the decision was informed.

### A decision met during work

- **Inside work a plan document plans**, it lands in that work, as
  `skill@knowledge-architect-plan-execution@working-a-slice` says; the test is not applied, since the
  plan's review covered that work's scope.
- **Inside bounded work, a decision the work needs, where the work with that decision fails the
  test**: the classification was wrong. Stop, and report it at the top of the turn as a material
  finding against the classification. The work moves to the full path, and no choice of the owner
  keeps it on the bounded path:
  - the decision gets a record search of its own, as loop step 1 says;
  - a plan document is written for the whole work, the decision included, a spec or a milestone as
    `skill@knowledge-architect-planning@spec-or-milestone` says, and it goes through the plan
    reviews before the rest is built;
  - the plan document goes on a branch of its own from the main branch, is reviewed and merged, as
    every plan document is, per `skill@knowledge-architect-planning@plan-reviews`; the work's
    branch, which keeps the code already written and carries the work or its first slice, is then
    moved onto the main branch that holds it, by
    `cargo klarch history move-commits --onto <the main branch>`, its plan run then `--apply`, as
    `primer@branch-commits` runs a fold;
  - the plan document lists the heads the branch's commits already touched, with those its
    remaining work will touch, and conforms them as
    `skill@knowledge-architect-planning@cutting-steps-and-slices` says, since the work is then
    planned;
  - it gets no separate design audit when the work continues in the session that wrote it, per
    the paragraph "The work of a spec" of `skill@knowledge-architect-plan-execution@working-a-slice`; otherwise point 2
    of that section applies.
- **A decision the work does not need** goes where `primer@met-outside-the-task` sends it.
- **A decision no work implements** takes the bounded path.

## What a head stands on `##what-a-head-stands-on`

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

## Bounded work `##bounded-work`

Whether a request is a design question or bounded work is known only after grounding. So a change
the owner asks for or proposes starts here, at loop step 1, the search for standing entries
included, unless a plan document, an outcome the owner ruled in an audit, an intake or a review, or
a design head or a failing test already states what the owner asks for or proposes, or the change
decides nothing: a typo, a stale pointer, a rewording. A request or a proposal of the owner does
not by itself settle a design; a ruling of the owner on a question the session put is no proposal.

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

**The test.** After the grounding and its record search, the work is **bounded**, and takes the
bounded path, when all three hold:

1. **Function.** The work keeps the function of each Component it writes into. A reading of the
   function of a Component with no purpose head goes in the message that states the class.
2. **Contract.** The work keeps the contract.
   - A **Migration entry that names an audit**, an axis of the project audit or the review of the
     whole goal set, is a mechanical migration: the pin move answers it as
     `skill@knowledge-architect-setup@moving-the-pin` says, and the audit runs when the owner
     schedules it. It makes a dependent adapt only where, until the audit runs, a gate fails or
     an installed instruction cannot be followed on the project's existing record.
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

**Two paths, which differ in where the deliberation is kept and the design is built.** The test
above chooses between them, after the grounding and its record search; whether the work began
before the discussion opened does not decide it either.

- **The bounded path.** Taken by work the test classes bounded, and by a decision that no work
  implements and that is not part of any spec, which
  `skill@knowledge-architect-decision-recording@when-recording-happens` records when it is made,
  whatever the test says, since a plan document carries work. No plan document is written, no
  code-split scout is dispatched, no plan review runs, and no transcript is committed. The session
  builds the design right after convergence, in the change that decided it, carried from
  `skill@knowledge-architect-bounded-work`, and it records the
  deliberation in that change's commit message, as
  `skill@knowledge-architect-decision-recording@three-homes` says. Where the premortem runs, nothing of the decision is implemented or committed before it
  has run, so the record carries its causes and its criteria.
- **The full path.** Taken by work the test does not class bounded: the hand-off to planning of
  loop step 8. A design session opened at a design audit under
  `skill@knowledge-architect-plan-execution@working-a-slice` takes the full path, and that skill says
  which plan documents its converged design is written into. A choice among shapes stated in full,
  which `skill@knowledge-architect-plan-execution@working-a-slice` puts to the owner in one message, ends
  at the owner's ruling, with no premortem.

On the bounded path, the premortem runs when a later reversal of this decision would touch any of
the four; the four never decide which path is taken.
To decide, state what that reversal would touch, in nouns. The four: stored
data that would have to be migrated; a contract another Component or an
intended consumer relies on, which the reversal would make it adapt to; behavior users have adapted to, in the sense
Keep-or-change uses — a document that argues it, or observed use —
which is not the same as any user-visible string; or a decided thread
that would have to be REOPENED if this one changed, as opposed to one
that merely reads it.

**The loop runs as long as it needs**, with no bound on what is proposed, on threads or on rounds. Where after the search no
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

**A thread is a subject of the discussion, and it can carry no decision, one or several.**
The thread stays one thread in the ledger.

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

## Operating conditions `##operating-conditions`

**Code is designed for the operating conditions its Component states, where it states any.** A
failure that only a situation outside them produces is no defect, and a repair that serves only
such a situation is not made. With none stated, every situation is in scope. Whether a Component
states operating conditions, and which, is its project's choice.

- **Where they are stated.** In one head of the Component's design home, written when a design or
  the triage of an adversarial review first needs it, and only where its reason passes the record gate of `primer@record-gate` and a
  placement test of `skill@knowledge-architect-decision-recording@what-earns-a-head` places it. A situation is **inside** the operating
  conditions where no such head of the Component excludes it. The **intended use** is the uses the
  project's goals serve. Whether the line falls between a concurrent actor during a run and an
  unusual state that exists before it is each Component's to decide in that head.
- **What is still owed outside them.** No correct result, no recovery and no cleanup. A guard is
  kept, or added, only where it is one check at a site that already performs the operation, such as
  a compare-and-swap, or a read of the destinations before a batch of writes. A failure the code
  itself observes is still reported, by the exit code its command owes; the detection of a situation
  the code cannot see is not owed.
- **When a situation is added to them.** Where it is outside the intended use, and covering it
  needs more than such a guard of one check. A situation that a system the project is developed or
  delivered on produces in ordinary use is never outside the intended use. The session argues the exclusion and records it in the head; an exclusion of a situation an actor reaches
  through an input the code accepts argues why no review need cover it, since the adversarial
  review is the one that attacks accepted inputs. Where only one of the two holds, the situation
  stays inside: inside the intended use, it is never excluded; outside it, with a cover that is a
  guard of one check, the guard is made.
- **One site, at design.** Where the operating conditions leave a case the code would handle at
  several sites, look for a shape that handles it at one site, in the design discussion and when
  writing the code. For example, a command that writes several files computes each write as a path
  and its bytes from pure functions, checks every destination once, then writes all: where the
  operating conditions exclude a concurrent writer during the writes, such a writer leaves a state
  not cleaned up.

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
   Components the planned files touch; each seed, with the entries
   that cite it and those it cites, and the `rejected` entries, issues
   and tripwires attached to the design heads among them; each
   pull-in, alone; and every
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

   Run the search by the steps below, with the draft as its work,
   each thread's slug as a subject, as its planned files the files of
   the project the draft says the work will change or create, and as
   its seeds the decisions read so far that the problem and the
   shapes rest on or may change, never a goal: a goal is graded whole
   by a goal agent whatever the seeds, and an entry citing a seed is
   never `unrelated`, so a goal seed puts every selected entry citing
   it in `generated-lines.md`, and into the outcomes the round after
   the search states.

   **The record search** reads a selection of the project's record against a piece of work. The
   selection is computed by `cargo klarch worklist` from the search's **seeds**, the entries the work
   rests on or may change, each read with the entries that cite it and those it cites, and from its
   **pull-ins**, entries read alone. Its searchers, `agent@knowledge-architect-record-searcher`, each
   read whole the entries of one agent directory and give each a verdict. Run each command below
   yourself, from the project's root, and read what it prints: a command that exits 2 did not run, but
   where search step 5 says otherwise, and its last lines say why, an argument to repair among them.
   `<scratch>` below is a new directory of your scratch space, outside the project.

   **Edit nothing in the project's tree from the first step until the check of search step 5 passes**:
   the seed reviewer and the searchers read the tree while they work, so an edit made meanwhile reaches
   some of them and not others.

   1. **The title listing.** Run `cargo klarch worklist --titles <scratch>/titles`, with a `--seed` per
      seed, a `--planned` per planned file or a `--component` per Component, and `--seeds-from` at a
      design audit, as the occasion gives them. It writes `titles.md`: the seeds, numbered; the entries
      the search will read, each with the numbers of the seeds that select it; and every other entry,
      each by its title, an issue with its trigger and its re-entry point and a tripwire with its
      firing clause.
   2. **The seed review.** Dispatch one `agent@knowledge-architect-seed-reviewer`, with the files of
      the work, the path of `titles.md`, the occasion, and a new directory of your scratch space as its
      own. It judges on the listing alone and returns the seeds it doubts, each with its reason and the
      entries reached through that seed alone that still bear on the work; the entries the search would
      miss, each with what in the work meets it and whether the work changes it; and what it met
      outside its task. A reviewer that returns no lists is dispatched again: the search does not go on
      without them, since what it would have named is then missed with no report. Check each claim
      against the listing and the work as you check your own, then rule:
      - an entry the search would miss is a pull-in, read alone; make it a seed only where the work
        changes it, since a seed brings its neighbours into the search;
      - a doubted seed you gave with `--seed` and drop leaves the search, and each entry the reviewer
        names as reached through it alone and still bearing becomes a pull-in; a doubted seed you keep
        stays, and so does one `--seeds-from` gives, whose doubt the skill of the occasion rules on.
   3. **The work list.** Run `cargo klarch worklist --out <scratch>/search`, with a `--work` per file of
      the work, a `--subject` per subject, a `--seed` per seed, a `--pull-in` per pull-in, the same
      `--planned`, `--component` and `--seeds-from` as search step 1, and `--since` at a design audit.
      It prints one line per agent directory, `agent-<n>`, and its notices.
   4. **The searchers.** Run the saved workflow `knowledge-architect-record-search`, with the `args`
      `search`, `<scratch>/search`, and `agents`, every `agent-<n>` search step 3 printed. It
      dispatches one searcher per agent directory, in parallel, and returns per agent whether it wrote
      its report, or its report as `reportText` where the harness refused every write of it, and as
      `silent` each agent that returned nothing. Write each `reportText` whole and verbatim into its
      `<scratch>/search/agent-<n>/report.md` through a shell redirect, `cat > <path> <<'<delimiter>'`,
      with a delimiter the text holds on no line of its own: the harness can refuse a file named
      `report.md` written with the file tool. A text the harness cut short fails the next check, like a
      silent agent's empty report, and goes back with the others.
   5. **The check.** Run `cargo klarch worklist --verify <scratch>/search`. Exit 0: every report passes,
      and it wrote the outputs below. Exit 1, or exit 2 on a line of a report it cannot parse: each
      line that names the `report.md` of a directory `agent-<n>` is a finding on that report. Run the
      workflow again with `agents` the agents whose reports fail and `findings`, per agent, its lines,
      verbatim, as one text; then the check again. A check that stops on a line it cannot parse judges
      no report after it, so a later run can name a report the earlier one did not. Each report goes
      back at most twice: where one fails a third time, or the check exits 2 on anything but a report,
      the search fails, and you report it so, with the check's output. Repair no report yourself: its
      verdicts are its searcher's judgement.
   6. **The outputs.** The check writes into `<scratch>/search`:
      - `verdicts-<subject>.md` per subject: under `## Act verdicts`, each verdict you must reason over
        to act on, with its entry's text and every reference to it; under `## Light verdicts`, each
        `constrains` or `touches` verdict with the action `respect` or `none` and no `owner-question`,
        which asks the work only to keep within the sentence it quotes, as its line with its quotation
        and its reason;
      - `generated-lines.md`, one line per entry given a verdict other than `unrelated`, a seed's
        marked `(seed)` and a pull-in's `(pull-in)`, or, at a design audit, `gaps.md` and
        `fit-lines.md` in its place;
      - `closing-sections.md`, every report's `## Decided` and `## Met outside the task`.

      Read the verdict files yourself, or hand them to agents you dispatch: read each act verdict with
      its entry, and run `cargo klarch show <reference>` on a light verdict whose line looks like a
      downgrade. Check each verdict as you check your own claims, then act on it by its action, as the
      skill of the occasion says. Put each `owner-question` to the owner as `primer@question-authority`
      says. Carry each item of `closing-sections.md`, and each the seed reviewer met outside its task,
      into your own sections.

   **Where you cannot run the saved workflow**: inside an agent, which holds no `Workflow` tool; where
   the permission mode refuses the run; or without an opt-in for that tool, which a standing
   authorization in the user's or the project's instructions gives. Then dispatch at search step 4 one
   `agent@knowledge-architect-record-searcher` per agent directory yourself, in parallel, each with the
   prompt that the function `briefs` of the script of the saved workflow
   `knowledge-architect-record-search` builds for it, read from the script, and act on what each
   returns as search step 4 says; at search step 5, dispatch each agent whose report fails again the
   same way, with the prompt `briefs` builds from its findings.

   Keep `<scratch>` until the review before the merge, whose
   design-conformance reviewer reads there what the search did not
   read. `cargo klarch show <kind>@<anchor>@<id>` reads any other entry
   the question bears on, and `cargo klarch show --without-supplement`
   an issue up to its `## Supplement`, where the question needs only
   whether the issue bears on it. Act on each verdict by its action:

   - `respect`: the shapes keep within the quoted sentence;
   - `check-reversal`: `skill@knowledge-architect-decision-recording@reversal-check`,
     and the backstop of `primer@reading-heads`, before a proposal that would
     change the entry;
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
   Where the work's code reads or writes state another actor can
   change, such as files, git refs, processes or the network, open a
   thread on its operating conditions, as
   `skill@knowledge-architect-design@operating-conditions` says: they
   bound what the proposals are judged against.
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
   `skill@knowledge-architect-design@bounded-work` says it runs. See below.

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
   - **The decision wrong**: it is proposed as an acceptance criterion, which
     `skill@knowledge-architect-planning` admits and writes into the plan document,
     or, on the bounded path, `skill@knowledge-architect-bounded-work` admits and
     the change applies as a test.
   **A cause is named, not ruled.** It is judged by the standard of
   `skill@knowledge-architect-decision-recording@ruled-tripwires` at the end of the work
   that implements the decision, on its wording then, and no cause is put to the owner.

   **No acceptance criterion is put to the owner.** The standard ranks it, as
   it ranks a cause. A criterion names the decision its firing reopens. Its
   firing opens a design discussion with the owner on that decision, per
   `skill@knowledge-architect-plan-execution@acceptance-criteria`. You may reword its
   observable when it is written, on a review finding or at a later change,
   listing each change in the turn's "Decided" section, per
   `primer@decided-section`.

8. **On the full path, hand off to `skill@knowledge-architect-planning`, in this
   session.** On the bounded path there is no hand-off: at convergence,
   load `skill@knowledge-architect-bounded-work`, which carries the work in
   the change, and the deltas are the draft of the commit message that
   carries the deliberation.
   The ledger, the criteria table, the arguments and the facts they
   depended on, the designs as they were presented to the owner, the
   premortem, its causes and its acceptance criteria live in this
   conversation and in the harness's transcript of it. The planning
   skill assembles them from the transcript into its plan documents,
   before the session ends, for the reason
   `skill@knowledge-architect-planning@when-planning-starts` gives, and
   owns which ones and their shape.
   Each round's delta is what that assembly reads.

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
  names the specific evidence that would flip it, as causes named as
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

Verdict record — what step 8 hands off on the full path, or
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
