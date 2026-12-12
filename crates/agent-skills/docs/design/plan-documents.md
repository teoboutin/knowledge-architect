# Agent skills design: Plan documents

## Plan documents

### The plan documents' words follow common developer usage, one word to one meaning `##document-vocabulary`

A plan document is a spec, a milestone document or the spec of a slice, kept in the plans
directory, docs/plans/ at the project's root, whose path the checker fixes, per
`design@model@plans-dir-fixed`. The directory is named plans rather than planned: in common English,
planned work is intended or scheduled work, designed or not, which is the roadmap's content. A spec is the plan document of work done in one branch and one PR. A milestone is work across
several PRs with design sessions between them; its plan documents are its milestone document and
one spec per slice. A slice is a part of a milestone that is one branch and one PR, with its own
spec. A step is one item of an implementation sequence, in a spec or in a slice, and no unit of
the history, per `design@agent-skills@step-is-no-commit`. The word "plan" alone never names a document: it would name the directory, a
document and a kind of document at once. The words follow common usage among developers, which
serves `goal@adoption-is-easy`: a reader finds what to do in plain words. A milestone groups the
work toward one goal, as GitLab's milestones do, and a spec says what will be built and how before
the code exists, in the sense engineering teams give the word. "Design doc", the closest common
term, lost because "design" already names the durable
register. One word for both a milestone's part and an item of a spec's sequence lets a rule for
the one, one branch and one merge per part, contradict the other, a spec of several steps on one
branch. So the milestone's part takes its own word, slice, a part of the larger whole, and "step"
keeps the general sense it has in common usage and in the design skill's
loop.

### A spec's step is no unit of the history: how many commits it takes is the implementing session's to judge `##step-is-no-commit`

Naming a spec's
items by a unit of the history, one step to one commit, lost: it fixes the plan onto the
history, a structure the work does not need, against `design@agent-skills@capabilities-not-structure`, and a commit the work
needs for another reason, such as a fix met outside the task, would then contradict the plan.

**Relies on:**

- `design@agent-skills@capabilities-not-structure`

### A layer of planned work has one plan document `##spec-and-milestone`

The work of one PR has one plan document, its spec. A milestone has a milestone document and one
spec per slice, which hold the spec's sections between them, split as
`design@agent-skills@milestone-split-by-lifetime` says. A spec plus a separate detailed
implementation plan lost: both carry the same decisions and the second drifts from the first,
against `goal@documentation-stays-consistent`.
The one exception is a detailed plan, if one is ever written for a less capable implementer: it covers a bounded
amount of work and opens by saying it rests on assumptions, per
`design@agent-skills@no-untested-snippet-is-authority`.

The design this decision did not keep: `rejected@agent-skills@spec-plus-detailed-plan`.

### No untested code snippet in a plan document is authority `##no-untested-snippet-is-authority`

A plan document is detailed about the design and concise about the implementation sequence, and no
untested code snippet in it is presented as authority: a snippet of code is labelled as an
illustration of a shape, while an interface the work decides, such as a command line, its flags or
an output format, is stated as text in the decided design, since it is design and an implementer
forces no untested code into the tree to meet it. The owner reported, from detailed plans seen in
use, that an implementer given only the plan often takes it as absolute truth and makes its code
snippets work at any cost, sometimes breaking everything else, and often keeps comments in
snippets, meant as guidelines for the implementer, verbatim in the project. A detailed design with
a concise implementation sequence therefore serves better than a very detailed plan. A detailed
plan, where one is written, keeps a disclaimer that its content rests on assumptions and might not
be perfect.
The rival, a plan document whose snippets read as instructions, is not prevented by one document
per layer, since a spec with no separate plan can still carry them.

The design this decision did not keep: `rejected@agent-skills@spec-plus-detailed-plan`.

### A milestone is a directory, its head a README, each slice a directory of its own `##milestone-is-a-directory`

A milestone's plan documents are one directory under milestones/ in the plans directory, which the
checker makes an anchor named by its basename, per `design@model@plan-document-kinds`: the milestone
document is its `README.md`, with the files of a plan document's directory beside it, per
`design@agent-skills@discussion-record-apart`; a generated `index.md` lists the slices, live and
harvested; and each slice's spec is a directory beside them, `<slice>/`, laid out as a spec of
specs/ is, and cited `spec@<milestone>@<slice>`. A slice's directory is no anchor: the milestone is
the anchor of every file under its directory, so a slice's items are the milestone's. The head is a
README because the checker resolves a relative link only in a `README.md` or an `index.md`, per
`design@check@links-are-navigation-rows`, so the head can link each slice's spec as a navigation row.
When a slice lands, its directory moves under the milestone's `harvested/`, where it stays, frozen,
until the milestone leaves, per `design@agent-skills@harvested-slice-kept`: its decisions are then in
the design homes. The milestone's directory leaves whole once its last slice has landed and every
default it lists is ruled, per `design@agent-skills@default-ruled-before-merge`: in the commit that
deletes it with the last slice's spec, or in the commit that records the last ruling.

**Relies on:**

- `design@check@links-are-navigation-rows`

### A milestone's design is split across its documents by lifetime, from the session that converged `##milestone-split-by-lifetime`

The design of a milestone is split across its documents from the start, by lifetime: a slice's spec
holds what only that slice builds, with what concerns that slice alone, each row of "What is already
decided" whose repair it carries, each default raised on its own threads and what exists today at
the sites only it touches; and the README holds what crosses slices or outlives one, every item
cited from more than one slice's document included: a slice's spec is frozen once its slice lands,
per `design@model@a-harvested-slice-is-frozen`, so an item another slice cites could no longer be
amended in place when a later landing changes it. A citation from the README's own Names or New
names counts for none, since a name follows its design: counted, it would keep every slice's design
in the README, whose Names list it. Each document keeps its threads and arguments in its own
`deliberation.md`, per `design@agent-skills@discussion-record-apart`. A README holding every
slice's design is read whole at every slice's grounding, and by every agent of every slice's
audit, and grows with every slice: the README of the structured-plans milestone held 1,624 lines
when it left, counted with `wc -l` on `git show` of its deleting commit's parent.

The slice specs exist from the session that converged, so the audit of a slice applies its findings
in place, in whichever document holds the shape, and a new slice found at an audit gets a spec of its
own, as a scope change the owner rules on. The audit's commit message lists each finding with its
gap, its answer and the decision it follows from, so an edit in place loses no record of what the
audit found.

The designs this decision did not keep: `rejected@agent-skills@milestone-holds-every-slice-design`,
and, for the audit's work, `rejected@agent-skills@slice-spec-alone-as-audit-work`.

**Relies on:**

- `design@model@a-harvested-slice-is-frozen`

### What a slice built leaves the milestone document, deleted and not rewritten, in the commit that moves its spec under `harvested/` `##slice-built-design-leaves-the-milestone`

In the commit that moves a slice's spec under `harvested/`, what the slice built leaves the
milestone's README, which holds only what crosses slices, per
`design@agent-skills@milestone-split-by-lifetime`: its decided design, its New names lines, its rows of "What is already decided",
the premortem causes its harvest judged, and "What the work is" at the sites no remaining slice
touches. A passage that also states what is still to be built keeps only that part, amended where
the landing changed it. The heads the harvest wrote are the home of what was built from then on, per
`design@agent-skills@design-home-is-built-intent`; a text left in the README that relied on what is
deleted cites those heads, and the same commit adds to each later slice's spec, in its "What is
already decided", the heads it builds on, since its audit takes its seeds from that section, per
`design@query@seeds-from-the-plan-s-decided-section`. No list of what the slice landed is written,
per `design@agent-skills@no-progress-record`.

The rival, amending the README in place to describe the landing, grew the README of the milestone of
the history commands from 17661 words at the commit "[plans] The design audit of slice 1 of the history milestone: `spelled` left unpublished, every history command refusing `GIT_INDEX_FILE`, `commit_of` for the caller's revisions, the merge refusal read from raw parents, the added blobs read per commit, and the lists a new crate joins completed" to 19566 at the commit "[plans] The
milestone on review rounds leaves: its last slice harvested and the review before the merge done",
over the rest of its first slice, with the design that slice built still in it beside an account of
review rounds that `design@agent-skills@no-progress-record` keeps out, counted with
`git show <commit>:<that README> | wc -w`; and it left statements about the code that the landing
made false in the milestones of the consumer interface and of fewer review rounds, which a later
slice's session reads as claims. The deletion waits for the commit that moves the spec, after the review before the merge, because the review reads the README at the tip the
harvest leaves: `rejected@agent-skills@plan-document-deleted-with-its-harvest`.

**Relies on:**

- `design@agent-skills@milestone-split-by-lifetime`
- `design@agent-skills@design-home-is-built-intent`
- `design@query@seeds-from-the-plan-s-decided-section`

### The record of a discussion sits in its plan document's directory beside the document the search reads, and every condition of a decided thread is in that document `##discussion-record-apart`

Each plan document, a spec, a milestone document or a slice's spec, is a directory, per
`design@model@plan-document-directory`: its `README.md` is the document the searches read; its
`deliberation.md` holds the Threads and Arguments items; its `search/` holds the generated lines of
its searches, per `design@agent-skills@plan-commits-the-generated-lines`; and its `transcripts/` holds
the transcript of each of its design discussions that reached a convergence checkpoint, per
`design@agent-skills@committed-transcript` and
`design@agent-skills@transcript-of-a-design-discussion-alone`. A slice's design audit searches the
record with the milestone's `README.md` and the slice's own as its work, never the files beside
them, per `design@agent-skills@record-searched-before-the-work`, so every condition of a decided
thread is written in the decided design of a `README.md`, and `deliberation.md` holds only the
argument: a condition written there alone is one no search checks the record against. A `README.md`
reaches the files beside it by relative navigation links, and an item of `deliberation.md` by its
item reference.

The deliberation, read inside the document the search reads, made that document too large for the
searchers of a later slice: the Threads, the Arguments and the copy of the search's outcomes made
about 80% of the bytes of the `goals-at-the-root` milestone's README in the parent of d687aa43,
which deleted it, most of it there at its first commit, each section's share re-taken by
`git show d687aa43^:<that README> | LC_ALL=C awk '/^## /{s=$0} {n[s]+=length($0)+1} END{for (k in n) print n[k], k}'`;
a slice audit of that milestone took 44 search agents where its slice's spec alone needed about 15,
and seven of the first 27 reports said the agent could not read the document whole, figures counted
in the issue entry that 1beacf9d closed, which `git show --stat 1beacf9d` names; a
strain on the quality of each agent's reading that a larger bound of `worklist` would not answer.
The rival is `rejected@agent-skills@deliberation-in-the-searched-document`. The arrangement serves
`goal@records-reach-their-reader`, under which a slice's search meets what bears on the slice: a
search whose agents cannot read their work whole meets it in part.


**Relies on:**

- `design@agent-skills@record-searched-before-the-work`
- `design@model@plan-document-directory`

### A spec or a milestone leaves when its work lands, in a commit of its own after the review before the merge `##spec-or-milestone-leaves-at-landing`

A spec, or a milestone with every slice's spec under it, is deleted, its whole directory, once its
last harvest is complete, in a commit of its own after the review before the merge has read the tip
that holds it, and that commit's message cites it by its kind, which resolves against the commit's
parent. A milestone's slice does not leave at its own landing: its spec is harvested and leaves with
the milestone, per `design@agent-skills@harvested-slice-kept`. A plan document kept after its work
lands is a second home for every decision it carried, and it starts drifting at the first later
reversal. Walked by the checker, its references break at every reversal, and someone repairs a
document about finished work; left out of the walk, it is unchecked text that a grep finds with no
marker that it is stale. Either breaks `goal@documentation-stays-consistent`. Leaving the
choice to each project lost too: the installed plan-execution skill would have nothing to say where a
document's work ends, against `goal@agents-get-a-complete-workflow`.

The deletion comes after the review before the merge, since four acts of that review need the
document: the transcript reviewer's search of the tip for an argument's outcome, the standing-state
reviewer's reading of the criteria the landing judges, the spec-conformity and
fidelity-of-relocation axes, and `git log -G` on a thread-to-slug pair written into the harvest row,
which a row edited in the deleting commit leaves in no tree: re-taken by the reproduction the
issue entry closed by the commit "[agent-skills] A plan document leaves in a commit of its own, after
the review before the merge has read it" held, in its parent's tree, where `git log -G` on the pair
prints nothing. A
branch that deleted its spec with its
harvest showed the first three in real use: every brief had to name the deleting commit's parent,
and a history edit of the branch then gave that commit a new SHA, so the briefs named a commit the
branch no longer held. Extending the briefs to read the document from history was the rival: it
closes neither the pair's case nor the stale SHA. The design this decision did not keep:
`rejected@agent-skills@plan-document-deleted-with-its-harvest`.

### The harvest is one step at the end of a branch's work, not a head written with each step's code `##harvest-timing`

The decisions of a plan document are written into the design homes by one harvest, at the end of
the branch's work, once every step has settled the shape, as
`skill@knowledge-architect-plan-execution@working-a-slice` states in its points 4 to 7 and
`skill@knowledge-architect-decision-recording@when-recording-happens` states of the harvest, which
happens in the change that lands the work. The rival, each head written in the commit of the step
that builds its code, meets `design@agent-skills@design-home-is-built-intent` as well, since that
head excludes a head written before its code exists, not one written during the work, and no fact
defeats either shape.

One harvest at the end over a head with each step's code: the owner ranked a decision written once,
rather than amended at each step that changes it, the better heads that record work done at once
may give, and an implementer kept to the code, above the review of the work seeing the heads, which
no goal ranks; the owner reported that the plan document should already give that review most of
what it needs.

### A slice's spec is kept under its milestone's `harvested/` once its slice lands, frozen, until the milestone leaves `##harvested-slice-kept`

When a slice lands, its spec's directory is moved under its milestone's `harvested/`, the move being
the marker of its state, in a commit of its own after the review before the merge, for the reasons
`design@agent-skills@spec-or-milestone-leaves-at-landing` gives for a deletion; the slice's files are
live until that commit and frozen from it on, per `design@model@a-harvested-slice-is-frozen`. Its
items still resolve from inside the milestone's directory, and it is cited from there alone, per
`design@model@a-harvested-slice-is-cited-from-inside-its-milestone`. The milestone's directory
leaves whole with its last slice, as `design@agent-skills@spec-or-milestone-leaves-at-landing` says.

A kept spec serves the later slices of its milestone, more so as each slice's spec holds more of the
design and more items citable inside the milestone, and the milestone document and the sibling specs
keep their citations of it rather than being re-pointed at each landing.
It meets both halves of the argument for deleting a landed plan document, for as long as the
milestone is open: out of the walk, its references never break, and its place under `harvested/`
is the marker that it describes landed work, whose decisions the design homes hold and win over it,
per `design@agent-skills@design-home-is-built-intent`. Deleting it at its slice's landing, the rival, takes
from the later slices of the milestone the record they plan from. Keeping it after its milestone
leaves lost: harvested specs would accumulate, put outdated matches in every search, and raise the
migration work of every change of the checker, for little value.

**Relies on:**

- `design@agent-skills@spec-or-milestone-leaves-at-landing`
- `design@agent-skills@design-home-is-built-intent`
- `design@model@a-harvested-slice-is-frozen`

### Bounded work takes the bounded path, which builds the decision in the change that decides it and records the deliberation in that change's commit message `##bounded-path-records-in-the-commit-message`

The design skill has two paths, the bounded path and the full path, chosen by the test of
`design@agent-skills@bounded-path-in-design`, not by whether the work began before the discussion
opened. The full path hands off to the planning skill, per
`design@agent-skills@design-hands-off-to-planning`. "Bounded work" names the work the bounded path
takes. A decision no work implements takes the bounded path whatever the test says, since a plan
document carries work.

- **The draft the record search reads** on the bounded path is the draft of the commit message, per
  `design@agent-skills@search-reads-the-draft`.
- **The record is in the commit message**: every thread with its proposer, its final state and its
  ground, the arguments on each side, the owner's rulings attributed per
  `design@agent-skills@only-underivable-premise-attributed`, the rivals that lost with their reasons,
  every premortem cause with its outcome, the acceptance criteria, the test's quotations and
  migration instructions, and the generated lines of the grounding's record search. It goes in the
  message of the commit that writes the decision's design entry, or, for a decision that earns none,
  of the commit that implements it, or, where neither exists, where the review skill puts a record
  carried by a message. The decision-recording skill's section on the three homes states the
  record, and `skill@knowledge-architect-bounded-work` lists it among what the work owes before
  its review, per
  `design@agent-skills@bounded-work-carried-from-a-skill-of-its-own`: the partition of the
  decisions is written into the draft of the commit message before the first head, per
  `design@agent-skills@decisions-partitioned-where-the-deliberation-is-recorded`, and the record is
  completed at the commit, where the decision-recording skill is loaded to record the decisions, and
  the class's quotations, read in the design skill when the path is chosen, are needed there.
- **No plan document, no code-split scout and no plan reviews**, and no committed transcript, per
  `design@agent-skills@transcript-of-a-design-discussion-alone`. The decisions are recorded at the
  landing, and the review before the merge reviews them, its design-conformance axis included. The
  bounded path builds right after convergence, so decided and unbuilt design has no other home than
  the change that builds it, per `design@agent-skills@design-home-is-built-intent`.

A plan document exists to carry a decision from convergence to a landing that comes later, across
branches, and to be reviewed before its work is built. Work that passes the test keeps its effect
inside the function of the Components it writes into and needs no dependent to decide anything, so
its review before the merge judges it whole, and a plan document's reviews, harvest and deletion
would cost each such change rounds the workflow can spare, against the efficiency that
`goal@agents-get-a-complete-workflow` is there to raise.

The nearest rival kept two short courses, bounded work by three conditions and an in-change path
open when the work began before the discussion; sessions misread which
course applied, and timing does not measure the scope of a change,
`rejected@agent-skills@in-change-path-by-timing`.

**Relies on:**

- `design@agent-skills@bounded-path-in-design`
- `design@agent-skills@design-home-is-built-intent`

### Bounded work is carried from a skill of its own, loaded at convergence `##bounded-work-carried-from-a-skill-of-its-own`

From the convergence of its discussion to its review, bounded work is carried from
`skill@knowledge-architect-bounded-work`: the design skill's bounded path points to it at
convergence, and the primer lists it. The activity it covers is the order of the work's acts, each
carried out from the skill of its own activity, and every act the work owes before its review is
sent. It classifies nothing, per `design@agent-skills@bounded-path-in-design`.

Carrying bounded work is an activity by the test of `design@agent-skills@one-skill-per-activity`:
ordering the acts of several activities and owing each before the review is a methodology no
other skill holds. The design skill ends at convergence, and the plan-execution skill carries a
plan document. The owner reported that recent bounded work in this repository had lapses at its
end, in particular in the commit message's record of the design discussion, which led to many
repairs, no count of them taken; and that, as the owner recalls of most recent bounded sessions of
this repository, those sessions loaded the development, decision-recording, issue-tracking and,
where needed, agent-configuration skills at the start of the work. A record left incomplete is read
by later sessions as the decision's record, against `goal@design-is-recorded-with-its-arguments`,
under which each decision recorded in an entry of its own carries its argument and the alternatives
that lost, and the reason of any other decision is in the message of its commit. The mechanism is the one
`design@agent-skills@design-home-write-loads-recording` records: a text loaded at the session's
start is applied at its end from memory, and an act it owes is forgotten. A skill loaded at
convergence states each act when the work starts.

The nearest rival, a closing checklist in the design skill's bounded path, is loaded at the
session's start with the design skill, an instruction away from its moment, a cause
`design@agent-skills@root-cause-repair` names. Bounded work carried from the plan-execution skill
loads into every bounded session the design audit, the slices and the leaving of a plan document,
which it never applies, the cost `design@agent-skills@context-cost-of-agent-text` counts. No skill
for bounded work at all lost its ground, that bounded work has no procedure of its own: ordering
the acts of several activities and owing each before the review is that procedure.

**Relies on:**

- `design@agent-skills@one-skill-per-activity`
- `design@agent-skills@design-home-write-loads-recording`
- `design@agent-skills@context-cost-of-agent-text`

### Bounded work found unbounded moves to the full path, with a record search of its own and a plan document for the whole work `##bounded-work-found-unbounded-moves-to-the-full-path`

A decision met inside bounded work, that the work needs, where the work with that decision fails the
test of `design@agent-skills@bounded-path-in-design`, shows the classification was wrong. The
session stops and reports it at the top of the turn as a material finding against the
classification, and the work moves to the full path:

- the decision gets a record search of its own, per
  `design@agent-skills@record-searched-before-the-work`;
- a plan document is written for the whole work, the decision included, a spec or a milestone as
  the planning skill says, and goes through the plan reviews before the rest is built;
- the plan document goes on a branch of its own from the main branch, is reviewed and merged, and
  the work's branch, which keeps the code already written and carries the work or its first slice,
  is moved onto the main branch that holds it, per
  `design@agent-skills@plan-merges-alone-before-its-work`;
- the plan document lists the heads the branch's commits already touched, with those its remaining
  work will touch, and conforms them per `design@agent-skills@pre-harvest-conformance`;
- it gets no separate design audit when the work continues in the session that wrote it; otherwise
  the plan-execution skill's design audit applies.

No per-case choice of the owner keeps the work on the bounded path: that choice fails the work's own
test, so it is no fork, per `goal@the-owner-decides`. A decision met inside work a plan document
plans lands in that work, the test not applied, since the plan's review covered that work's scope; a
decision the work does not need goes where the primer's section on what is met outside the task
sends it.

A decision the current work needs cannot be taken out of that work while the rest of the change goes
on, so the rival that split the decision's work off fails; only the plan document that holds the
decision goes on a branch of its own, merged before the work's branch moves onto it. The code already written
stays on the work's branch, so moving the plan document to a branch of its own costs no work: the rival that moved the code written so far to a new branch after the plan
would rebuild what exists, and the rival that kept the plan document on the work's branch would
land it with its work, which `design@agent-skills@plan-merges-alone-before-its-work` excludes.


**Relies on:**

- `design@agent-skills@bounded-path-in-design`
- `design@agent-skills@plan-merges-alone-before-its-work`

### On the full path the planning skill writes the draft the record search reads and the plan document, and the design skill writes no plan document `##design-hands-off-to-planning`

On the full path, the planning skill starts once a design discussion's shapes settle, before its
record search: it writes the draft the search reads, in the session's scratch space, with the
sections of a spec that carry the design, what the work is, what is already decided, the threads as
they stand, the decided design as proposed and the losing alternatives, held to fewer constraints
than a plan document, since the checker reads no scratch file, per
`design@agent-skills@search-reads-the-draft`. Once the discussion converges, it writes the spec or
the milestone, assembled from the transcript, never from the draft, per
`design@agent-skills@ledger-from-transcript`. A discussion on the bounded path has no plan document,
per `design@agent-skills@bounded-path-records-in-the-commit-message`: the design skill writes its
draft, and the record goes in the commit message, whose contents the decision-recording skill
states. The design skill ends at convergence and the premortem, its causes named, and writes no
plan document of its own; the acceptance criteria are admitted by the planning skill on the full
path, and by `skill@knowledge-architect-bounded-work` on the bounded path, per
`design@agent-skills@tripwire-admission-test`. Its decisions are recorded when
their work lands, per `design@agent-skills@design-home-is-built-intent`. One skill owns the
document's shape, its draft's sections included: two skills describing the sections of one document
would drift apart, against `goal@agents-get-a-complete-workflow`.

### A plan document is carried out from a skill of its own, apart from the skill that writes it `##plan-carried-out-by-a-skill-of-its-own`

The planning skill writes a plan document: the draft the record search reads, the spec or the
milestone assembled from the discussion's transcript, and its reviews.
`skill@knowledge-architect-plan-execution` carries it out: the grounding and the design audit of a
slice or of a spec, the claims and the reviews of its work, the report on each acceptance
criterion, the harvest, the move of a landed slice's spec under `harvested/`, and the deletion that
ends the document's life. The text both apply whole, the terms of a plan document, the rules of its
layout the work meets, the splits and the heads the work needs, and the admission of an acceptance
criterion, is a fragment each hosts, per `design@agent-skills@shared-text-fragment`.

The two are two activities by the test of `design@agent-skills@one-skill-per-activity`: writing a
document from a converged discussion and carrying it out through branches have different steps, and
they meet at different moments. A plan document is written in the session where its discussion
converged, per `design@agent-skills@plan-written-in-the-converging-session`, and its work is carried
out in that session or in later ones, a milestone's slices in one branch each. The nearest rival
keeps both in the planning skill: every session that writes a plan document then loads the
procedure of a slice's work, its audit, its harvest and the leaving, and every session that works a
slice loads the assembly from a transcript and the committed transcript's removal step, a size cost
in each, per `design@agent-skills@context-cost-of-agent-text`. A second rival names the new skill
"implementation": the development skill already covers writing the code, so the name would read as
that skill's activity, against `design@agent-skills@naming-rule`. The name keeps the word "plan"
alone, which `design@agent-skills@document-vocabulary` keeps from naming a document because it
would name the directory, a document and a kind of document at once: a skill's name names its
activity, as the planning skill's does, and the activity's object is the kind, any plan document,
never the directory; the skill's title and its description name the plan document in full.

**Relies on:**

- `design@agent-skills@one-skill-per-activity`
- `design@agent-skills@context-cost-of-agent-text`
- `design@agent-skills@plan-written-in-the-converging-session`
- `design@agent-skills@shared-text-fragment`
- `design@agent-skills@document-vocabulary`
- `design@agent-skills@naming-rule`

### A plan document is written in the session where its discussion converged `##plan-written-in-the-converging-session`

The planning skill writes the spec or the milestone in the session where the design discussion
converged. The session
matters because the discussion's records are that session's: its conversation, and the transcript
the harness keeps of it, which that session finds with `klarch transcript list`, per
`design@agent-skills@transcript-found-by-listing`. A document written from memory in a
later session is written from a summary, and a summary loses the losing arguments and the
conditions of each closure. Where the harness keeps no transcript, the conversation is the only
record, and compaction can remove it.

### The planning skill assembles the plan document from the discussion's transcript `##ledger-from-transcript`

The planning skill assembles the document through a subagent that reads every transcript file the
discussion spans, the harness's log of the session on disk. The design skill's per-round delta is
the draft it reads, and the deltas are corroborated as written, since the owner read and answered
each. Where the harness keeps no transcript, it assembles from the conversation. The premise is
that the transcript keeps the records from before a compaction, which a summary of the
conversation loses. Every user and assistant record before a compaction boundary stays in the file;
`jq -c 'select(.type=="system" and .subtype=="compact_boundary") | input_line_number' <log>` finds
the boundaries of any log, and a count of the records before each re-takes it; the column
`compactions` of `klarch transcript list --all-projects` counts them per session. Over every
transcript of the machine the transcript command was designed on, on 2026-10-25, the lines before
the boundary stayed in the file in 7 of 7 compactions. The extraction can be
wrong, so the transcript reviewer checks every assembled document against the same files. The
rival, a draft ledger the agent writes to a file every round with the least effort, answers the
cost of a write per round and not the other two reasons of the rejected alternative it repeats: a
stale ledger stated with confidence is worse than none, and a file the agent writes is corroborated
only by the conversation, which compaction removes. The assembly then commits the trimmed
transcript beside the document, per `design@agent-skills@committed-transcript`, and the discussion's
search's generated lines as `search/discussion-<n>.txt`, per
`design@agent-skills@plan-commits-the-generated-lines`.

The design this decision did not keep: `rejected@agent-skills@ledger-written-during-discussion`.

### The owner's words in a design discussion are kept verbatim in a transcript committed beside its plan document `##committed-transcript`

The planning skill commits, for each discussion that `design@agent-skills@transcript-of-a-design-discussion-alone`
admits, the output of `klarch transcript show --redact` without tool calls and without `--full`,
per `design@agent-skills@agent-reports-relayed`, for each session the discussion spans in order,
from the message where the discussion begins to its end, per
`design@agent-skills@transcript-ends-at-the-last-checkpoint`. The file is `transcripts/<n>.txt` of
the plan document, named as `design@model@plan-document-directory` says, `<n>` the next number of
that `transcripts/`, taken when the transcript is committed. It is committed in the commit that
adds or rewrites the plan document, after its removal step, per
`design@agent-skills@transcript-removal-step`. A slice has one only where a discussion rewrites
that slice alone: a discussion that rewrites one slice is filed under that slice, and one that
rewrites several slices or the milestone's `README.md` under the milestone.

Being a `.txt` file, a transcript is never parsed, so a reference, a slug or a commit SHA in it is a
quotation, not a citation, per `design@model@a-harvested-slice-is-frozen`. It holds the owner's
words verbatim, so the items of `deliberation.md` attribute them and cite the message by the transcript and the line number `klarch transcript show` prints for it, the message's line in the harness's session file, which another extraction prints again, per
`design@agent-skills@attribution-replaces-quotation`, and an attribution is checked against the
words in the tree rather than in a transcript on one machine. The rival, committing no transcript,
kept the owner's words verbatim only in the items, where out of the context they answered they have
little value, on the owner's report: `rejected@agent-skills@owner-words-verbatim-in-plan-items`.

### Only a design discussion that reaches a convergence checkpoint on the full path commits a transcript `##transcript-of-a-design-discussion-alone`

The discussion that produced a spec or a milestone is one; a later discussion that reaches a
checkpoint is another, such as a design session opened at a slice's or a spec's design audit, or a
rediscussion of a milestone before a slice's turn. A discussion the harness kept no transcript of,
an implementation, a design audit that reopens nothing, and a material finding settled on one word
of the owner have none, and so has a discussion on the bounded path, per
`design@agent-skills@bounded-path-records-in-the-commit-message`, whose commit message's
attributions are the owner's only record of it.

Only a design discussion holds words of the owner worth keeping verbatim: the owner reported that
elsewhere, an implementation and a design audit included, the owner mostly approves defaults or asks
for detail. The nearest rival, an excerpt for every reopened thread, brings back those approvals and
has no clear end. A bounded-path discussion's words need none: the test of
`design@agent-skills@bounded-path-in-design` keeps its effect inside the function of the Components
it writes into, so a lost verbatim word costs little, the session's ranking of that cost, which no
goal ranks, and its rounds are unbounded, so a transcript
would be as long as the full path's for a change whose review judges it whole.

**Relies on:**

- `design@agent-skills@bounded-path-in-design`

### A committed transcript ends at the owner's word on the discussion's last convergence checkpoint, which `--to` reaches `##transcript-ends-at-the-last-checkpoint`

The last session of a committed transcript ends at the owner's word on the last convergence
checkpoint table the discussion showed before the commit that adds or rewrites the plan document:
the one before the hand-off to planning, or, where a plan review reopens a thread before the plan
document's branch merges, the one that follows the reopening, the same discussion's file then
extracted again to it. The output ends at that message of the owner by `--to`, with words that occur
only in that message, since `--to` ends at the first line the owner typed that holds them, or by
`--to-line`, per `design@transcript@show-bounds-by-the-owner-s-typed-text`: the extraction is one command, and
nothing is cut by hand, which `goal@tasks-a-tool-does-better-are-the-tool-s` gives the tool.

The transcript ends at the last checkpoint because a design discussion is where the owner says what
is worth keeping verbatim: what follows it, the assembly and the plan reviews
hold approvals of
defaults and requests for detail, which an attribution records whole, an approval being no ground,
per `skill@knowledge-architect-decision-recording@head-shape`. On the full path, the design skill shows the checkpoint table before the
hand-off, so the session finds the end in its own conversation. The nearest rival, ending at the
owner's last message before the branch merges, adds those approvals, and can be committed only after the review before the merge. The
rival ending at the plan document's commit adds only the assembly and the defaults of the plan
reviews over the checkpoint, and has no boundary the session sees in the conversation.

**Relies on:**

- `design@transcript@show-bounds-by-the-owner-s-typed-text`

### A committed transcript holds an agent's report as the session's message that relays it, and is extracted without `--full` `##agent-reports-relayed`

The file keeps the owner's words, so an agent's report enters it as the discussion used it: through
the session's message that relays the report, which `show` never cuts, while the report itself,
delivered as an injected text or a tool result, is cut to its first lines or left out. A finding of
an agent that a plan item uses reaches the discussion only through that message. The nearest
rival, `--full`, prints every injected text whole, each skill a session loads among them, into a
file kept for the owner's words.

### Before its commit, a committed transcript is read whole and stripped of private information `##transcript-removal-step`

Before the commit that holds a transcript, per `design@agent-skills@committed-transcript`, the
transcript is extracted with `klarch transcript show --redact`, which replaces the project's roots,
under the opt-in of the owner's user-level file every path outside the project, the home
directory, other users' homes, the user name in a path, every e-mail address, the owner's terms
and the hostname, per `design@transcript@show-redacts-private-data`, a path under a home directory
written from `~`, per `design@transcript@home-paths-from-tilde`; and the session reads it whole and
removes every credential and token, the pasted material the owner marks, and whatever private data
the option left. The transcript is the harness's log as `klarch transcript show` prints it, so it
holds what the sessions printed, the machine's home paths among them, and whatever was pasted into
the conversation; once pushed to a public repository, it is readable by anyone until a later
commit removes it, and from its history after that. The option and the read are the one guard
before the push, per `design@agent-skills@transcript-pushed-with-the-branch`.

The read stays whole, the option run or not: the option replaces no token and no credential, per
`design@transcript@secrets-left-to-the-reading`, and a session that read only where the option had
nothing to replace would trust a coverage the option does not give. The skill names what the option
replaces, so the read is known to cover the rest.

**Relies on:**

- `design@transcript@secrets-left-to-the-reading`

### A committed transcript is pushed with its branch, with no word of the owner for it `##transcript-pushed-with-the-branch`

Once its removal step is done, per `design@agent-skills@transcript-removal-step`, the commit that
holds a transcript is pushed as any commit of the branch is, and the session asks no word of the
owner for it. `goal@the-owner-decides` reserves to the owner every action that cannot be undone,
and states that a push to the project's repository, whatever it holds, is not one of them. The
workflow already pushes, with no word of the owner, commit messages, plan items and issue entries
that sessions write, each exposed to the same risk of private information as a transcript. The
nearest rival kept the word as the installed default, waivable in a project's root `CLAUDE.md`: it
costs one approval round per transcript in every project that does not waive it, against a risk
that every text the workflow pushes with no word of the owner shares. So the installed text asks
for no word, and a project whose owner wants it states it in its root `CLAUDE.md`: the owner of
each project decides for that project. A publication on another repository is not reached, since
a wider reach would strain two heads that each keep a publication on another repository with the
owner: a finding sent upstream follows `design@agent-skills@installed-fix-goes-upstream`, and the
outcomes of an intake `design@agent-skills@intake-outcome-authority`.


**Relies on:**

- `design@agent-skills@transcript-removal-step`
- `design@agent-skills@installed-fix-goes-upstream`
- `design@agent-skills@intake-outcome-authority`

### Acceptance criteria live in the plan document of the work that judges them `##acceptance-criteria-in-the-document`

An acceptance criterion, a check on a recorded decision that only the work's built code can apply,
is written in its own section of the plan document of that work. Each names the decision it guards,
the step or slice that judges it and the observable that fires it; its firing reopens that decision,
per `design@agent-skills@criterion-ruled-at-reopening`. Every landing reports on
the criteria it judges. When the document leaves, a criterion that recurs is judged as a cause by
the standard, and written as a tripwire where it passes, per
`design@agent-skills@tripwire-recording-authority`; any other is deleted. A separate file
of criteria would hold statements about the same work with the same lifetime, drift from the
document, against `goal@documentation-stays-consistent`, and stay behind when
the document leaves. The plan document is written in the session that converged, per
`design@agent-skills@plan-written-in-the-converging-session`, so the criteria and the document
are born together. On the bounded path, which has no plan document, the acceptance criteria are in
the commit message, per `design@agent-skills@bounded-path-records-in-the-commit-message`, for
requested work as for a decision met during a change.

**Relies on:**

- `design@agent-skills@plan-written-in-the-converging-session`

### The owner gives no ruling on an acceptance criterion, and a firing opens a design discussion with the owner on the decision it guards `##criterion-ruled-at-reopening`

No acceptance criterion is put to the owner, wherever it is proposed: at the premortem, at the
assembly, by a review or at an audit. The standard of `design@agent-skills@criteria-test-silent-premises`
ranks a criterion, as `design@agent-skills@tripwire-admission-test` ranks a tripwire, so no fork
remains, and the question is the session's, per `primer@question-authority`; the argument that
ended the owner's ruling on each tripwire, `design@agent-skills@tripwire-recording-authority`,
applies. A value a criterion's basis leaves open is a fork among values: the session lists it among
the plan document's defaults awaiting the owner, so the owner meets it before the merge, per
`goal@design-with-agents-as-counterparts`.

A criterion that fires leaves the plan document as a reopened decision: its firing opens a design
discussion with the owner on the decision it guards, under `skill@knowledge-architect-design`. In
that discussion each question goes to its authority, per
`design@agent-skills@questions-go-to-their-authority`: the measurement says whether the decision
failed, the argument settles the shape that replaces it where it can, and the owner rules its forks,
per `goal@the-owner-decides`. The part of the work that rests on the guarded
decision waits for the discussion, and the rest goes on.

The ruling a firing would have answered is the owner's at the discussion it opens, where the
owner's word bears on whether a criterion's decision stands, besides a value a criterion's basis
leaves open; the reopening is one stopping point where a ruling at the premortem and another at
the firing were two. The cost: a criterion that costs real work enters a plan on the standard
alone, and the owner meets that cost by reading the plan document.
The design this decision did not keep: `rejected@agent-skills@owner-rules-each-criterion`.

**Relies on:**

- `design@agent-skills@criteria-test-silent-premises`
- `design@agent-skills@tripwire-recording-authority`

### An acceptance criterion is admitted only where its failure is silent, its firing shows the decision wrong, and a number in it has a basis `##criteria-test-silent-premises`

A criterion meets conditions 1, 3 and 4 of the tripwire standard, the fragment
`path@agent-skills@fragments/tripwire-admission.md`: no test, gate or review reports its failure;
its firing is what the decision says must not happen, a failure of the decision and not of the
work; and a number in it carries its basis. The planning skill's section on acceptance criteria and
`skill@knowledge-architect-bounded-work` state the three conditions where criteria are admitted,
and condition 1
of the standard routes a check of the work being built the same way. Condition 2 does not apply:
the landing's own work reports on a criterion.

The census of the 61 acceptance criteria of the 39 plan documents deleted from docs/plans/ before
741f655e, read by the agent of the design discussion that made this decision, found about 49
completeness checks, which a review already reports, about 5 that failed the silence test, and 3
that only a measurement of the built result in use could take: a criterion bound to pass, or one a
review reports, misdirects the attention a criterion should hold, and an instruction that asks for
it is one `goal@only-needed-instructions` removes. The corpus is listed by
`git log 741f655e --diff-filter=D --name-only -- docs/plans/`, each document read at its deleting
commit's parent; the per-criterion verdicts were the agent's judgement, kept in no record, so only
their order of magnitude is claimed. The same agent counted about ten past firings, of which one tested a decision. The
owner reported that criteria are too often of low quality, carrying numerical bounds that are not
relevant, or are in practice certain to pass. The design this
decision did not keep: `rejected@agent-skills@criteria-as-they-stand`, and removing criteria,
`rejected@agent-skills@criteria-removed`.

### A check whose firing would show the work unfinished is a claim of the step that builds it `##completeness-check-is-a-step-claim`

A cause that only the built result can check, and whose firing would show the work unfinished
rather than the decision wrong, is written as a claim of the step that builds it, with its test,
which the spec-conformity review judges; on the bounded path, the change applies the test. It
keeps the completeness check, and leaves `design@agent-skills@criteria-test-silent-premises` its
criteria, whose firing reopens a decision. The rival, dropping such checks with the criteria
that held them, loses a completeness check no review was told to look for, against
`goal@agents-work-without-drift`, under which what agents build stays within
the recorded design: a departure that no check and no review is told to look for merges unseen. Step 7 of the design
skill, the planning skill's section on criteria and condition 1 of the tripwire standard route it.

**Relies on:**

- `design@agent-skills@criteria-test-silent-premises`

### A plan document is committed before its reviews, which read that commit `##plan-reviewed-as-a-commit`

The planning skill has a plan document's reviewers read its commit, not the working tree. The review
skill names what a reviewer reads as a commit range and gives each reviewer that runs the tests,
the checker or a program the project builds a worktree detached at the commit under review; a document still uncommitted has neither, so the two
skills could not both be obeyed. A repair lands after the review, per
`design@agent-skills@review-repair-appended-or-folded`.

### A review repair is appended, and folded only where appending leaves an earlier commit failing `##review-repair-appended-or-folded`

The review skill has a repair land as a new commit after the work it repairs, which edits no
history. Where a project requires every commit of a branch to pass checks the repair changes, an
appended repair leaves the earlier commits failing, and the project's rule and this one leave no
legal move; the repair is then folded into the earliest commit it repairs, with a clean tree,
confirmed to have lost no content. The record of the review says what was folded, so the landing
history still says what the review found. The rule exists to avoid history edits, not to keep a
repair apart from what it repairs. Its premise is the owner's report: agents kept failing history
edits, often losing commits, and recovering them from the reflog was itself painful; the owner
reported that once worked methods and tools for history edits ship, this premise no longer holds.

### A plan document merges on a branch of its own before any of its work, and its review is the review before that merge `##plan-merges-alone-before-its-work`

A plan document, a spec or a milestone document, is committed on a branch that holds nothing else,
and is merged to the main branch before any of its work begins. Its review is the review before
that branch's merge: every axis of the review skill's table whose condition holds, among them the
four the planning skill names. The work, a spec's or a milestone's first slice, begins on a branch
of its own once the document is merged. What "spec" and "milestone" measure is the work, one pull
request or several, not where the document lands. One case begins its work first: bounded work
found unbounded keeps the code already written on its branch, which is moved onto the main branch
once the plan document has merged, per `design@agent-skills@bounded-work-found-unbounded-moves-to-the-full-path`.

The rule repairs an instruction read several ways, which
`design@agent-skills@no-two-installed-instructions-contradict` asks of the installed text. The
rival that let a plan document land with its work or alone, whatever the time of its work, left
sessions a choice, and the owner reported that they usually read it three ways: building the work
on the spec's branch; merging the spec after a second full review before the merge on top of the
plan review; and merging it with the plan review read as the review before the merge,
`rejected@agent-skills@plan-landed-with-its-work-or-alone`. The other single rule, every spec on
its work's branch, fails on three facts. The owner reported that they regularly write plan documents for
features not built yet, so that the work done meanwhile does not drift too much from them, which needs the document where
every session reads it, on the main branch, and serves `goal@agents-work-without-drift`. A milestone
document has no one branch of its work. And the work's first commit can change what the per-commit
gate checks, below.

The per-commit gate judges each commit of a branch, its tree and its message, with the checker at
the branch's tip, per `design@check@every-commit-judged-by-the-tip-checker`, so on one branch a
first commit of the work that changes what the gate checks would have it judge the commit that
added the document, whose tree predates the change, and refuse it. A plan document merged first is
on the main branch before any such commit exists.

**A default awaiting the owner holds no plan's merge.** A default a plan document lists is not
built: its listing is the review's outcome for that item, the branch that builds it merges once the
owner has ruled, per `design@agent-skills@default-ruled-before-merge`, and the document leaves only
once every default it lists is ruled. The rival that held the plan's merge until every ruling would
make the work wait for the owner, which that head rejects on `goal@agents-work-without-drift`; the
rival that let the work begin on a branch cut from the unmerged plan branch would leave a session a
second branch shape to choose, which reads several ways as the rejected choice did.

**A merged plan document changes on its work's branch only by what the plan-execution skill writes
there**: the answers of a design audit written in place, among them a change to the slices and the
owner's ruling on a choice between shapes, the harvest, and the document's leaving. A revision of
its decided design that a converged design session writes, at a load-bearing gap of a design audit,
goes on a branch of its own, reviewed and merged before the part of the work that rests on it; the
work's branch is then moved onto the main branch that holds it. On the work's branch it would bring
back the choice between a checkpoint review and the review before the merge that the rule removes,
and a design audit's answers do not need that review, since the audit's own commit lists each answer
with its gap and the decision it follows from, per `design@agent-skills@milestone-split-by-lifetime`
for a slice and `design@agent-skills@design-audit-checks-fit` for a spec. A spec split into a
milestone, once its work turns out to need several pull requests, writes a milestone document, a
plan document of its own, which the first paragraph sends to a branch of its own. A change that
decides nothing, such as a typo, is a fix in a commit of its own, as the primer's section on what is
met outside the task says.

**Relies on:**

- `design@check@every-commit-judged-by-the-tip-checker`
- `design@agent-skills@default-ruled-before-merge`
- `design@agent-skills@no-two-installed-instructions-contradict`
- `design@agent-skills@design-audit-checks-fit`
- `design@agent-skills@milestone-split-by-lifetime`

### Undesigned work is an issue `##undesigned-work-is-an-issue`

Work that is known but not designed is a `todo` or `deferred` issue in the owning anchor, with its
leads in the entry. The plan document that schedules it closes the issue in the commit that adds the
document. The knowledge table gives what is outstanding one home, the issue register of the anchor
it belongs to, per `design@agent-skills@knowledge-table-home`: the issue register holds the work,
and the roadmap only orders it, per `design@agent-skills@roadmap-orders-issues`.

**Relies on:**

- `design@agent-skills@knowledge-table-home`

### The roadmap holds only the order of known work, and every row is a checked reference `##roadmap-orders-issues`

A row of the roadmap cites an issue entry or a whole plan document, in the order the owner wants the
work done, and an unordered section may follow. The work stays in the issue register and the plans
directory, so what is outstanding still has its one home, per
`design@agent-skills@knowledge-table-home`; the roadmap adds only the order. A
row dangles when its issue closes or its plan document leaves, and the check reports it, so the
order cannot drift from the work unnoticed. The commit that adds a plan document rewrites the row
of the issue it closes, the commit that deletes one removes its row, and the commit that closes an
issue no plan document schedules removes its row. The need is observed in
real use: thaum kept a file of its next milestones as an exception to the installed skill. A
roadmap register of its own, holding undesigned work, lost: two registers would each hold known,
undesigned work, which needs a routing rule and hides one of them from the issue listing.

The design this decision did not keep: `rejected@agent-skills@no-roadmap`.

**Relies on:**

- `design@agent-skills@knowledge-table-home`

### The roadmap's order is the owner's `##roadmap-order-is-the-owners`

A row of the roadmap is added or moved on the owner's word, since ordering known work is a fork: no
goal or decision ranks one piece of it over another, so the order is the owner's, per
`goal@the-owner-decides`. The rival, any session ordering the work, would make
the order a session's choice where no argument settles it. Three edits decide no order, so they need no word, per
`design@agent-skills@roadmap-orders-issues`: rewriting the row of an issue a new plan document
closes keeps the row pointing at the same work; removing the row of a plan document that leaves,
or of an issue closed with no plan document scheduling it, removes work that is done, and the order
the owner holds is that of outstanding work. Keeping such a row until the owner's word would leave
a row the check reports as dangling, with no order at stake.

**Relies on:**

- `design@agent-skills@roadmap-orders-issues`

### No record of landed work is kept `##no-progress-record`

No installed skill asks for a file recording what has landed. History lists every plan document that
left, and each landing commit says where its results live; releases are in the changelog. A slice's
spec kept under its milestone's `harvested/` is no such record: it is the slice's plan, frozen, kept
for the milestone's later slices and leaving with the milestone, per
`design@agent-skills@harvested-slice-kept`. A progress
file would be a third document about the same work, with a lifetime of its own, where
`design@agent-skills@knowledge-table-home` gives each kind of statement one home.

**Relies on:**

- `design@agent-skills@knowledge-table-home`

### The plan documents of a discussion record the whole of it, each thread with every argument it uses `##plan-records-the-exchange`

A plan document assembled from a discussion records, in its `deliberation.md`, every thread it carries with its proposer and the message it opened in, its final state, the arguments on each side, the owner's rulings attributed with the message each answers, and its relations; the owner's words verbatim in its design
discussions are in its `transcripts/`, per `design@agent-skills@committed-transcript`. Where one discussion converges on
two plan documents, such as a spec and a milestone, each thread is in the document that carries it,
with every argument that thread uses, so an argument two threads in two documents use is in both:
an item is cited only from inside its own plan, per `design@model@plan-item-scope`, so a document
holding the argument once would leave the other's threads pointing at no argument. The record is
precise: the design work and the exchange, every thread written with its final state and its
arguments, each item open to cross-reference, bounded to the spec's directory or the milestone's.
It applies to a spec, and to a milestone document with its slice specs, which share the record by
the rule of `design@agent-skills@milestone-split-by-lifetime`, since a milestone too is created
through the design skill. `design@agent-skills@standing-argument-in-head` names the
plan document as the home of the deliberation while it exists, and
`goal@design-is-recorded-with-its-arguments` is served only where the rulings are recorded as the
owner made them, which the attribution states and the committed transcripts let a reviewer check
for the rulings of the design discussions; a ruling given after the last checkpoint is in no
transcript, so its attribution is its whole record.
On the bounded path, the commit message carries the same record, every thread with its proposer,
its arguments on each side and the owner's rulings attributed, for the same reason, per
`design@agent-skills@bounded-path-records-in-the-commit-message`. The rival, a plan document recording each thread's final
state and resolution, leaves the rulings and the arguments to memory. The rival that kept the
owner's words verbatim in the items is `rejected@agent-skills@owner-words-verbatim-in-plan-items`.
The cost is a longer plan document to write and to read.

**Relies on:**

- `design@model@plan-item-scope`
- `design@agent-skills@standing-argument-in-head`

### An argument is an item, without a state `##arguments-as-items`

Each argument of the discussion is an item of the plan document, under the Arguments section of its
`deliberation.md`, so a
ruling, a closure or a premortem cause can cite what decided it, and the standing argument a
harvest writes is a selection of named arguments rather than a rewrite. It carries no state: a
state would need a relation between many arguments and many threads, which the design skill
declines to track, and an identifier needs none.

### A leaving plan's citations are removed, and each citing plan gets a question `##retiring-plan-opens-issue`

A whole plan document may be cited from another plan, per `design@model@plan-item-scope`. When it
leaves, or when a harvested slice's spec is cited from outside its milestone, which the checker
refuses, the session that meets the dangling citation, the one deleting the document or harvesting
the slice, or the one rebasing the citing plan onto that commit, removes the citation and opens a
`question` issue on the citing plan: does it still hold now that the leaving plan is built,
accounting for deviations or other unplanned happenings? The issue cites the citing plan, so it
cannot outlive it, and its `Why it matters` cites what the leaving plan harvested, since that plan
no longer exists. It is a `question` rather than a `todo` because the reading may find nothing to
change. For a milestone, its next slice's audit reads it. A milestone's own documents are one plan,
per `design@model@plan-item-scope`, and a harvested slice's spec still resolves from inside its
milestone's directory, per `design@agent-skills@harvested-slice-kept`, so its milestone document and
its sibling slice specs keep their citations of it, with no question: the next slice's audit
already reads the milestone against what landed. The retiring session revisits nothing itself: a
revisit at that moment would redesign the citing plan at a time chosen by another plan's landing,
rather than at its own audit, where the owner rules on it as `goal@the-owner-decides` asks.

The decision is recorded here because two installed skills apply it, the plan-execution skill where a
plan document leaves and the issue-tracking skill among the issue kinds, and both act on the
dangling citation the checker reports: the same reason at two sites, and a procedure the installed
text and the checker must keep consistent, per `design@agent-skills@instruction-record-is-minimal`.
Citing a plan's items from another plan would force design work at a moment that may not be the
best one for it.

**Relies on:**

- `design@model@plan-item-scope`
- `design@agent-skills@harvested-slice-kept`
