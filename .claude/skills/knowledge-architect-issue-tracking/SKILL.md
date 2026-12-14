---
name: knowledge-architect-issue-tracking
description: MUST use before diagnosing any behaviour as a new problem or defect; when parking anything for later (an unexplained observation, an open question, deferred work, a suspicion); when a recorded tripwire fires; and when work closes any of these. Covers where the issue and tripwire registers live, the entry file shape, the entry kinds and their required subsections, the cold-reader standard, and the movement instruction between the two kinds.
---

# Tracking open issues and tripwires

| register | home | holds | it needs doing |
| --- | --- | --- | --- |
| `issue` | the directory `open-issues/`, one file per entry | what is **outstanding**: a defect, an observation nobody has explained, a question nobody has answered, work known to be missing | yes |
| `tripwire` | `tripwires.md`, or a `tripwires/` directory, one heading per entry | evidence that would **flip a recorded decision** | no: it is a hypothesis about a future failure, plus the response |

Keeping them apart is the point. A tripwire mixed into open issues inflates the count of things
that look actionable, and that count is what makes an issue listing rankable.

**Where they live is the project's manifest, `knowledge-architect.toml`, and it is the only
answer.** Every Component carries both registers under its `docs/`: `register@*@issue` and
`register@*@tripwire`. The project's root is a Component too, so its pair is like any other. A
**location** is a directory the manifest declares to carry registers outside every Component,
with the homes directly under its own path, for instance an `open-issues/` directory for what is
outstanding about the agent configuration. `cargo klarch check` asserts that every home exists and
that every entry has the shape below. A tracker nobody declared is not a tracker: nothing reports
it and nothing counts it.

**A tripwire goes in the same anchor as the decision it guards**, because that is where the
decision is recorded and the tripwire is unreadable apart from it.

**A check that can only be applied once unbuilt work is built is not a tripwire.** It is what that
work must prove, and it belongs with the work's planning, under
`skill@knowledge-architect-planning`. A tripwire is for a decision whose work exists, or that no
work implements.

## What is outstanding, across every register `##outstanding-across-registers`

```sh
cargo klarch issues                          # every issue entry, one row each
cargo klarch issues <anchor>                 # the entries of one Component or location
cargo klarch issues <text>                   # only the rows whose id or title holds that text
cargo klarch issues --kind <kind>            # only the entries of one kind
cargo klarch issues --group <group>          # only the entries in one group subdirectory
cargo klarch tripwires                       # every tripwire entry, and the decisions each guards
cargo klarch tripwires --guarding <ref>      # only the entries guarding that decision or goal
cargo klarch show <kind>@<anchor>@<id>       # one entry in full, and every reference to it
cargo klarch show --without-supplement <ref> # an issue entry up to its `## Supplement`
```

All three read the entity table at run time, the same table `cargo klarch check` resolves against,
so no count is stored and none can go stale. The first positional argument is an anchor when
something declares that name, and search text otherwise. An `issues` row is kind, anchor, id,
title and the date of the entry's last commit. A `tripwires` row is anchor, id, title and every
reference the entry carries to a decision, a goal or a declared register's entry. No row is exit 1.
The listing exists because the registers are spread over every Component and location, so grepping
the one you happen to think of is not the check.

## Read before you diagnose `##read-before-diagnosing`

**Before concluding that a behaviour is a new problem, list the issues and the tripwires of every
anchor**, `cargo klarch issues` and `cargo klarch tripwires`, and read closely the entries of the anchor
it appears in, `cargo klarch issues <anchor>`, and those whose title comes near, each with
`cargo klarch show --without-supplement`, which leaves out what only the work that fixes it needs;
read whole, with `cargo klarch show`, an entry that may record the behaviour, since its supplement
can hold the reproduction and what was ruled out. Diagnosing a recorded issue again costs a session
and produces nothing. The same applies before attributing a
measurement to a change.

## An issue entry `##issue-entry`

One file, `<id>.md`, in the anchor's `open-issues/` directory or in one of its declared group
subdirectories. The id is the file's basename, matches `[a-z0-9]+(-[a-z0-9]+)+`, says what the
entry is about, and is unique in the directory. It is what every `issue@<anchor>@<id>` reference
names. The file's shape, which `cargo klarch check` asserts:

```markdown
---
kind: defect
---
# The title, one line, plain text

## Summary

What the listing and a reader skimming need. Any length.

## Details

### What

### Why it matters

### What would close it

## Supplement

Optional.
```

- The frontmatter carries `kind` and nothing else, with a value from the closed list below. A key
  nobody declared is a finding, so a typo cannot pass as an absent optional.
- The title is the level-one heading, and it is what `issues` prints.
- `## Summary` then `## Details`, in that order.
- Under `## Details`, the three level-three subsections in that order. A `deferred` entry carries
  `### Trigger` in place of `### What would close it`. Further level-three subsections may follow
  them.
- `## Supplement`, where present, is the last level-two section: `cargo klarch check` reports a
  heading of level two or one after it. The record search gives a searcher the entry up to it,
  followed by one line giving the words it omits, every reference they hold and the command that
  prints the entry whole, and `cargo klarch show --without-supplement` prints the same.

**When you write or edit an entry, move into `## Supplement` what someone fixing the issue needs and
someone judging whether a piece of work closes, touches, worsens or depends on it, or meets its
trigger, does not**: reproduction steps, a series of figures, a list of instances, logs, the detail
of what was ruled out. `## Details` alone still states the claim, why it matters and what would
close it. A trigger, a re-entry point and the owner's words kept verbatim stay in `## Details`: a
searcher, given the entry up to its supplement, judges against the first two whether a work meets
them, and the third is input to the discussion that judges the entry.

The three subsections are the three fields every kind owes:

- **What**: the observation, question or missing work, stated so a reader who was not there knows
  what is being claimed.
- **Why it matters**: the consequence of leaving it. **Without this the register only grows**:
  nothing can be ranked and nothing can be deleted with confidence.
- **What would close it**: the measurement, experiment or work that retires the entry. An issue
  with no named way to close it is a wish. Write the wish down as a question with an experiment
  attached, or leave it out.

**`Why it matters` names what the entry stands against**: the decision it strains, as
`design@<anchor>@<id>`, and the goal it threatens, as `goal@<id>`, when it does directly.
That is what lets `cargo klarch show` on the decision list what is outstanding against it before it
is reopened, and on the goal what stands between the project and it. A reference is a claim that
the text is revisited when the entry it names changes, per `primer@where-knowledge-goes`. An entry
that strains no recorded decision names none rather than the nearest one. The inverse holds in
code: a guard, a workaround, a stub or a test that exists because of an entry names it,
`issue@<anchor>@<id>`, in the comment at the site. Closing the entry then dangles the comment, and
the site is revisited.

**Every entry states its kind**, in the frontmatter. Without it, a missing section is ambiguous
between "this kind has none" and "the author did not write one", and that is exactly what a reader
needs in order to decide whether they can act.

| kind | what it adds to the three fields |
| --- | --- |
| `defect` | the **full cold-reader standard** below |
| `observation` | something seen whose status as a defect is **not established**: it may be correct behaviour. The exact conditions it was seen under, and explicitly whether it reproduces: if it does, the reproduction as for a `defect`; if not, what would make it so |
| `question` | the question, and the experiment, derivation or reading that would answer it |
| `todo` | work known to be missing that nobody has scheduled and no event gates. Its closing condition is doing it. **If a spec or a milestone document schedules it, it is not a `todo`**, per `skill@knowledge-architect-planning@spec-or-milestone`: the document is the schedule, and two schedules drift. A row of the roadmap, docs/roadmap.md, orders a `todo` and schedules nothing, so the entry stays a `todo` |
| `deferred` | what is missing, the consequence of leaving it, and the **trigger** that should make someone do it. The axis against `todo` is scheduling, not urgency: `deferred` waits for a named event, `todo` waits for someone |
| `design` | the instances seen, the suspected mechanism in one sentence, and the re-entry point: the discussion at which it is raised again |

**The list is closed.** It is the compiled default of the `issue` register, and the manifest's
`[registers.issue] kinds` is the one place that replaces it. An unknown kind is a finding naming
the list. An entry fitting none of these is written under the nearest kind, with the three required
fields and whatever else a cold reader needs, and the fit is said in the entry. Adding a kind is a
reviewed manifest change.

**A plan document that leaves opens a `question`** on each other plan that cited it, and so does
a slice's spec moved under its milestone's `harvested/`, a milestone's own documents being one plan: does the citing plan
still hold now that the leaving plan is built? Its `Why it matters` cites what the leaving plan
harvested, and the entry cites the citing plan, so it cannot outlive it. When it is opened is
`skill@knowledge-architect-plan-execution@plan-document-leaves`.

**Groups.** A directory holding many entries may declare group subdirectories in a `register.toml`
beside its README, `groups = ["a", "b"]`, and file entries under them. A group is not part of the
id, so regrouping is a `git mv` that breaks no reference. An entry may stay ungrouped.

**The index.** `index.md` beside the README is generated, one row per entry, and
`cargo klarch check` fails when it is stale. After creating, deleting, retitling, regrouping or
changing the kind of an entry, regenerate it and check in one command:

```sh
cargo klarch check --fix
```

Delete an entry with `git rm`, or stage its deletion: the check reads git's listing, and a deletion
it still lists stops the run in phase 2, before the index is written.

`cargo klarch index` writes the generated files alone, without the check's last phase: like
`cargo klarch check --fix`, it writes no generated file while the first three phases find anything.

**A commit of part of the working tree** needs the index of what it commits, which differs from
the working tree's when an unstaged change touches the same register. Stage the part, then:

```sh
cargo klarch index --staged
cargo klarch check --staged
```

`index --staged` writes the staged tree's generated files into git's index and touches no
working-tree file; `check --staged` judges what the commit will record. `cargo klarch check --fix`
refuses while a generated file it would write differs from the one the staged tree needs, and
names both repairs.

**One home does not bind an issue entry.**

- Two entries may carry the same measurement, and an entry may restate a figure that also lives in
  a head.
- Both registers hold statements that **leave**: an issue when it closes, a tripwire by an exit of its lifecycle.
  The cost of the alternative lands in the worst place. Opening an entry is nearly always churn
  inside a session that was doing something else and found a problem, and checking that no other
  entry or head carries the same figure is a tax on the one act this register exists to make
  cheap. List the entries as `skill@knowledge-architect-issue-tracking@read-before-diagnosing` says,
  and write what the entry needs.

Only `defect` carries the cold-reader standard as a mandatory checklist, each item answered, and
only because that checklist is already written and already shared with the commit messages of
fixes. The other kinds carry required fields, not a template: a template imposed on a kind that
cannot fill it produces empty headings, and empty headings teach readers to skim the entries where
the checklist does matter.

## The trigger test `##trigger-test`

A `deferred` entry's trigger and a tripwire's firing evidence answer the same question: what will
make someone do this. Both are subject to one test.

**A trigger must name an occasion whose own work already includes the work the trigger names.**
Otherwise it names a tax on a session doing something else. Such a session finishes its own task
and reports what it met outside it, rather than doing that work. The trigger fires, the session
correctly declines, and nothing schedules the work.

A trigger passes when it names the change that would make the missing work necessary: whoever makes
that change is already deciding what the work must do. A size threshold on a document fails it: it
fires on whoever happened to add the last line, and that is nobody in particular.

**Enforcement does not rescue a failing trigger: it sharpens the failure.** An assertion in the
checker or in the project's tests fires on the session that crosses the bound, and every commit
must pass it, so at the bound that session can neither do the work mid-task nor leave the tree
committable.

**When a trigger fails the test there are two answers, and only two:** name a different occasion,
one whose own work includes this, or do the work now, in a change of its own.

## A tripwire entry `##tripwire-entry`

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

**The decision it guards** is a `design@<anchor>@<id>` reference in the heading or the body, so that
a reversed decision dangles its tripwires mechanically, and `tripwires --guarding <ref>` finds
them. One guarding an instruction, a guarantee, or a decision that earned no head names what it
can, the last naming in words the site that records it, and stays legal with no reference.

The slug is what `tripwire@<anchor>@<slug>` references name, and it follows the id grammar above.
Every level-two heading of a tripwires home is a tripwire: a heading there with no slug is
reported. A slug at another level, at the head of a plain line, or in the `README.md` of a
directory-shaped home, defines nothing, and outside a fenced block it is reported as misplaced.

Who judges a premortem's causes, and when a tripwire is written, is
`skill@knowledge-architect-decision-recording@ruled-tripwires`.

One standing re-entry point: `agent@knowledge-architect-standing-state-reviewer` reads every
tripwire home and every deferred trigger again, on the review axis whose whole subject they are,
and asks of each tripwire whether it has fired and whether its horizon has passed. An entry may
name a narrower one.
**A tripwire nobody reads again is a parked item with no re-entry point**, which is the thing this
register exists to avoid, not to become.

**Where condition 1 sends a firing to a check, apply the trigger test above first**: an assertion
whose occasion fails it blocks a session rather than scheduling anyone.

## What an entry attributes to the owner `##owner-attribution`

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

## The movement instruction `##movement-instruction`

A tripwire leaves its home by these exits, or on the owner's word; its wording and its scope are the
session's to change while it watches the same cause, judged by the standard of
`skill@knowledge-architect-decision-recording@ruled-tripwires`; each change and each exit is listed
in the turn's "Decided" section. It leaves when:

- **it fires**: its heading and body are deleted, and an issue is opened or the decision is
  reopened, as its response says, unless the paragraph below keeps it;
- **its horizon passes unfired**: it is deleted, and the commit that deletes it names the
  occasions the decision held through. A `rejected` entry kept because a doubt remained, and naming
  this tripwire, is then judged again by the recording tests of
  `skill@knowledge-architect-decision-recording@losing-alternatives`, and its removal is put to the
  owner if none holds;
- **its decision is reversed**: it is deleted outright;
- **a condition of the standard excludes it**: it is deleted, and the commit names the condition;
  a removal on the doubt's weight alone is the owner's;
- **another entry guards the same premise**: its clause is folded into that entry, since a premise
  guarded from two places is voided by half when its decision is reversed;
- **a firing's repair adds a test or a check that now catches the failure**: the failure is no
  longer silent, and the check carries it.

A `standing` tripwire that fires is restated, naming the class rather than the instance, only while
its failure stays silent after the repair, since the guarantee it watches is still owed after one
instance is repaired; the instance is the issue. Where a fired tripwire's decision is reopened and
reversed only at a plan document's harvest, the tripwire is narrowed instead of deleted, to except
that plan document's work, citing it, so the citation dangles when the document leaves, or, for a
slice's spec, is refused once it is moved under its milestone's `harvested/`, and the commit that
deletes or moves the document deletes the entry. A firing whose only response
would be to change the tripwire's own bound shows that the bound had no basis: rewrite the clause
to name the event, or a bound with its basis, as condition 4 of that standard says.

An issue entry moves too:

- An `observation` that becomes reproducible is **promoted in place** to `defect`: its `kind`
  changes and it acquires the checklist at that moment. Do not rewrite it from scratch, and keep
  what was already ruled out.
- **An issue file is deleted when the entry closes.** A fixed defect is **deleted, not marked
  resolved**: the history of the fix belongs to its commit message and nowhere else. Regenerate the
  index in the same change.

If a closed entry still holds something live, such as an instruction about how to work in that
area, an uncertainty that survived the fix, or, for an entry a plan document schedules, its leads,
its measurements and its closing condition, that content is not an open issue. Move it to the home
the knowledge table of `primer@where-knowledge-goes` gives it, **then** delete the file.

Deleting or renaming an entry means fixing what points at it. Every `issue@<anchor>@<id>` and
`tripwire@<anchor>@<slug>` reference to a deleted entry becomes a dangling-reference finding of
`cargo klarch check`, a comment in Rust source included, and that list is the work list the deletion
produces. A reference in a file the checker does not read is found by grep. A commit message that names the closed entry resolves against the parent commit's tree,
so the closing commit may still name it. `cargo klarch show <ref>` prints the inbound references
before you delete.

**A sentence about the past whose reference dangles is rewritten to state the present, or
removed**: what an earlier step wrote, what an entry once said. Its history stays in the commit
messages. It is never retargeted to the new name, which would make it false, and never turned into
plain text, which takes it out of the check. A sentence about a design, rather than about a name as
it was written, is rewritten to the present when it cites the design where it now stands, such as a
head reversed into `register@*@rejected` under its own slug, cited by that kind. A verbatim quotation of the owner that names a renamed
entry is left as it is, with a reference to the current entry beside it. A record of a deliberation
names the entry as `primer@where-knowledge-goes` says instead.

**An entry that records a missing checked form** is what a pointer the checker cannot express is
written beside, in plain text, as `primer@where-knowledge-goes` says. Its `What` names the
pointer's class and the form that would express it; its `What would close it` is that form
shipping and every site that cites the entry converted to it. `cargo klarch show` on the entry
lists those sites. A gap of the checker itself is recorded this way in the project that meets it, in the issue directory of any of
its anchors, since `cargo klarch show` lists the entry's sites wherever it sits, and is reported to
the workflow's maintainers by the retrospective.

## The cold-reader standard `##cold-reader-standard`

Anyone who did not witness the work must be able to reproduce what the entry describes and start
from the entry alone. It binds every issue entry and the commit message of every fix. Each carries,
as far as they exist:

- the types, files and **function names** involved. **Never line numbers**, which go stale at the
  next edit, and **never commit hashes**: name the change instead;
- the exact numbers measured: magnitudes, tolerances, counts, the parameter values that make the
  behaviour appear and disappear, not qualitative wording;
- paths to whatever reproduces it, written as `path` references per
  `primer@where-knowledge-goes`, and a snippet inline for anything not committed. **An entry must
  never depend on a scratch directory**;
- what was **ruled out and by what evidence**, so the next reader does not repeat the eliminations;
- an explicit `assumption` or `not established` label on anything unverified.

These entries are longer than the text around them on purpose,
and the length is not a reason to compress them.

## Reviews `##reviews-and-entries`

A review's findings that stay open become entries in the affected anchor's `open-issues/`
directory, each of the kind the table above gives it. The review document itself is a working
artifact and is not a durable home. This is deliberately one mechanism rather than a separate
review tracker with status tokens: three trackers need a script to answer "what is outstanding?",
and then the script is the mechanism.
